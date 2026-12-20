//! 容器详情窗：概览 / 监控 / 设置三页签。
//!
//! 数据来源两条：`docker inspect`（一次性，概览与设置）与
//! `docker stats --no-stream`（每 2s 一次，监控曲线）。`NetIO` 是**累计**字节，
//! 速率由这里两次采样差分得出。
//!
//! 采样只在窗口可见时进行：关窗即停，避免占住串行的 exec 队列。

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;
use std::time::{Duration, Instant};

use slint::{ComponentHandle, ModelRc, VecModel};
use tokio::runtime::Runtime;

use crate::docker::{command, parse};
use crate::i18n::t;
use crate::ssh::SessionHandle;
use crate::ui::{AppWindow, DetailRow, DetailSection};

use super::super::sub_windows;
use super::{
    clone_container, compose_host_label, elevation_and_password, exec_on, HUB, PS_MAX_OUTPUT,
    PS_TIMEOUT,
};

/// 采样间隔与保留点数：2s × 60 = 2 分钟窗口。
const SAMPLE_EVERY: Duration = Duration::from_secs(2);
const HIST_LEN: usize = 60;

type Handles = Rc<RefCell<std::collections::HashMap<String, SessionHandle>>>;

/// 一次采样的结果（已折算成曲线用的比例与展示文本）。
#[derive(Default)]
struct Sample {
    cpu: f32,
    mem_ratio: f32,
    down: f32,
    up: f32,
    mem_text: String,
    down_text: String,
    up_text: String,
}

#[derive(Default)]
struct DetailState {
    key: String,
    tab_id: String,
    container_id: String,
    container_name: String,
    detail: Option<parse::ContainerDetail>,
    hist: Vec<Sample>,
    /// 上次采样的累计收发字节与时刻，用来差分出速率。
    last_net: Option<(f64, f64, Instant)>,
    busy: bool,
    /// 采样拍数：每 15 拍（约 30s）重新 inspect 一次，容器状态可能在窗口开着时变化。
    ticks: u32,
    timer: Option<slint::Timer>,
    /// 启停/重启后延时刷新一次详情（保持 Timer 存活直到触发）。
    action_timer: Option<slint::Timer>,
}

thread_local! {
    static STATE: RefCell<DetailState> = RefCell::new(DetailState::default());
}

/// 打开（或切换）详情窗。
pub(crate) fn open(
    window: &AppWindow,
    runtime: &Arc<Runtime>,
    handles: &Handles,
    key: &str,
    id: &str,
) {
    let Some((name, tab_id)) = HUB.with(|hub| {
        let hub = hub.borrow();
        let rt = hub.hosts.get(key)?;
        let container = rt.containers.iter().find(|c| c.id == id)?;
        Some((container.name.clone(), rt.tab_id.clone()))
    }) else {
        return;
    };

    // 换容器时历史必须清空：曲线是「这台容器最近的采样」，不能串台。
    STATE.with(|state| {
        *state.borrow_mut() = DetailState {
            key: key.to_string(),
            tab_id,
            container_id: id.to_string(),
            container_name: name,
            ..Default::default()
        };
    });

    let Some(detail) = sub_windows::ensure_detail(window) else {
        return;
    };
    detail.set_container(STATE.with(|s| s.borrow().container_name.clone()).into());
    detail.set_host(compose_host_label(key).into());
    detail.set_image("".into());
    detail.set_state_key("".into());
    detail.set_state_label(t("加载中", "Loading").into());
    detail.set_status_line("".into());
    detail.set_tab(0);
    detail.set_overview(empty_model());
    detail.set_settings(empty_model());
    detail.set_stats_ready(false);
    detail.set_has_ports(false);
    clear_curves(&detail);
    sub_windows::reveal_detail(window, &detail);

    // 「按此配置创建新容器」：与行菜单的复制容器走同一条路径。
    {
        let weak = window.as_weak();
        let runtime = runtime.clone();
        let handles = handles.clone();
        let key_owned = key.to_string();
        let id_owned = id.to_string();
        detail.on_duplicate(move || {
            if let Some(w) = weak.upgrade() {
                clone_container(&w, &runtime, &handles, &key_owned, &id_owned);
            }
        });
    }

    // 头部启停/重启：复用主 Docker 控制器的 act，操作完成后刷新一次详情与采样。
    {
        let weak = window.as_weak();
        let runtime_owned = runtime.clone();
        let handles_owned = handles.clone();
        let key_owned = key.to_string();
        let id_owned = id.to_string();
        detail.on_action(move |kind| {
            let Some(w) = weak.upgrade() else { return };
            super::act(&w, &runtime_owned, &handles_owned, &key_owned, &id_owned, kind);
            let weak2 = weak.clone();
            let rt = runtime_owned.clone();
            let hs = handles_owned.clone();
            let key2 = key_owned.clone();
            let id2 = id_owned.clone();
            let timer = slint::Timer::default();
            timer.start(
                slint::TimerMode::SingleShot,
                Duration::from_millis(900),
                move || {
                    let Some(w) = weak2.upgrade() else { return };
                    let same = STATE.with(|s| {
                        let s = s.borrow();
                        s.key == key2 && s.container_id == id2
                    });
                    if same {
                        fetch_inspect(&w, &rt, &hs);
                        sample_once(&w, &rt, &hs);
                    }
                },
            );
            STATE.with(|s| s.borrow_mut().action_timer = Some(timer));
        });
    }

    // 头部日志 / 端口映射 / 终端入口。
    {
        let weak = window.as_weak();
        let runtime_owned = runtime.clone();
        let handles_owned = handles.clone();
        let key_owned = key.to_string();
        let id_owned = id.to_string();
        detail.on_open_logs(move || {
            if let Some(w) = weak.upgrade() {
                super::fetch_logs(&w, &runtime_owned, &handles_owned, &key_owned, &id_owned);
            }
        });
    }
    {
        let weak = window.as_weak();
        let key_owned = key.to_string();
        let id_owned = id.to_string();
        detail.on_open_ports(move || {
            if let Some(w) = weak.upgrade() {
                super::open_port_map(&w, &key_owned, &id_owned);
            }
        });
    }
    {
        let weak = window.as_weak();
        let key_owned = key.to_string();
        let id_owned = id.to_string();
        detail.on_open_terminal(move || {
            if let Some(w) = weak.upgrade() {
                super::open_terminal(&w, &key_owned, &id_owned);
            }
        });
    }

    fetch_inspect(window, runtime, handles);
    sample_once(window, runtime, handles);
    start_timer(window, runtime, handles);
}

/// 停采样并清状态：由 `sub_windows::release_container_detail` 在关窗时调用。
pub(crate) fn stop_sampling() {
    // 整体替换即 drop 掉 `Timer`（drop 即注销），不必单独 stop。
    STATE.with(|state| *state.borrow_mut() = DetailState::default());
}

fn empty_model() -> ModelRc<DetailSection> {
    ModelRc::from(Rc::new(VecModel::from(Vec::<DetailSection>::new())))
}

fn clear_curves(detail: &crate::ui::DockerContainerDetailWindow) {
    detail.set_cpu_path("".into());
    detail.set_mem_path("".into());
    detail.set_net_down_path("".into());
    detail.set_net_up_path("".into());
    detail.set_cpu_value("".into());
    detail.set_mem_value("".into());
    detail.set_net_down_value("".into());
    detail.set_net_up_value("".into());
}

fn start_timer(window: &AppWindow, runtime: &Arc<Runtime>, handles: &Handles) {
    let weak = window.as_weak();
    let runtime = runtime.clone();
    let handles = handles.clone();
    let timer = slint::Timer::default();
    timer.start(slint::TimerMode::Repeated, SAMPLE_EVERY, move || {
        if let Some(window) = weak.upgrade() {
            sample_once(&window, &runtime, &handles);
            let refresh = STATE.with(|state| {
                let mut state = state.borrow_mut();
                state.ticks += 1;
                state.ticks % 15 == 0
            });
            if refresh {
                fetch_inspect(&window, &runtime, &handles);
            }
        }
    });
    STATE.with(|state| state.borrow_mut().timer = Some(timer));
}

/// 拉一次 `docker inspect`，回填头部与两个只读页。
fn fetch_inspect(window: &AppWindow, runtime: &Arc<Runtime>, handles: &Handles) {
    let Some((tab_id, container_id)) = STATE.with(|state| {
        let state = state.borrow();
        if state.tab_id.is_empty() || state.container_id.is_empty() {
            return None;
        }
        Some((state.tab_id.clone(), state.container_id.clone()))
    }) else {
        return;
    };
    let key = STATE.with(|state| state.borrow().key.clone());
    let (elev, password) = elevation_and_password(window, &key);
    let Ok(cmd) = command::container_inspect(&container_id, &elev) else {
        return;
    };
    let Some(rx) = exec_on(handles, &tab_id, cmd, password, PS_TIMEOUT, PS_MAX_OUTPUT) else {
        return;
    };
    let weak = window.as_weak();
    runtime.spawn(async move {
        let result = rx.await;
        let _ = slint::invoke_from_event_loop(move || {
            if weak.upgrade().is_none() {
                return;
            }
            let Ok(res) = result else { return };
            if res.timed_out || res.error.is_some() {
                return;
            }
            let Some(detail) = parse::parse_container_detail(&res.stdout) else {
                return;
            };
            STATE.with(|state| state.borrow_mut().detail = Some(detail));
            apply_detail();
        });
    });
}

/// 采一次资源快照，追加到历史并刷新曲线。
fn sample_once(window: &AppWindow, runtime: &Arc<Runtime>, handles: &Handles) {
    let Some((tab_id, container_id)) = STATE.with(|state| {
        let mut state = state.borrow_mut();
        // 上一次还没回来就跳过这一拍：exec 是串行的，堆积只会更慢。
        if state.busy || state.tab_id.is_empty() || state.container_id.is_empty() {
            return None;
        }
        state.busy = true;
        Some((state.tab_id.clone(), state.container_id.clone()))
    }) else {
        return;
    };
    let key = STATE.with(|state| state.borrow().key.clone());
    let (elev, password) = elevation_and_password(window, &key);
    let ids = [container_id];
    let Some(cmd) = command::container_stats(Some(&ids), &elev) else {
        STATE.with(|state| state.borrow_mut().busy = false);
        return;
    };
    let Some(rx) = exec_on(handles, &tab_id, cmd, password, PS_TIMEOUT, PS_MAX_OUTPUT) else {
        STATE.with(|state| state.borrow_mut().busy = false);
        return;
    };
    let weak = window.as_weak();
    runtime.spawn(async move {
        let result = rx.await;
        let _ = slint::invoke_from_event_loop(move || {
            if weak.upgrade().is_none() {
                return;
            }
            STATE.with(|state| {
                let mut state = state.borrow_mut();
                state.busy = false;
                let Ok(res) = result else { return };
                if res.timed_out || res.error.is_some() || res.exit_code.unwrap_or(1) != 0 {
                    return;
                }
                let Some(sample) = parse::parse_stats_sample(&res.stdout) else {
                    return;
                };
                // `NetIO` 是累计值：两次采样差分才是速率。第一次没有参照，记 0。
                let now = Instant::now();
                let (down, up) = match state.last_net {
                    Some((rx0, tx0, at)) => {
                        let secs = now.duration_since(at).as_secs_f64().max(0.5);
                        (
                            (sample.net_rx - rx0).max(0.0) / secs,
                            (sample.net_tx - tx0).max(0.0) / secs,
                        )
                    }
                    None => (0.0, 0.0),
                };
                state.last_net = Some((sample.net_rx, sample.net_tx, now));
                let mem_ratio = if sample.mem_limit > 0.0 {
                    (sample.mem_used / sample.mem_limit).clamp(0.0, 1.0) as f32
                } else {
                    0.0
                };
                let mem_text = if sample.mem_limit > 0.0 {
                    format!(
                        "{} / {}",
                        format_bytes(sample.mem_used),
                        format_bytes(sample.mem_limit)
                    )
                } else {
                    format_bytes(sample.mem_used)
                };
                state.hist.push(Sample {
                    cpu: (sample.cpu_pct / 100.0).clamp(0.0, 1.0),
                    mem_ratio,
                    down: down as f32,
                    up: up as f32,
                    mem_text,
                    down_text: format!("{}/s", format_bytes(down)),
                    up_text: format!("{}/s", format_bytes(up)),
                });
                if state.hist.len() > HIST_LEN {
                    state.hist.remove(0);
                }
            });
            apply_monitor();
        });
    });
}

fn apply_monitor() {
    let Some(detail) = sub_windows::detail_weak().upgrade() else {
        return;
    };
    let snapshot = STATE.with(|state| {
        let state = state.borrow();
        let last = state.hist.last()?;
        Some((
            state.hist.iter().map(|s| s.cpu).collect::<Vec<f32>>(),
            state.hist.iter().map(|s| s.mem_ratio).collect::<Vec<f32>>(),
            state.hist.iter().map(|s| s.down).collect::<Vec<f32>>(),
            state.hist.iter().map(|s| s.up).collect::<Vec<f32>>(),
            last.mem_text.clone(),
            last.down_text.clone(),
            last.up_text.clone(),
        ))
    });
    let Some((cpu, mem, down, up, mem_text, down_text, up_text)) = snapshot else {
        return;
    };
    // 上下行共用同一个峰值：两条线画在同一刻度上才可比。
    let peak = down
        .iter()
        .chain(up.iter())
        .fold(1.0_f32, |max, value| max.max(*value));
    let down_norm: Vec<f32> = down.iter().map(|v| (v / peak).clamp(0.0, 1.0)).collect();
    let up_norm: Vec<f32> = up.iter().map(|v| (v / peak).clamp(0.0, 1.0)).collect();

    detail.set_cpu_path(super::super::resource_ui::smooth_path(&cpu, 60).into());
    detail.set_mem_path(super::super::resource_ui::smooth_path(&mem, 60).into());
    detail.set_net_down_path(super::super::resource_ui::smooth_path(&down_norm, 60).into());
    detail.set_net_up_path(super::super::resource_ui::smooth_path(&up_norm, 60).into());
    detail.set_cpu_value(format!("{:.1}%", cpu.last().copied().unwrap_or(0.0) * 100.0).into());
    detail.set_mem_value(mem_text.into());
    detail.set_net_down_value(down_text.into());
    detail.set_net_up_value(up_text.into());
    detail.set_stats_ready(true);
}

/// 把 inspect 结果映射到头部与两个只读页。
fn apply_detail() {
    let Some(detail) = sub_windows::detail_weak().upgrade() else {
        return;
    };
    let Some(info) = STATE.with(|state| state.borrow().detail.clone()) else {
        return;
    };

    detail.set_container(info.name.as_str().into());
    detail.set_image(info.image.as_str().into());
    detail.set_state_key(info.state.as_str().into());
    detail.set_state_label(state_label(&info.state).into());
    detail.set_status_line(status_line(&info).into());
    detail.set_has_ports(!info.ports.is_empty());
    detail.set_overview(sections_to_model(overview_sections(&info)));
    detail.set_settings(sections_to_model(setting_sections(&info)));
}

fn state_label(state: &str) -> String {
    match state {
        "running" => t("运行中", "Running"),
        "exited" => t("已停止", "Exited"),
        "paused" => t("已暂停", "Paused"),
        "restarting" => t("重启中", "Restarting"),
        "created" => t("已创建", "Created"),
        "dead" => t("异常", "Dead"),
        other => other,
    }
    .to_string()
}

/// 副标题：运行中给启动时间，停止的给结束时间。
fn status_line(info: &parse::ContainerDetail) -> String {
    if info.state == "running" {
        format!("{} {}", t("启动于", "Started"), info.started_at)
    } else if info.finished_at != "—" {
        format!("{} {}", t("结束于", "Finished"), info.finished_at)
    } else {
        String::new()
    }
}

fn row(label: impl Into<slint::SharedString>, value: impl Into<slint::SharedString>) -> DetailRow {
    DetailRow {
        label: label.into(),
        value: value.into(),
        mono: false,
    }
}

fn mono_row(
    label: impl Into<slint::SharedString>,
    value: impl Into<slint::SharedString>,
) -> DetailRow {
    DetailRow {
        label: label.into(),
        value: value.into(),
        mono: true,
    }
}

/// 多值行：一条时 label 原样，多条加序号，空时显示 `—`。
fn push_list(rows: &mut Vec<DetailRow>, label: &str, values: &[String]) {
    if values.is_empty() {
        rows.push(row(label.to_string(), "—"));
        return;
    }
    if values.len() == 1 {
        rows.push(mono_row(label.to_string(), values[0].clone()));
        return;
    }
    for (index, value) in values.iter().enumerate() {
        rows.push(mono_row(format!("{label} {}", index + 1), value.clone()));
    }
}

fn section(title: String, rows: Vec<DetailRow>) -> DetailSection {
    DetailSection {
        title: title.into(),
        rows: ModelRc::from(Rc::new(VecModel::from(rows))),
    }
}

fn sections_to_model(sections: Vec<DetailSection>) -> ModelRc<DetailSection> {
    ModelRc::from(Rc::new(VecModel::from(sections)))
}

fn overview_sections(info: &parse::ContainerDetail) -> Vec<DetailSection> {
    let cpu = if info.cpu_shares == 0 {
        t("自动", "Auto").to_string()
    } else {
        info.cpu_shares.to_string()
    };
    let memory = if info.memory == 0 {
        t("自动", "Auto").to_string()
    } else {
        format_bytes(info.memory as f64)
    };
    let basic = vec![
        row(t("容器名称", "Container name"), info.name.clone()),
        mono_row(t("容器 ID", "Container ID"), info.id.clone()),
        mono_row(t("镜像名称", "Image name"), info.image.clone()),
        mono_row(t("镜像 ID", "Image ID"), info.image_id.clone()),
        row(t("启动时间", "Started at"), info.started_at.clone()),
        row(t("创建时间", "Created"), info.created.clone()),
        row(t("CPU 权重", "CPU shares"), cpu),
        row(t("内存限制", "Memory limit"), memory),
    ];

    let mut status = vec![
        row(t("状态", "State"), state_label(&info.state)),
        row(t("PID", "PID"), info.pid.to_string()),
        row(t("重启次数", "Restart count"), info.restart_count.to_string()),
        row(t("结束于", "Finished at"), info.finished_at.clone()),
        row(t("网络模式", "Network mode"), info.network_mode.clone()),
    ];
    if info.restart_policy != "no" {
        status.push(row(t("重启策略", "Restart policy"), info.restart_policy.clone()));
    }

    let mut ports = Vec::new();
    let port_text: Vec<String> = info.ports.iter().map(|p| p.display()).collect();
    push_list(&mut ports, t("映射", "Mapping"), &port_text);
    let mut networks = Vec::new();
    let network_text: Vec<String> = info.networks.iter().map(|n| n.display()).collect();
    push_list(&mut networks, t("网络", "Network"), &network_text);

    let mut storage = Vec::new();
    let mount_text: Vec<String> = info.mounts.iter().map(|m| m.display()).collect();
    push_list(&mut storage, t("挂载", "Mount"), &mount_text);

    let mut caps = vec![row(
        t("特权模式", "Privileged"),
        if info.privileged {
            t("已启用", "Enabled").to_string()
        } else {
            t("已禁用", "Disabled").to_string()
        },
    )];
    push_list(&mut caps, "cap-add", &info.cap_add);
    push_list(&mut caps, "cap-drop", &info.cap_drop);

    let mut env = Vec::new();
    push_list(&mut env, t("变量", "Variable"), &info.env);

    let mut command = Vec::new();
    if !info.entrypoint.is_empty() {
        command.push(mono_row(t("入口命令", "Entrypoint"), info.entrypoint.clone()));
    }
    if !info.command.is_empty() {
        command.push(mono_row(t("启动命令", "Command"), info.command.clone()));
    }
    if command.is_empty() {
        command.push(row(
            t("启动命令", "Command"),
            t("使用镜像默认", "Image default").to_string(),
        ));
    }

    vec![
        section(t("基本信息", "Basic info").to_string(), basic),
        section(t("状态", "State").to_string(), status),
        section(t("端口", "Ports").to_string(), ports),
        section(t("网络", "Networks").to_string(), networks),
        section(t("存储", "Storage").to_string(), storage),
        section(t("功能", "Capabilities").to_string(), caps),
        section(t("环境变量", "Environment").to_string(), env),
        section(t("启动命令", "Command").to_string(), command),
    ]
}

fn setting_sections(info: &parse::ContainerDetail) -> Vec<DetailSection> {
    let cpu = if info.cpu_shares == 0 {
        t("自动（未限制）", "Automatic (unlimited)").to_string()
    } else {
        info.cpu_shares.to_string()
    };
    let memory = if info.memory == 0 {
        t("自动（未限制）", "Automatic (unlimited)").to_string()
    } else {
        format_bytes(info.memory as f64)
    };
    let resources = vec![
        row(t("CPU 权重", "CPU shares"), cpu),
        row(t("内存上限", "Memory limit"), memory),
        row(
            t("重启策略", "Restart policy"),
            if info.restart_policy == "no" {
                t("不自动重启", "No auto restart").to_string()
            } else {
                info.restart_policy.clone()
            },
        ),
    ];

    let mut volumes = Vec::new();
    let mount_text: Vec<String> = info.mounts.iter().map(|m| m.display()).collect();
    push_list(&mut volumes, t("挂载", "Mount"), &mount_text);

    let mut env = Vec::new();
    push_list(&mut env, t("变量", "Variable"), &info.env);

    let mut caps = vec![row(
        t("特权模式", "Privileged"),
        if info.privileged {
            t("已启用", "Enabled").to_string()
        } else {
            t("已禁用", "Disabled").to_string()
        },
    )];
    push_list(&mut caps, "cap-add", &info.cap_add);
    push_list(&mut caps, "cap-drop", &info.cap_drop);

    let mut command = Vec::new();
    if !info.entrypoint.is_empty() {
        command.push(mono_row(t("入口命令", "Entrypoint"), info.entrypoint.clone()));
    }
    if !info.command.is_empty() {
        command.push(mono_row(t("启动命令", "Command"), info.command.clone()));
    }
    if command.is_empty() {
        command.push(row(
            t("启动命令", "Command"),
            t("使用镜像默认", "Image default").to_string(),
        ));
    }

    vec![
        section(t("资源与重启", "Resources & restart").to_string(), resources),
        section(t("存储", "Storage").to_string(), volumes),
        section(t("环境变量", "Environment").to_string(), env),
        section(t("功能与权限", "Capabilities").to_string(), caps),
        section(t("启动命令", "Command").to_string(), command),
    ]
}

/// 字节 → `186.66 MB`；docker 的 stats 用十进制单位，这里保持一致。
fn format_bytes(bytes: f64) -> String {
    const UNITS: [&str; 5] = ["B", "kB", "MB", "GB", "TB"];
    let mut value = bytes.max(0.0);
    let mut index = 0;
    while value >= 1000.0 && index + 1 < UNITS.len() {
        value /= 1000.0;
        index += 1;
    }
    if index == 0 {
        format!("{value:.0} {}", UNITS[index])
    } else {
        format!("{value:.2} {}", UNITS[index])
    }
}
