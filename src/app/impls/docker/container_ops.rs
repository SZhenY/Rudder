//! 容器配置的克隆 / 导出 / 导入。
//!
//! - **克隆**：读源容器 inspect → 预填创建向导（端口随机、名称加 `-copy`），
//!   由用户在向导里确认后再 `docker create`；
//! - **导出配置**：同一份 inspect 转成 `rudder.container/v1` JSON 落盘；
//! - **导出文件系统**：`docker export` 到远端临时文件 → SFTP 下载 → 删临时；
//! - **导入配置**：读 JSON → 校验 schema → 预填向导（名称冲突自动加序号）。
//!
//! 两条导出路径都不直接改远端状态；唯一的副作用是 `/tmp` 下的临时 tar，
//! 无论成败都会删除。

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::Arc;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use i_slint_backend_winit::WinitWindowAccessor as _;
use slint::ComponentHandle;
use tokio::runtime::Runtime;

use crate::docker::{command, parse, ContainerConfig};
use crate::i18n::t;
use crate::sftp::SftpHandles;
use crate::ssh::SessionHandle;
use crate::ui::AppWindow;

use super::containers;
use super::{
    compose_host_label, elevation_and_password, error_brief, exec_on, set_pending, show_action,
    Pending, HUB, PS_MAX_OUTPUT, PS_TIMEOUT,
};

type Handles = Rc<RefCell<HashMap<String, SessionHandle>>>;

/// `docker export` 要写整份文件系统，给足 10 分钟。
const EXPORT_TIMEOUT: Duration = Duration::from_secs(600);
const OP_MAX_OUTPUT: usize = 128 * 1024;

thread_local! {
    static TRANSFER_SEQ: Cell<u64> = const { Cell::new(0) };
}
// ---------------------------------------------------------------------------
// 克隆
// ---------------------------------------------------------------------------

/// 按源容器的配置克隆：端口清空（随机分配），名称加 `-copy`。
pub(crate) fn clone(
    window: &AppWindow,
    runtime: &Arc<Runtime>,
    handles: &Handles,
    key: &str,
    id: &str,
) {
    let Some((tab_id, name)) = container_meta(key, id) else {
        return;
    };
    let (elev, password) = elevation_and_password(window, key);
    let Ok(cmd) = command::container_inspect(id, &elev) else {
        return;
    };
    let Some(rx) = exec_on(handles, &tab_id, cmd, password, PS_TIMEOUT, PS_MAX_OUTPUT) else {
        show_action(
            window,
            t("会话已关闭，无法读取容器配置", "The session closed; the config is unavailable"),
            true,
        );
        return;
    };
    let weak = window.as_weak();
    let key_owned = key.to_string();
    runtime.spawn(async move {
        let result = rx.await;
        let _ = slint::invoke_from_event_loop(move || {
            let Some(window) = weak.upgrade() else { return };
            let Ok(res) = result else { return };
            if res.timed_out || res.error.is_some() {
                show_action(
                    &window,
                    t("读取容器配置失败", "Reading the container failed"),
                    true,
                );
                return;
            }
            let Some(detail) = parse::parse_container_detail(&res.stdout) else {
                show_action(
                    &window,
                    t("解析容器配置失败", "Parsing the container failed"),
                    true,
                );
                return;
            };
            let mut config = ContainerConfig::from_detail(&detail, &compose_host_label(&key_owned));
            // 克隆：宿主端口全部交给 docker 随机分配，避免与原容器撞端口。
            for port in &mut config.ports {
                port.host.clear();
            }
            // 固定 IP 同样不能留：原容器还占着它，克隆必然撞 IP 创建失败。
            config.network.ipv4 = None;
            config.name = unique_name(&key_owned, &format!("{name}-copy"));
            containers::open_with_config(&window, &config);
            // 向导挂在主窗口上，而入口可能在详情窗里 —— 把主窗口提到前面。
            window.window().with_winit_window(|ww| ww.focus_window());
        });
    });
}

// ---------------------------------------------------------------------------
// 导出配置
// ---------------------------------------------------------------------------

pub(crate) fn export_config(
    window: &AppWindow,
    runtime: &Arc<Runtime>,
    handles: &Handles,
    key: &str,
    id: &str,
    local_path: &str,
) {
    let Some((tab_id, name)) = container_meta(key, id) else {
        return;
    };
    let local = PathBuf::from(local_path.trim());
    if local.as_os_str().is_empty() {
        return;
    }
    let (elev, password) = elevation_and_password(window, key);
    let Ok(cmd) = command::container_inspect(id, &elev) else {
        return;
    };
    let Some(rx) = exec_on(handles, &tab_id, cmd, password, PS_TIMEOUT, PS_MAX_OUTPUT) else {
        show_action(
            window,
            t("会话已关闭，无法读取容器配置", "The session closed; the config is unavailable"),
            true,
        );
        return;
    };
    set_pending(window, Pending::Container, id);
    let weak = window.as_weak();
    let key_owned = key.to_string();
    runtime.spawn(async move {
        let result = rx.await;
        let outcome = match result {
            Ok(res) if !res.timed_out && res.error.is_none() => {
                match parse::parse_container_detail(&res.stdout) {
                    Some(detail) => {
                        let config =
                            ContainerConfig::from_detail(&detail, &compose_host_label(&key_owned));
                        let text = serde_json::to_string_pretty(&config).unwrap_or_default();
                        std::fs::write(&local, text).map_err(|err| {
                            format!("{}: {err}", t("写入配置文件失败", "Writing the file failed"))
                        })
                    }
                    None => Err(t("解析容器配置失败", "Parsing the container failed").to_string()),
                }
            }
            _ => Err(t("读取容器配置失败", "Reading the container failed").to_string()),
        };
        let _ = slint::invoke_from_event_loop(move || {
            let Some(window) = weak.upgrade() else { return };
            set_pending(&window, Pending::Container, "");
            match outcome {
                Ok(()) => show_action(
                    &window,
                    format!("{} {}", t("容器配置已导出", "Config exported"), name),
                    false,
                ),
                Err(message) => show_action(&window, message, true),
            }
        });
    });
}

// ---------------------------------------------------------------------------
// 导出文件系统
// ---------------------------------------------------------------------------

pub(crate) fn export_filesystem(
    window: &AppWindow,
    runtime: &Arc<Runtime>,
    handles: &Handles,
    sftp_handles: &SftpHandles,
    key: &str,
    id: &str,
    local_path: &str,
) {
    let Some((tab_id, name)) = container_meta(key, id) else {
        return;
    };
    let local = PathBuf::from(local_path.trim());
    if local.as_os_str().is_empty() {
        return;
    }
    let (elev, password) = elevation_and_password(window, key);
    let remote = remote_temp();
    let Ok(export_cmd) = command::container_export(id, &remote, &elev) else {
        show_action(window, t("容器 ID 非法", "Invalid container id"), true);
        return;
    };
    let cleanup_cmd = command::remove_remote_file(&remote, &elev).ok();
    let Some(handle) = clone_handle(handles, &tab_id) else {
        show_action(
            window,
            t("会话已关闭，操作未下发", "The session closed; the action was not sent"),
            true,
        );
        return;
    };

    set_pending(window, Pending::Container, id);
    show_action(
        window,
        t("正在导出容器文件系统…", "Exporting the container filesystem…"),
        false,
    );

    let sftp = sftp_handles.clone();
    let transfer_id = next_transfer_id();
    let weak = window.as_weak();
    runtime.spawn(async move {
        let mut result: Result<(), String> = Ok(());
        let rx = match password.clone() {
            Some(password) => handle.exec_privileged(export_cmd, password, EXPORT_TIMEOUT, OP_MAX_OUTPUT),
            None => handle.exec(export_cmd, EXPORT_TIMEOUT, OP_MAX_OUTPUT),
        };
        match rx.await {
            Err(_) => {
                result = Err(t(
                    "会话已关闭，导出结果未知",
                    "The session closed during the export",
                )
                .to_string())
            }
            Ok(res) if res.timed_out || res.error.is_some() || res.exit_code.unwrap_or(1) != 0 => {
                let detail = error_brief(&res.stderr);
                result = Err(if detail.is_empty() {
                    t("导出容器失败", "Exporting the container failed").to_string()
                } else {
                    format!("{}: {detail}", t("导出容器失败", "Exporting the container failed"))
                });
            }
            Ok(_) => {
                if let Err(err) = crate::sftp::transfer_exact(
                    &sftp,
                    &tab_id,
                    local,
                    remote.clone(),
                    false,
                    transfer_id,
                )
                .await
                {
                    result = Err(format!("{}: {err}", t("下载容器归档失败", "Downloading failed")));
                }
            }
        }
        // 远端临时 tar 无论成败都删：`docker export` 的产物可能有几个 GB。
        if let Some(cmd) = cleanup_cmd {
            let rx = match password {
                Some(password) => {
                    handle.exec_privileged(cmd, password, PS_TIMEOUT, OP_MAX_OUTPUT)
                }
                None => handle.exec(cmd, PS_TIMEOUT, OP_MAX_OUTPUT),
            };
            let _ = rx.await;
        }
        let _ = slint::invoke_from_event_loop(move || {
            let Some(window) = weak.upgrade() else { return };
            set_pending(&window, Pending::Container, "");
            match result {
                Ok(()) => show_action(
                    &window,
                    format!("{} {}", t("容器已导出", "Container exported"), name),
                    false,
                ),
                Err(message) => show_action(&window, message, true),
            }
        });
    });
}

// ---------------------------------------------------------------------------
// 导入配置
// ---------------------------------------------------------------------------

pub(crate) fn import_config(window: &AppWindow, path: &str) {
    let text = match std::fs::read_to_string(path) {
        Ok(text) => text,
        Err(err) => {
            show_action(
                window,
                format!("{}: {err}", t("读取配置文件失败", "Reading the file failed")),
                true,
            );
            return;
        }
    };
    let config: ContainerConfig = match serde_json::from_str(&text) {
        Ok(config) => config,
        Err(err) => {
            show_action(
                window,
                format!(
                    "{}: {err}",
                    t("不是有效的容器配置文件", "Not a valid container config")
                ),
                true,
            );
            return;
        }
    };
    // 只认自己的格式：其它 JSON（含 compose 文件）一律拒绝，避免半截配置被误用。
    if !config.schema.starts_with("rudder.container/") {
        show_action(
            window,
            t(
                "这不是 Rudder 导出的容器配置",
                "This is not a Rudder container config",
            ),
            true,
        );
        return;
    }
    if config.image.trim().is_empty() {
        show_action(
            window,
            t("配置里缺少镜像名", "The config has no image"),
            true,
        );
        return;
    }
    let key = window.get_docker_active_host().to_string();
    let mut config = config;
    if config.name.trim().is_empty() {
        config.name = name_from_image(&config.image);
    }
    config.name = unique_name(&key, config.name.trim());
    containers::open_with_config(window, &config);
}

// ---------------------------------------------------------------------------
// 辅助
// ---------------------------------------------------------------------------

/// 容器展示名：导出弹窗标题与默认文件名用。
pub(crate) fn container_name(key: &str, id: &str) -> Option<String> {
    container_meta(key, id).map(|(_, name)| name)
}

fn container_meta(key: &str, id: &str) -> Option<(String, String)> {
    HUB.with(|hub| {
        let hub = hub.borrow();
        let rt = hub.hosts.get(key)?;
        let container = rt.containers.iter().find(|c| c.id == id)?;
        Some((rt.tab_id.clone(), container.name.clone()))
    })
}

fn clone_handle(handles: &Handles, tab_id: &str) -> Option<SessionHandle> {
    handles.borrow().get(tab_id).map(|handle| SessionHandle {
        commands: handle.commands.clone(),
    })
}

/// 与现有容器不重名：`x` → `x-2` → `x-3`（最多退让 50 次）。
fn unique_name(key: &str, base: &str) -> String {
    let existing: Vec<String> = HUB.with(|hub| {
        hub.borrow()
            .hosts
            .get(key)
            .map(|rt| rt.containers.iter().map(|c| c.name.clone()).collect())
            .unwrap_or_default()
    });
    if !existing.iter().any(|name| name == base) {
        return base.to_string();
    }
    for index in 2..=50 {
        let candidate = format!("{base}-{index}");
        if !existing.contains(&candidate) {
            return candidate;
        }
    }
    base.to_string()
}

/// `repo/name:tag` → `name`：配置里没写容器名时的兜底。
fn name_from_image(image: &str) -> String {
    // 只有冒号在最后一个 `/` 之后才算 tag —— `registry:5000/team/app` 的冒号是端口。
    let without_tag = match image.rsplit_once(':') {
        Some((head, tag)) if !tag.contains('/') => head,
        _ => image,
    };
    let last = without_tag.rsplit('/').next().unwrap_or(without_tag);
    if last.is_empty() {
        "container".to_string()
    } else {
        last.to_string()
    }
}

fn next_transfer_id() -> String {
    TRANSFER_SEQ.with(|seq| {
        let next = seq.get() + 1;
        seq.set(next);
        format!("docker-container-{next}")
    })
}

fn remote_temp() -> String {
    let ts = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    format!("/tmp/rudder-container-{ts}.tar")
}

#[cfg(test)]
mod tests {
    use super::*;

    const INSPECT: &str = r#"[{
        "Id": "sha256:9f2c1a3b4d5e6f70",
        "Name": "/gopeed",
        "Image": "sha256:aaaabbbbccccdddd",
        "Path": "/bin/sh",
        "Args": ["-c", "/app/start"],
        "State": {"Status": "running", "Pid": 42, "StartedAt": "2026-12-08T09:30:00Z"},
        "RestartCount": 1,
        "Config": {
            "Image": "liwei2633/gopeed:v2.0.0",
            "Entrypoint": ["/entry.sh"],
            "Cmd": ["-c", "/app/start"],
            "Env": ["TZ=Asia/Shanghai", "PUID=1000"]
        },
        "HostConfig": {
            "NetworkMode": "bridge",
            "RestartPolicy": {"Name": "unless-stopped"},
            "CpuShares": 512,
            "Memory": 536870912,
            "Privileged": false,
            "CapAdd": ["NET_ADMIN"]
        },
        "NetworkSettings": {
            "Ports": {"9999/tcp": [{"HostIp": "0.0.0.0", "HostPort": "10001"}]},
            "Networks": {"bridge": {"IPAddress": "172.17.0.2"}}
        },
        "Mounts": [{"Source": "/mnt/hub", "Destination": "/data", "RW": false}]
    }]"#;

    #[test]
    fn config_is_built_from_inspect() {
        let detail = parse::parse_container_detail(INSPECT).expect("detail");
        let config = ContainerConfig::from_detail(&detail, "user@host");
        assert_eq!(config.schema, crate::docker::container_config::SCHEMA);
        assert_eq!(config.name, "gopeed");
        assert_eq!(config.image, "liwei2633/gopeed:v2.0.0");
        assert_eq!(config.source_host, "user@host");
        assert_eq!(config.restart_policy, "unless-stopped");
        assert_eq!(config.resources.cpu_shares, Some(512));
        assert_eq!(config.resources.memory, Some(536870912));
        assert_eq!(config.ports.len(), 1);
        assert_eq!(config.ports[0].host, "10001");
        assert_eq!(config.ports[0].container, "9999");
        assert_eq!(config.network.mode, "custom");
        assert_eq!(config.network.networks, vec!["bridge"]);
        assert_eq!(config.network.ipv4.as_deref(), Some("172.17.0.2"));
        assert_eq!(config.volumes.len(), 1);
        assert!(config.volumes[0].read_only);
        assert_eq!(config.env.len(), 2);
        assert_eq!(config.capabilities.add, vec!["NET_ADMIN"]);
        assert_eq!(config.command.entrypoint.as_deref(), Some("/entry.sh"));
        // 命令用 Config.Cmd 原文，不用拼接串反推。
        assert_eq!(config.command.args, vec!["-c", "/app/start"]);
    }

    #[test]
    fn config_survives_a_json_roundtrip() {
        let detail = parse::parse_container_detail(INSPECT).expect("detail");
        let config = ContainerConfig::from_detail(&detail, "user@host");
        let text = serde_json::to_string_pretty(&config).expect("serialize");
        let back: ContainerConfig = serde_json::from_str(&text).expect("deserialize");
        assert_eq!(back.name, config.name);
        assert_eq!(back.image, config.image);
        assert_eq!(back.resources.memory, config.resources.memory);
        assert_eq!(back.ports.len(), config.ports.len());
        assert_eq!(back.network.networks, config.network.networks);
        assert_eq!(back.command.args, config.command.args);
    }

    #[test]
    fn config_tolerates_missing_and_unknown_fields() {
        // 只有 image 的最小文件：其余字段取默认值，未知字段忽略。
        let config: ContainerConfig =
            serde_json::from_str(r#"{"image":"nginx","unknown":123}"#).expect("parse");
        assert_eq!(config.image, "nginx");
        assert_eq!(config.schema, crate::docker::container_config::SCHEMA);
        assert_eq!(config.network.mode, "custom");
        assert!(config.ports.is_empty());
        assert_eq!(config.resources.memory, None);
    }

    #[test]
    fn name_from_image_strips_registry_and_tag() {
        assert_eq!(name_from_image("nginx:latest"), "nginx");
        assert_eq!(name_from_image("liwei2633/gopeed:v2"), "gopeed");
        assert_eq!(name_from_image("registry:5000/team/app:1.0"), "app");
        assert_eq!(name_from_image(""), "container");
    }
}
