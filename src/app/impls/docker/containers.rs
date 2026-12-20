//! 创建容器向导：草稿状态 + `docker create` 下发。
//!
//! 草稿放在 Rust 侧（thread_local），Slint 每次编辑只上报「改了哪个字段」，
//! 由这里更新草稿再整体回写 —— 避免在 Slint 里维护可变模型导致光标跳动。
//!
//! 与镜像页相同的约定：所有输入先过 `command::container_create` 的白名单，
//! 任何一项不合法就整条命令不下发，错误文案回到弹窗。

use std::cell::RefCell;
use std::sync::Arc;
use std::time::Duration;

use slint::{ComponentHandle, Model, ModelRc, VecModel};
use tokio::runtime::Runtime;

use crate::docker::command;
use crate::i18n::t;
use crate::ssh::SessionHandle;
use crate::ui::{
    AppWindow, CapChoice, ContainerDraft, EnvDraft, NetworkChoice, PortDraft, VolumeDraft,
};

use crate::docker::ContainerConfig;
use super::{elevation_and_password, error_brief, show_action, HUB};

/// 创建向导「功能」页展示的 Docker 标准 capability 列表（字母序，与参考设计一致）。
const COMMON_CAPS: [&str; 41] = [
    "AUDIT_CONTROL",
    "AUDIT_READ",
    "AUDIT_WRITE",
    "BLOCK_SUSPEND",
    "BPF",
    "CHECKPOINT_RESTORE",
    "CHOWN",
    "DAC_OVERRIDE",
    "DAC_READ_SEARCH",
    "FOWNER",
    "FSETID",
    "IPC_LOCK",
    "IPC_OWNER",
    "KILL",
    "LEASE",
    "LINUX_IMMUTABLE",
    "MAC_ADMIN",
    "MAC_OVERRIDE",
    "MKNOD",
    "NET_ADMIN",
    "NET_BIND_SERVICE",
    "NET_BROADCAST",
    "NET_RAW",
    "PERFMON",
    "SETFCAP",
    "SETGID",
    "SETPCAP",
    "SETUID",
    "SYS_ADMIN",
    "SYS_BOOT",
    "SYS_CHROOT",
    "SYS_MODULE",
    "SYS_NICE",
    "SYS_PACCT",
    "SYS_PTRACE",
    "SYS_RAWIO",
    "SYS_RESOURCE",
    "SYS_TIME",
    "SYS_TTY_CONFIG",
    "SYSLOG",
    "WAKE_ALARM",
];

const CREATE_TIMEOUT: Duration = Duration::from_secs(120);
const START_TIMEOUT: Duration = Duration::from_secs(60);
const OP_MAX_OUTPUT: usize = 128 * 1024;

#[derive(Clone)]
struct PortRow {
    host: String,
    container: String,
    proto: String,
}

#[derive(Clone)]
struct VolumeRow {
    source: String,
    target: String,
    read_only: bool,
}

#[derive(Clone)]
struct EnvRow {
    key: String,
    value: String,
}

/// 向导的全部输入。
#[derive(Clone)]
struct Draft {
    image: String,
    name: String,
    restart: bool,
    limit_resources: bool,
    cpu_shares: i32,
    memory: String,
    ports: Vec<PortRow>,
    network_mode: String,
    networks: Vec<String>,
    ipv4: String,
    volumes: Vec<VolumeRow>,
    env: Vec<EnvRow>,
    cap_mode: String,
    caps: Vec<String>,
    entrypoint: String,
    command: String,
    start_after: bool,
}

impl Default for Draft {
    fn default() -> Self {
        Self {
            image: String::new(),
            name: String::new(),
            restart: false,
            limit_resources: false,
            cpu_shares: 0,
            memory: String::new(),
            ports: Vec::new(),
            // 默认自定义 + bridge：与 docker 的默认行为一致，用户不选也能建。
            network_mode: "custom".to_string(),
            networks: vec!["bridge".to_string()],
            ipv4: String::new(),
            volumes: Vec::new(),
            env: Vec::new(),
            cap_mode: "default".to_string(),
            caps: Vec::new(),
            entrypoint: String::new(),
            command: String::new(),
            start_after: true,
        }
    }
}

thread_local! {
    static DRAFT: RefCell<Draft> = RefCell::new(Draft::default());
    /// 持久模型：编辑时只更新行数据，不重建模型 —— 否则每敲一个字都会重建
    /// `for` 循环里的 TextInput，焦点与光标位置全部丢失。
    static MODELS: RefCell<Models> = RefCell::new(Models::default());
}

#[derive(Default)]
struct Models {
    ports: std::rc::Rc<VecModel<PortDraft>>,
    volumes: std::rc::Rc<VecModel<VolumeDraft>>,
    env: std::rc::Rc<VecModel<EnvDraft>>,
    images: std::rc::Rc<VecModel<slint::SharedString>>,
    networks: std::rc::Rc<VecModel<NetworkChoice>>,
    caps: std::rc::Rc<VecModel<CapChoice>>,
}

/// 长度不变时逐行更新，长度变了才整批替换。
fn sync_rows<T: Clone + PartialEq + 'static>(model: &VecModel<T>, rows: Vec<T>) {
    let count = model.row_count();
    if count == rows.len() {
        for (index, row) in rows.into_iter().enumerate() {
            let same = model
                .row_data(index)
                .map(|current| current == row)
                .unwrap_or(false);
            if !same {
                model.set_row_data(index, row);
            }
        }
    } else {
        model.set_vec(rows);
    }
}

/// 把草稿与可选项整体回写到窗口。
fn apply(window: &AppWindow) {
    let (draft, images, networks) = HUB.with(|hub| {
        let hub = hub.borrow();
        let key = hub.active.clone().unwrap_or_default();
        let (images, networks) = hub
            .hosts
            .get(&key)
            .map(|rt| {
                let images: Vec<String> = rt
                    .images
                    .iter()
                    .filter(|image| !image.dangling)
                    .map(|image| image.display_name.clone())
                    .collect();
                let networks: Vec<(String, String, String, String, String, String)> = rt
                    .networks
                    .iter()
                    .map(|network| {
                        let ipam = rt
                            .network_details
                            .as_ref()
                            .and_then(|map| map.get(&network.name));
                        let ipv6 = ipam
                            .and_then(|ipam| ipam.ipv6)
                            .or(network.ipv6)
                            .map_or_else(
                                || t("未知", "Unknown").to_string(),
                                |on| {
                                    if on {
                                        t("已启用", "Enabled").to_string()
                                    } else {
                                        t("未启用", "Disabled").to_string()
                                    }
                                },
                            );
                        (
                            network.name.clone(),
                            if network.driver == "null" {
                                "--".to_string()
                            } else {
                                network.driver.clone()
                            },
                            ipam.map(|ipam| ipam.subnet.clone()).unwrap_or_default(),
                            ipam.map(|ipam| ipam.gateway.clone()).unwrap_or_default(),
                            t("自动", "Auto").to_string(),
                            ipv6,
                        )
                    })
                    .collect();
                (images, networks)
            })
            .unwrap_or_default();
        (DRAFT.with(|d| d.borrow().clone()), images, networks)
    });

    let ports: Vec<PortDraft> = draft
        .ports
        .iter()
        .map(|p| PortDraft {
            host: p.host.as_str().into(),
            container: p.container.as_str().into(),
            proto: p.proto.as_str().into(),
        })
        .collect();
    let volumes: Vec<VolumeDraft> = draft
        .volumes
        .iter()
        .map(|v| VolumeDraft {
            source: v.source.as_str().into(),
            target: v.target.as_str().into(),
            read_only: v.read_only,
        })
        .collect();
    let env: Vec<EnvDraft> = draft
        .env
        .iter()
        .map(|e| EnvDraft {
            key: e.key.as_str().into(),
            value: e.value.as_str().into(),
        })
        .collect();

    let choices: Vec<NetworkChoice> = networks
        .into_iter()
        .map(|(name, driver, subnet, gateway, ipv4, ipv6)| NetworkChoice {
            selected: draft.networks.iter().any(|n| n == &name),
            name: name.into(),
            driver: driver.into(),
            subnet: subnet.into(),
            gateway: gateway.into(),
            ipv4: ipv4.into(),
            ipv6: ipv6.into(),
        })
        .collect();
    let caps: Vec<CapChoice> = COMMON_CAPS
        .iter()
        .map(|name| CapChoice {
            name: (*name).into(),
            selected: draft.caps.iter().any(|c| c == name),
        })
        .collect();

    MODELS.with(|models| {
        let models = models.borrow();
        sync_rows(&models.ports, ports);
        sync_rows(&models.volumes, volumes);
        sync_rows(&models.env, env);
        sync_rows(
            &models.images,
            images
                .into_iter()
                .map(Into::into)
                .collect::<Vec<slint::SharedString>>(),
        );
        sync_rows(&models.networks, choices);
        sync_rows(&models.caps, caps);

        window.set_docker_container_draft(ContainerDraft {
            image: draft.image.as_str().into(),
            name: draft.name.as_str().into(),
            restart: draft.restart,
            limit_resources: draft.limit_resources,
            cpu_shares: draft.cpu_shares,
            memory: draft.memory.as_str().into(),
            ports: ModelRc::from(models.ports.clone()),
            network_mode: draft.network_mode.as_str().into(),
            ipv4: draft.ipv4.as_str().into(),
            volumes: ModelRc::from(models.volumes.clone()),
            env: ModelRc::from(models.env.clone()),
            cap_mode: draft.cap_mode.as_str().into(),
            entrypoint: draft.entrypoint.as_str().into(),
            command: draft.command.as_str().into(),
            start_after: draft.start_after,
        });
        window.set_docker_container_images(ModelRc::from(models.images.clone()));
        window.set_docker_container_networks(ModelRc::from(models.networks.clone()));
        window.set_docker_container_caps(ModelRc::from(models.caps.clone()));
    });
}

/// 草稿有改动时清掉上一次创建失败留下的错误提示。
fn clear_error(window: &AppWindow) {
    if !window.get_docker_container_create_error().is_empty() {
        window.set_docker_container_create_error("".into());
    }
}

/// 打开向导：重置草稿，刷新可选项。
pub(crate) fn open(window: &AppWindow) {
    if window.get_docker_container_creating() {
        return;
    }
    DRAFT.with(|draft| *draft.borrow_mut() = Draft::default());
    window.set_docker_container_create_error("".into());
    apply(window);
    window.set_docker_container_dialog_open(true);
}

/// 用外部配置打开向导（克隆 / 导入）：整体替换草稿后直接显示。
///
/// 配置 → 草稿的映射与「导出」严格对称，唯一的信息损失是 `cap-drop`
/// —— 创建向导只支持 `--cap-add`，导入时丢弃并在命令层不体现。
pub(crate) fn open_with_config(window: &AppWindow, config: &ContainerConfig) {
    if window.get_docker_container_creating() {
        return;
    }
    let mut networks = config.network.networks.clone();
    let mode = match config.network.mode.as_str() {
        "host" => "host",
        "none" => "none",
        _ => "custom",
    };
    if mode == "custom" && networks.is_empty() {
        networks.push("bridge".to_string());
    }
    let cap_mode = if config.capabilities.privileged {
        "privileged"
    } else if config.capabilities.add.is_empty() {
        "default"
    } else {
        "custom"
    };
    let draft = Draft {
        image: config.image.clone(),
        name: config.name.clone(),
        restart: matches!(
            config.restart_policy.as_str(),
            "unless-stopped" | "always" | "on-failure"
        ),
        limit_resources: config.resources.cpu_shares.is_some() || config.resources.memory.is_some(),
        cpu_shares: config.resources.cpu_shares.unwrap_or(0).min(1024) as i32,
        memory: config.resources.memory.map(memory_arg).unwrap_or_default(),
        ports: config
            .ports
            .iter()
            .map(|port| PortRow {
                host: port.host.clone(),
                container: port.container.clone(),
                proto: if port.protocol.is_empty() {
                    "tcp".to_string()
                } else {
                    port.protocol.clone()
                },
            })
            .collect(),
        network_mode: mode.to_string(),
        networks: if mode == "custom" { networks } else { Vec::new() },
        ipv4: config.network.ipv4.clone().unwrap_or_default(),
        volumes: config
            .volumes
            .iter()
            .map(|volume| VolumeRow {
                source: volume.source.clone(),
                target: volume.target.clone(),
                read_only: volume.read_only,
            })
            .collect(),
        env: config
            .env
            .iter()
            .map(|env| EnvRow {
                key: env.key.clone(),
                value: env.value.clone(),
            })
            .collect(),
        cap_mode: cap_mode.to_string(),
        caps: config.capabilities.add.clone(),
        entrypoint: config.command.entrypoint.clone().unwrap_or_default(),
        command: config.command.args.join(" "),
        start_after: true,
    };
    DRAFT.with(|slot| *slot.borrow_mut() = draft);
    window.set_docker_container_create_error("".into());
    apply(window);
    window.set_docker_container_dialog_open(true);
}

/// 字节 → `--memory` 的写法：能被 GiB/MiB 整除就用 `g` / `m`，否则原样给字节。
fn memory_arg(bytes: u64) -> String {
    const MIB: u64 = 1024 * 1024;
    const GIB: u64 = 1024 * 1024 * 1024;
    if bytes >= GIB && bytes.is_multiple_of(GIB) {
        format!("{}g", bytes / GIB)
    } else if bytes >= MIB && bytes.is_multiple_of(MIB) {
        format!("{}m", bytes / MIB)
    } else {
        bytes.to_string()
    }
}

pub(crate) fn dismiss(window: &AppWindow) {
    if window.get_docker_container_creating() {
        return;
    }
    window.set_docker_container_dialog_open(false);
    window.set_docker_container_create_error("".into());
}

/// 标量字段：image / name / memory / ipv4 / entrypoint / command / cpu-shares。
pub(crate) fn set_field(window: &AppWindow, field: &str, value: &str) {
    clear_error(window);
    DRAFT.with(|draft| {
        let mut draft = draft.borrow_mut();
        match field {
            "image" => draft.image = value.trim().to_string(),
            "name" => draft.name = value.trim().to_string(),
            "memory" => draft.memory = value.trim().to_string(),
            "ipv4" => draft.ipv4 = value.trim().to_string(),
            "entrypoint" => draft.entrypoint = value.trim().to_string(),
            "command" => draft.command = value.trim().to_string(),
            "cpu-shares" => draft.cpu_shares = value.trim().parse().unwrap_or(0).clamp(0, 1024),
            "network-mode" => {
                draft.network_mode = value.to_string();
                // 切到 host / none 时把自定义网络与固定 IP 清掉，避免残留参数。
                if value != "custom" {
                    draft.networks.clear();
                    draft.ipv4.clear();
                } else if draft.networks.is_empty() {
                    draft.networks.push("bridge".to_string());
                }
            }
            "cap-mode" => {
                draft.cap_mode = value.to_string();
                if value != "custom" {
                    draft.caps.clear();
                }
            }
            _ => {}
        }
    });
    apply(window);
}

/// 布尔开关：restart / limit-resources / start-after。
pub(crate) fn set_flag(window: &AppWindow, field: &str, value: bool) {
    clear_error(window);
    DRAFT.with(|draft| {
        let mut draft = draft.borrow_mut();
        match field {
            "restart" => draft.restart = value,
            "limit-resources" => {
                draft.limit_resources = value;
                if !value {
                    draft.cpu_shares = 0;
                    draft.memory.clear();
                }
            }
            "start-after" => draft.start_after = value,
            _ => {}
        }
    });
    apply(window);
}

/// 追加一行：ports / volumes / env。
pub(crate) fn list_add(window: &AppWindow, list: &str) {
    clear_error(window);
    DRAFT.with(|draft| {
        let mut draft = draft.borrow_mut();
        match list {
            "ports" => draft.ports.push(PortRow {
                host: String::new(),
                container: String::new(),
                proto: "tcp".to_string(),
            }),
            "volumes" => draft.volumes.push(VolumeRow {
                source: String::new(),
                target: String::new(),
                read_only: false,
            }),
            "env" => draft.env.push(EnvRow {
                key: String::new(),
                value: String::new(),
            }),
            _ => {}
        }
    });
    apply(window);
}

pub(crate) fn list_remove(window: &AppWindow, list: &str, index: i32) {
    clear_error(window);
    let index = index.max(0) as usize;
    DRAFT.with(|draft| {
        let mut draft = draft.borrow_mut();
        match list {
            "ports" if index < draft.ports.len() => {
                draft.ports.remove(index);
            }
            "volumes" if index < draft.volumes.len() => {
                draft.volumes.remove(index);
            }
            "env" if index < draft.env.len() => {
                draft.env.remove(index);
            }
            _ => {}
        }
    });
    apply(window);
}

/// 单元格编辑：`list` 决定行类型，`field` 决定列。
pub(crate) fn cell_edit(window: &AppWindow, list: &str, index: i32, field: &str, value: &str) {
    clear_error(window);
    let index = index.max(0) as usize;
    DRAFT.with(|draft| {
        let mut draft = draft.borrow_mut();
        match (list, field) {
            ("ports", "host") if index < draft.ports.len() => {
                draft.ports[index].host = value.trim().to_string();
            }
            ("ports", "container") if index < draft.ports.len() => {
                draft.ports[index].container = value.trim().to_string();
            }
            ("ports", "proto") if index < draft.ports.len() => {
                draft.ports[index].proto = value.trim().to_string();
            }
            ("volumes", "source") if index < draft.volumes.len() => {
                draft.volumes[index].source = value.trim().to_string();
            }
            ("volumes", "target") if index < draft.volumes.len() => {
                draft.volumes[index].target = value.trim().to_string();
            }
            // 只读开关借 cell-edit 传：`"1"` = 勾上。
            ("volumes", "read-only") if index < draft.volumes.len() => {
                draft.volumes[index].read_only = value == "1";
            }
            ("env", "key") if index < draft.env.len() => {
                draft.env[index].key = value.trim().to_string();
            }
            ("env", "value") if index < draft.env.len() => {
                draft.env[index].value = value.to_string();
            }
            _ => {}
        }
    });
    apply(window);
}

/// 勾选网络 / capability。
pub(crate) fn toggle_item(window: &AppWindow, kind: &str, name: &str, on: bool) {
    clear_error(window);
    DRAFT.with(|draft| {
        let mut draft = draft.borrow_mut();
        let list = match kind {
            "network" => &mut draft.networks,
            "cap" => &mut draft.caps,
            _ => return,
        };
        let name = name.to_string();
        if on {
            if !list.iter().any(|item| item == &name) {
                list.push(name);
            }
        } else {
            list.retain(|item| item != &name);
        }
    });
    apply(window);
}

/// 下发创建：`docker create`，勾选「创建后启动」时再 `docker start`。
pub(crate) fn submit(
    window: &AppWindow,
    runtime: &Arc<Runtime>,
    handles: &std::rc::Rc<RefCell<std::collections::HashMap<String, SessionHandle>>>,
    key: &str,
) {
    if window.get_docker_container_creating() {
        return;
    }
    let fail = |message: &str| window.set_docker_container_create_error(message.into());
    let draft = DRAFT.with(|draft| draft.borrow().clone());
    if draft.image.is_empty() {
        fail(t("请填写镜像名称", "Please enter an image"));
        return;
    }
    if command::checked_container_name(&draft.name).is_err() {
        fail(t(
            "容器名称需为 1–63 位字母、数字、\"_\"、\".\" 或 \"-\"，并以字母或数字开头",
            "Container names may only contain 1–63 letters, digits, \"_\", \".\" and \"-\", and must start with a letter or digit",
        ));
        return;
    }

    let spec = command::ContainerSpec {
        image: draft.image.clone(),
        name: draft.name.clone(),
        restart_unless_stopped: draft.restart,
        cpu_shares: if draft.limit_resources {
            draft.cpu_shares.max(0) as u32
        } else {
            0
        },
        memory: if draft.limit_resources {
            draft.memory.clone()
        } else {
            String::new()
        },
        ports: draft
            .ports
            .iter()
            .map(|p| command::PortMap {
                host: p.host.clone(),
                container: p.container.clone(),
                proto: p.proto.clone(),
            })
            .collect(),
        network_mode: draft.network_mode.clone(),
        networks: draft.networks.clone(),
        ipv4: draft.ipv4.clone(),
        volumes: draft
            .volumes
            .iter()
            .map(|v| command::VolumeMap {
                source: v.source.clone(),
                target: v.target.clone(),
                read_only: v.read_only,
            })
            .collect(),
        env: draft
            .env
            .iter()
            .map(|e| (e.key.clone(), e.value.clone()))
            .collect(),
        privileged: draft.cap_mode == "privileged",
        cap_add: if draft.cap_mode == "custom" {
            draft.caps.clone()
        } else {
            Vec::new()
        },
        cap_drop: Vec::new(),
        entrypoint: draft.entrypoint.clone(),
        command: draft
            .command
            .split_whitespace()
            .map(str::to_string)
            .collect(),
    };
    let (elev, password) = elevation_and_password(window, key);
    let Ok(create_cmd) = command::container_create(&spec, &elev) else {
        fail(t(
            "参数不合法：请检查容器名、镜像、端口、内存、环境变量与网络设置",
            "Invalid settings — check the name, image, ports, memory, environment and network",
        ));
        return;
    };
    let Some(tab_id) = HUB.with(|hub| hub.borrow().hosts.get(key).map(|rt| rt.tab_id.clone())) else {
        fail(t(
            "当前主机没有可用的 SSH 会话",
            "No live SSH session for this host",
        ));
        return;
    };
    let Some(handle) = handles.borrow().get(&tab_id).map(|handle| SessionHandle {
        commands: handle.commands.clone(),
    }) else {
        fail(t(
            "会话已关闭，操作未下发",
            "The session closed; the action was not sent",
        ));
        return;
    };

    window.set_docker_container_create_error("".into());
    window.set_docker_container_creating(true);
    let start_after = draft.start_after;
    let name = draft.name.clone();
    let weak = window.as_weak();
    let key_owned = key.to_string();
    let runtime_owned = runtime.clone();
    runtime.spawn(async move {
        let rx = match password.clone() {
            Some(password) => {
                handle.exec_privileged(create_cmd, password, CREATE_TIMEOUT, OP_MAX_OUTPUT)
            }
            None => handle.exec(create_cmd, CREATE_TIMEOUT, OP_MAX_OUTPUT),
        };
        let created = rx.await;
        let mut failure: Option<String> = None;
        let mut container_id = String::new();
        match created {
            Err(_) => {
                failure = Some(
                    t(
                        "会话已关闭，创建结果未知",
                        "The session closed before the container was created",
                    )
                    .to_string(),
                )
            }
            Ok(res) if res.timed_out || res.error.is_some() || res.exit_code.unwrap_or(1) != 0 => {
                let detail = error_brief(&res.stderr);
                failure = Some(if detail.is_empty() {
                    t("创建容器失败", "Creating the container failed").to_string()
                } else {
                    format!("{}: {detail}", t("创建容器失败", "Creating the container failed"))
                });
            }
            Ok(res) => {
                container_id = res
                    .stdout
                    .lines()
                    .next()
                    .unwrap_or_default()
                    .trim()
                    .to_string();
            }
        }

        // 勾选「创建后启动」：创建成功才启动，失败原因回填同一弹窗。
        if failure.is_none()
            && start_after
            && let Ok(cmd) = command::start(&container_id, &elev)
        {
            let rx = match password {
                Some(password) => handle.exec_privileged(cmd, password, START_TIMEOUT, OP_MAX_OUTPUT),
                None => handle.exec(cmd, START_TIMEOUT, OP_MAX_OUTPUT),
            };
            if let Ok(res) = rx.await
                && (res.timed_out || res.error.is_some() || res.exit_code.unwrap_or(1) != 0)
            {
                let detail = error_brief(&res.stderr);
                failure = Some(if detail.is_empty() {
                    t("容器已创建，但启动失败", "Created, but starting it failed").to_string()
                } else {
                    format!(
                        "{}: {detail}",
                        t("容器已创建，但启动失败", "Created, but starting it failed")
                    )
                });
            }
        }

        let _ = slint::invoke_from_event_loop(move || {
            let Some(window) = weak.upgrade() else { return };
            window.set_docker_container_creating(false);
            match failure {
                Some(message) => {
                    window.set_docker_container_create_error(message.clone().into());
                    show_action(&window, message, true);
                }
                None => {
                    window.set_docker_container_dialog_open(false);
                    window.set_docker_container_create_error("".into());
                    show_action(
                        &window,
                        format!("{} {}", t("容器已创建", "Container created"), name),
                        false,
                    );
                    // 立刻刷新列表；新容器默认在最前面（docker ps 按创建时间倒序）。
                    let _ = runtime_owned;
                    super::refresh_section_now(&window, "containers");
                    let _ = &key_owned;
                }
            }
        });
    });
}
