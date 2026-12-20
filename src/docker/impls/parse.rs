//! Docker CLI 输出解析。纯函数，输入输出都不碰 Slint / SSH。

use std::collections::HashMap;

use serde::Deserialize;

use crate::docker::model::{
    ComposeProjectInfo, ComposeServiceInfo, ContainerState, DockerContainerInfo, DockerImageInfo,
    DockerNetworkInfo, NetworkIpam, RegistryRepo,
};

/// `docker ps --format '{{json .}}'` 的一行。
#[derive(Deserialize)]
struct PsRow {
    #[serde(rename = "ID")]
    id: String,
    #[serde(rename = "Names")]
    names: String,
    #[serde(rename = "Image")]
    image: String,
    #[serde(rename = "State")]
    state: String,
    #[serde(rename = "Status")]
    status: String,
    #[serde(rename = "Ports", default)]
    ports: String,
    #[serde(rename = "CreatedAt", default)]
    created: String,
    /// `k=v,k=v`；compose 项目的容器带 `com.docker.compose.project`。
    #[serde(rename = "Labels", default)]
    labels: String,
}

pub(crate) struct ParseResult {
    pub(crate) rows: Vec<DockerContainerInfo>,
    pub(crate) bad_lines: usize,
}

/// 逐行解析 `docker ps`。单行坏数据只计数，不影响其它行。
pub(crate) fn parse_ps(stdout: &str) -> ParseResult {
    let mut rows = Vec::new();
    let mut bad_lines = 0;
    for line in stdout.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        match serde_json::from_str::<PsRow>(line) {
            Ok(row) => {
                let state = ContainerState::parse(&row.state);
                rows.push(DockerContainerInfo {
                    id: row.id,
                    name: first_name(&row.names).to_string(),
                    image: row.image,
                    state,
                    status: row.status,
                    ports: mapped_ports(&row.ports),
                    created: row.created,
                    compose_project: compose_project(&row.labels),
                    compose_service: compose_service(&row.labels),
                });
            }
            Err(_) => bad_lines += 1,
        }
    }
    ParseResult { rows, bad_lines }
}

/// 通用逐行解析结果：单行坏数据只计数，不影响其它行。
pub(crate) struct Parsed<T> {
    pub(crate) rows: Vec<T>,
    pub(crate) bad_lines: usize,
}

#[derive(Deserialize)]
struct ImageRow {
    #[serde(rename = "ID")]
    id: String,
    #[serde(rename = "Repository", default)]
    repository: String,
    #[serde(rename = "Tag", default)]
    tag: String,
    #[serde(rename = "Size", default)]
    size: String,
    #[serde(rename = "CreatedAt", default)]
    created: String,
}

/// `docker images --format '{{json .}}'`。
pub(crate) fn parse_images(stdout: &str) -> Parsed<DockerImageInfo> {
    let mut rows = Vec::new();
    let mut bad_lines = 0;
    for line in stdout.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        match serde_json::from_str::<ImageRow>(line) {
            Ok(row) => {
                let dangling = row.repository == "<none>" || row.repository.is_empty();
                let tag = if row.tag.is_empty() {
                    "<none>".to_string()
                } else {
                    row.tag.clone()
                };
                rows.push(DockerImageInfo {
                    display_name: format!("{}:{}", row.repository, tag),
                    id: row.id,
                    repository: row.repository,
                    tag,
                    size: row.size,
                    created: short_created(&row.created),
                    dangling,
                });
            }
            Err(_) => bad_lines += 1,
        }
    }
    Parsed { rows, bad_lines }
}

/// `docker stats --no-stream --format '{{json .}}'` 的一行。
#[derive(Deserialize)]
struct StatsRow {
    #[serde(rename = "ID", default)]
    id: String,
    #[serde(rename = "CPUPerc", default)]
    cpu: String,
    #[serde(rename = "MemUsage", default)]
    mem: String,
    /// `rx / tx`，例如 `1.2kB / 3.4kB`。
    #[serde(rename = "NetIO", default)]
    net: String,
}

/// 一个容器的资源快照（列表页第二行、详情监控用）。
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ContainerStats {
    /// `3.10%`
    pub(crate) cpu: String,
    /// `186.66MB`（已去掉 ` / 上限`）
    pub(crate) mem: String,
    pub(crate) net_down: String,
    pub(crate) net_up: String,
}

/// 解析 `docker stats` 输出：短 ID → 资源快照。
pub(crate) fn parse_stats(stdout: &str) -> HashMap<String, ContainerStats> {
    let mut map = HashMap::new();
    for line in stdout.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let Ok(row) = serde_json::from_str::<StatsRow>(line) else {
            continue;
        };
        let key = normalize_image_id(&row.id);
        if key.is_empty() {
            continue;
        }
        let (down, up) = row
            .net
            .split_once('/')
            .map(|(rx, tx)| (rx.trim().to_string(), tx.trim().to_string()))
            .unwrap_or_else(|| (row.net.trim().to_string(), String::new()));
        map.insert(
            key,
            ContainerStats {
                cpu: row.cpu.trim().to_string(),
                mem: row
                    .mem
                    .split('/')
                    .next()
                    .unwrap_or_default()
                    .trim()
                    .to_string(),
                net_down: down,
                net_up: up,
            },
        );
    }
    map
}

// ---------------------------------------------------------------------------
// 容器详情（`docker inspect`）与资源采样
// ---------------------------------------------------------------------------

/// 一条端口绑定。`host_port` 为空表示只 expose、未发布。
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct PortBinding {
    pub(crate) host_ip: String,
    pub(crate) host_port: String,
    /// 容器侧端口（字符串，保留原始写法）。
    pub(crate) container: String,
    pub(crate) protocol: String,
}

impl PortBinding {
    /// `0.0.0.0:10001 → 9999/tcp`；`0.0.0.0` / `::` 视为「所有地址」不显示。
    pub(crate) fn display(&self) -> String {
        if self.host_port.is_empty() {
            return format!("{}/{}", self.container, self.protocol);
        }
        if self.host_ip.is_empty() || self.host_ip == "0.0.0.0" || self.host_ip == "::" {
            format!("{} → {}/{}", self.host_port, self.container, self.protocol)
        } else {
            format!(
                "{}:{} → {}/{}",
                self.host_ip, self.host_port, self.container, self.protocol
            )
        }
    }
}

/// 一条挂载。
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct MountInfo {
    /// `bind` / `volume` / `tmpfs`。
    pub(crate) kind: String,
    /// 卷名，`kind == volume` 时有效。
    pub(crate) name: String,
    /// bind 的宿主路径，或 volume 在宿主上的实际目录。
    pub(crate) source: String,
    pub(crate) target: String,
    pub(crate) read_only: bool,
}

impl MountInfo {
    pub(crate) fn display(&self) -> String {
        format!(
            "{} → {}（{}）",
            self.source,
            self.target,
            if self.read_only { "ro" } else { "rw" }
        )
    }
}

/// 一个接入的网络。
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct NetworkInfo {
    pub(crate) name: String,
    pub(crate) ip: String,
}

impl NetworkInfo {
    pub(crate) fn display(&self) -> String {
        if self.ip.is_empty() {
            self.name.clone()
        } else {
            format!("{} · {}", self.name, self.ip)
        }
    }
}

/// `docker inspect` 解析出的容器全貌：详情窗的概览 / 设置两页都由它派生。
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct ContainerDetail {
    /// 短 ID（12 位）。
    pub(crate) id: String,
    pub(crate) name: String,
    /// `Config.Image`，即用户写的 `repo:tag`。
    pub(crate) image: String,
    /// `Image`，短 ID。
    pub(crate) image_id: String,
    /// running / exited / paused / created / restarting / dead。
    pub(crate) state: String,
    pub(crate) started_at: String,
    pub(crate) finished_at: String,
    pub(crate) created: String,
    pub(crate) pid: i64,
    pub(crate) restart_count: u64,
    pub(crate) restart_policy: String,
    pub(crate) network_mode: String,
    /// `Path` + `Args`，一行。
    pub(crate) command: String,
    pub(crate) entrypoint: String,
    /// `Config.Cmd` 原始数组；空表示用镜像默认。导出配置写它，不用拼接串反推。
    pub(crate) cmd: Vec<String>,
    pub(crate) ports: Vec<PortBinding>,
    pub(crate) networks: Vec<NetworkInfo>,
    pub(crate) mounts: Vec<MountInfo>,
    pub(crate) env: Vec<String>,
    pub(crate) cpu_shares: u64,
    pub(crate) memory: u64,
    pub(crate) privileged: bool,
    pub(crate) cap_add: Vec<String>,
    pub(crate) cap_drop: Vec<String>,
}

/// 逐层取字符串；缺失或非字符串时返回空串。
fn pick_str(value: &serde_json::Value, path: &[&str]) -> String {
    let mut cursor = value;
    for key in path {
        cursor = match cursor.get(key) {
            Some(next) => next,
            None => return String::new(),
        };
    }
    match cursor {
        serde_json::Value::String(text) => text.clone(),
        serde_json::Value::Number(number) => number.to_string(),
        _ => String::new(),
    }
}

/// 逐层取整数；缺失时返回 0。
fn pick_u64(value: &serde_json::Value, path: &[&str]) -> u64 {
    let mut cursor = value;
    for key in path {
        cursor = match cursor.get(key) {
            Some(next) => next,
            None => return 0,
        };
    }
    cursor.as_u64().unwrap_or(0)
}

/// 取字符串数组（Env / CapAdd / Args）。
fn pick_list(value: &serde_json::Value, path: &[&str]) -> Vec<String> {
    let mut cursor = value;
    for key in path {
        cursor = match cursor.get(key) {
            Some(next) => next,
            None => return Vec::new(),
        };
    }
    cursor
        .as_array()
        .map(|items| {
            items
                .iter()
                .filter_map(|item| item.as_str().map(str::to_string))
                .collect()
        })
        .unwrap_or_default()
}

/// `2026-12-08T09:30:00.123456789Z` → `2026-12-08 09:30:00`；未设置的时间显示 `—`。
fn short_time(raw: &str) -> String {
    let raw = raw.trim();
    if raw.is_empty() || raw.starts_with("0001-01-01") {
        return "—".to_string();
    }
    // 只取到秒，保留原始时区（docker 一律给 UTC 的 Z）。
    let head: String = raw.chars().take(19).collect();
    head.replace('T', " ")
}

/// 解析 `docker inspect --type container` 的 JSON 数组（取第一个元素）。
pub(crate) fn parse_container_detail(stdout: &str) -> Option<ContainerDetail> {
    let root: serde_json::Value = serde_json::from_str(stdout.trim()).ok()?;
    let item = root.as_array()?.first()?;

    let name = pick_str(item, &["Name"]).trim_start_matches('/').to_string();
    let command = {
        let path = pick_str(item, &["Path"]);
        let args = pick_list(item, &["Args"]);
        if path.is_empty() {
            pick_list(item, &["Config", "Cmd"]).join(" ")
        } else if args.is_empty() {
            path
        } else {
            format!("{path} {}", args.join(" "))
        }
    };

    // 端口：key 是 `容器端口/协议`，值是宿主绑定（可能为 null = 仅 expose）。
    let mut ports: Vec<PortBinding> = Vec::new();
    if let Some(map) = item
        .get("NetworkSettings")
        .and_then(|v| v.get("Ports"))
        .and_then(|v| v.as_object())
    {
        for (key, bindings) in map {
            let (container, protocol) = key.split_once('/').unwrap_or((key.as_str(), "tcp"));
            let list = bindings.as_array().cloned().unwrap_or_default();
            if list.is_empty() {
                ports.push(PortBinding {
                    container: container.to_string(),
                    protocol: protocol.to_string(),
                    ..Default::default()
                });
                continue;
            }
            for binding in list {
                ports.push(PortBinding {
                    host_ip: pick_str(&binding, &["HostIp"]),
                    host_port: pick_str(&binding, &["HostPort"]),
                    container: container.to_string(),
                    protocol: protocol.to_string(),
                });
            }
        }
    }
    // docker 对同一条映射会给 IPv4（0.0.0.0）与 IPv6（::）各一条，展示与导出都只该
    // 保留一条 —— 否则详情页会出现两条一模一样的「映射 1 / 映射 2」。
    let mut unique: Vec<PortBinding> = Vec::with_capacity(ports.len());
    for port in ports {
        match unique.iter_mut().find(|existing| {
            existing.container == port.container
                && existing.protocol == port.protocol
                && existing.host_port == port.host_port
        }) {
            Some(existing) => {
                // 优先保留 0.0.0.0：它比 `::` 更能代表「所有地址」。
                if existing.host_ip != "0.0.0.0" && port.host_ip == "0.0.0.0" {
                    *existing = port;
                }
            }
            None => unique.push(port),
        }
    }
    let mut ports = unique;
    // 按容器侧端口排序：同一镜像多次导出顺序稳定，diff 才有意义。
    ports.sort_by(|a, b| {
        a.container
            .cmp(&b.container)
            .then_with(|| a.protocol.cmp(&b.protocol))
            .then_with(|| a.host_port.cmp(&b.host_port))
    });

    let mut networks: Vec<NetworkInfo> = Vec::new();
    if let Some(map) = item
        .get("NetworkSettings")
        .and_then(|v| v.get("Networks"))
        .and_then(|v| v.as_object())
    {
        for (name, net) in map {
            networks.push(NetworkInfo {
                name: name.clone(),
                ip: pick_str(net, &["IPAddress"]),
            });
        }
    }
    networks.sort_by(|a, b| a.name.cmp(&b.name));

    let mut mounts: Vec<MountInfo> = Vec::new();
    if let Some(list) = item.get("Mounts").and_then(|v| v.as_array()) {
        for mount in list {
            mounts.push(MountInfo {
                kind: pick_str(mount, &["Type"]),
                name: pick_str(mount, &["Name"]),
                source: pick_str(mount, &["Source"]),
                target: pick_str(mount, &["Destination"]),
                read_only: !mount.get("RW").and_then(|v| v.as_bool()).unwrap_or(true),
            });
        }
    }

    Some(ContainerDetail {
        id: normalize_image_id(&pick_str(item, &["Id"])),
        name,
        image: pick_str(item, &["Config", "Image"]),
        image_id: normalize_image_id(&pick_str(item, &["Image"])),
        state: pick_str(item, &["State", "Status"]),
        started_at: short_time(&pick_str(item, &["State", "StartedAt"])),
        finished_at: short_time(&pick_str(item, &["State", "FinishedAt"])),
        created: short_time(&pick_str(item, &["Created"])),
        pid: item
            .get("State")
            .and_then(|v| v.get("Pid"))
            .and_then(|v| v.as_i64())
            .unwrap_or(0),
        restart_count: pick_u64(item, &["RestartCount"]),
        restart_policy: {
            let name = pick_str(item, &["HostConfig", "RestartPolicy", "Name"]);
            if name.is_empty() {
                "no".to_string()
            } else {
                name
            }
        },
        network_mode: pick_str(item, &["HostConfig", "NetworkMode"]),
        command,
        entrypoint: pick_list(item, &["Config", "Entrypoint"]).join(" "),
        cmd: pick_list(item, &["Config", "Cmd"]),
        ports,
        networks,
        mounts,
        env: pick_list(item, &["Config", "Env"]),
        cpu_shares: pick_u64(item, &["HostConfig", "CpuShares"]),
        memory: pick_u64(item, &["HostConfig", "Memory"]),
        privileged: item
            .get("HostConfig")
            .and_then(|v| v.get("Privileged"))
            .and_then(|v| v.as_bool())
            .unwrap_or(false),
        cap_add: pick_list(item, &["HostConfig", "CapAdd"]),
        cap_drop: pick_list(item, &["HostConfig", "CapDrop"]),
    })
}

/// 一次资源采样的数值形式（曲线用；列表页仍用格式化字符串）。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct StatsSample {
    /// 0–100。
    pub(crate) cpu_pct: f32,
    pub(crate) mem_used: f64,
    pub(crate) mem_limit: f64,
    /// `NetIO` 是**累计**收发字节，速率要调用方两次采样差分。
    pub(crate) net_rx: f64,
    pub(crate) net_tx: f64,
}

/// `186.66MB` / `1.944GiB` / `1.2kB` → 字节。docker 混用十进制与二进制单位。
fn size_bytes(text: &str) -> f64 {
    let text = text.trim();
    let split = text
        .find(|c: char| !c.is_ascii_digit() && c != '.')
        .unwrap_or(text.len());
    let (number, unit) = text.split_at(split);
    let Ok(value) = number.parse::<f64>() else {
        return 0.0;
    };
    let factor = match unit.trim() {
        "B" | "" => 1.0,
        "kB" | "KB" => 1e3,
        "MB" => 1e6,
        "GB" => 1e9,
        "TB" => 1e12,
        "KiB" => 1024.0,
        "MiB" => 1024.0 * 1024.0,
        "GiB" => 1024.0 * 1024.0 * 1024.0,
        "TiB" => 1024.0 * 1024.0 * 1024.0 * 1024.0,
        _ => 1.0,
    };
    value * factor
}

/// 解析 `docker stats --no-stream` 的数值字段（只取第一行有效数据）。
pub(crate) fn parse_stats_sample(stdout: &str) -> Option<StatsSample> {
    for line in stdout.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let Ok(row) = serde_json::from_str::<StatsRow>(line) else {
            continue;
        };
        let cpu_pct = row
            .cpu
            .trim()
            .trim_end_matches('%')
            .parse::<f32>()
            .unwrap_or(0.0);
        let (mem_used, mem_limit) = row
            .mem
            .split_once('/')
            .map(|(used, limit)| (size_bytes(used), size_bytes(limit)))
            .unwrap_or((size_bytes(&row.mem), 0.0));
        let (net_rx, net_tx) = row
            .net
            .split_once('/')
            .map(|(rx, tx)| (size_bytes(rx), size_bytes(tx)))
            .unwrap_or((size_bytes(&row.net), 0.0));
        return Some(StatsSample {
            cpu_pct,
            mem_used,
            mem_limit,
            net_rx,
            net_tx,
        });
    }
    None
}

#[derive(Deserialize)]
struct ComposeRow {
    #[serde(rename = "Name")]
    name: String,
    #[serde(rename = "Status", default)]
    status: String,
    #[serde(rename = "ConfigFiles", default)]
    config_files: String,
}

/// `docker compose ls --all --format json`。
///
/// 正常输出是一段 JSON 数组（可能带缩进、可能是 `[]` / `null`）。老版本仍走
/// legacy `{{json .}}` 时，多个对象首尾相接且不带换行，用流式解析兜底。
pub(crate) fn parse_compose_ls(stdout: &str) -> Parsed<ComposeProjectInfo> {
    let trimmed = stdout.trim();
    if trimmed.is_empty() || trimmed == "null" {
        return Parsed {
            rows: Vec::new(),
            bad_lines: 0,
        };
    }
    if let Ok(raw) = serde_json::from_str::<Vec<ComposeRow>>(trimmed) {
        return Parsed {
            rows: compose_rows(raw),
            bad_lines: 0,
        };
    }
    let mut raw = Vec::new();
    let mut bad_lines = 0;
    for item in serde_json::Deserializer::from_str(trimmed).into_iter::<ComposeRow>() {
        match item {
            Ok(row) => raw.push(row),
            Err(_) => {
                bad_lines += 1;
                break;
            }
        }
    }
    Parsed {
        rows: compose_rows(raw),
        bad_lines,
    }
}

fn compose_rows(raw: Vec<ComposeRow>) -> Vec<ComposeProjectInfo> {
    raw.into_iter()
        .map(|row| {
            let (running, containers) = ComposeProjectInfo::parse_status(&row.status);
            ComposeProjectInfo {
                name: row.name,
                status: row.status,
                running,
                containers,
                config_files: row.config_files,
            }
        })
        .collect()
}

#[derive(Deserialize)]
struct ComposeServiceRow {
    #[serde(rename = "Name", alias = "Names", default)]
    name: String,
    #[serde(rename = "Service", default)]
    service: String,
    #[serde(rename = "State", default)]
    state: String,
    #[serde(rename = "Image", default)]
    image: String,
    #[serde(rename = "Ports", default)]
    ports: String,
}

/// `docker compose ps --format json`：老版本逐行输出对象，新版本整体是一个数组，两种都收。
pub(crate) fn parse_compose_ps(stdout: &str) -> Parsed<ComposeServiceInfo> {
    let trimmed = stdout.trim();
    if trimmed.is_empty() || trimmed == "null" {
        return Parsed {
            rows: Vec::new(),
            bad_lines: 0,
        };
    }
    let mut bad_lines = 0;
    let raw = if let Ok(list) = serde_json::from_str::<Vec<ComposeServiceRow>>(trimmed) {
        list
    } else {
        let mut rows = Vec::new();
        for line in trimmed.lines() {
            let line = line.trim();
            if line.is_empty() {
                continue;
            }
            match serde_json::from_str::<ComposeServiceRow>(line) {
                Ok(row) => rows.push(row),
                Err(_) => bad_lines += 1,
            }
        }
        rows
    };
    let rows = raw
        .into_iter()
        .filter_map(|row| {
            let name = if row.name.trim().is_empty() {
                row.service.clone()
            } else {
                row.name.clone()
            };
            if name.trim().is_empty() {
                return None;
            }
            Some(ComposeServiceInfo {
                name,
                service: row.service,
                state: row.state,
                image: row.image,
                ports: row.ports,
            })
        })
        .collect();
    Parsed { rows, bad_lines }
}

/// `docker ps` 的 `Labels`（`k=v,k=v`）里取某个键的值；空值视为未设置。
fn label_value(labels: &str, wanted: &str) -> Option<String> {
    labels.split(',').find_map(|pair| {
        let (key, value) = pair.split_once('=')?;
        let value = value.trim();
        (key.trim() == wanted && !value.is_empty()).then(|| value.to_string())
    })
}

/// compose 项目名 / 服务名：详情页按项目过滤容器时用，与列表的容器数同源。
fn compose_project(labels: &str) -> Option<String> {
    label_value(labels, "com.docker.compose.project")
}

fn compose_service(labels: &str) -> Option<String> {
    label_value(labels, "com.docker.compose.service")
}

#[derive(Deserialize)]
struct NetworkRow {
    #[serde(rename = "ID")]
    id: String,
    #[serde(rename = "Name")]
    name: String,
    #[serde(rename = "Driver", default)]
    driver: String,
    #[serde(rename = "Scope", default)]
    scope: String,
    /// `ls --format` 里是字符串 `"true"` / `"false"`；老版本 docker 无此字段。
    #[serde(rename = "IPv6", default)]
    ipv6: String,
    #[serde(rename = "Internal", default)]
    internal: String,
}

/// docker 的输出里布尔值有三种写法：字符串 `true` / `false`、`<no value>`、空串。
fn parse_bool(raw: &str) -> Option<bool> {
    match raw.trim().to_ascii_lowercase().as_str() {
        "true" | "1" | "yes" => Some(true),
        "false" | "0" | "no" => Some(false),
        _ => None,
    }
}

/// `docker network ls --format '{{json .}}'`。
pub(crate) fn parse_network_ls(stdout: &str) -> Parsed<DockerNetworkInfo> {
    let mut rows = Vec::new();
    let mut bad_lines = 0;
    for line in stdout.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        match serde_json::from_str::<NetworkRow>(line) {
            Ok(row) => rows.push(DockerNetworkInfo {
                id: row.id,
                name: row.name,
                driver: row.driver,
                scope: row.scope,
                ipv6: parse_bool(&row.ipv6),
                internal: parse_bool(&row.internal).unwrap_or(false),
            }),
            Err(_) => bad_lines += 1,
        }
    }
    Parsed { rows, bad_lines }
}

/// `network inspect` 的地址池结果。
pub(crate) struct NetworkDetail {
    pub(crate) name: String,
    pub(crate) ipam: NetworkIpam,
}

/// `docker network inspect --format '{{.Name}}|{{.Driver}}|{{.EnableIPv6}}|{{.Internal}}|{{range .IPAM.Config}}{{.Subnet}}~{{.Gateway}};{{end}}'`。
///
/// 每个网络一行。`host` / `null` 驱动的 `IPAM.Config` 为空，子网与网关留空即「无」。
/// 多个 `IPAM.Config`（双栈网络）用 `", "` 拼接，两项都展示。
pub(crate) fn parse_network_inspect(stdout: &str) -> Parsed<NetworkDetail> {
    let mut rows = Vec::new();
    let mut bad_lines = 0;
    for line in stdout.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let fields: Vec<&str> = line.splitn(5, '|').collect();
        if fields.len() < 5 {
            bad_lines += 1;
            continue;
        }
        let name = fields[0].trim();
        if name.is_empty() {
            bad_lines += 1;
            continue;
        }
        let mut subnets = Vec::new();
        let mut gateways = Vec::new();
        for config in fields[4].split(';') {
            let config = config.trim();
            if config.is_empty() {
                continue;
            }
            let (subnet, gateway) = config.split_once('~').unwrap_or((config, ""));
            push_if_value(&mut subnets, subnet);
            push_if_value(&mut gateways, gateway);
        }
        rows.push(NetworkDetail {
            name: name.to_string(),
            ipam: NetworkIpam {
                subnet: subnets.join(", "),
                gateway: gateways.join(", "),
                ipv6: parse_bool(fields[2]),
            },
        });
    }
    Parsed { rows, bad_lines }
}

/// `--format` 在字段缺失时输出 `<no value>`、`<nil>` 或空串，统一当作「无」。
fn push_if_value(out: &mut Vec<String>, raw: &str) {
    let raw = raw.trim();
    if raw.is_empty() || raw == "<no value>" || raw == "<nil>" || raw == "invalid" {
        return;
    }
    out.push(raw.to_string());
}

/// `ls -1 /sys/class/net`：远端网卡名，过滤 `lo`，供新增网络的「父接口」下拉使用。
pub(crate) fn parse_netifs(stdout: &str) -> Vec<String> {
    let mut out: Vec<String> = stdout
        .lines()
        .map(str::trim)
        .filter(|name| !name.is_empty() && *name != "lo")
        .map(ToOwned::to_owned)
        .collect();
    out.dedup();
    out
}

/// 一个容器所属的网络集合。
pub(crate) struct ContainerNetworks {
    pub(crate) name: String,
    pub(crate) networks: Vec<String>,
}

/// `docker inspect --format '{{.Name}}|{{.HostConfig.NetworkMode}}|{{range $k,$v := .NetworkSettings.Networks}}{{$k}},{{end}}'`。
///
/// 从容器侧汇总，`docker ps -a` 里的容器全部参与，停止的也算在内。所属网络是
/// `NetworkSettings.Networks` 的键与 `HostConfig.NetworkMode` 的并集（容器从未启动
/// 时后者仍有 `bridge`），排除 `default` 与 `container:<id>` 这类非网络名。
pub(crate) fn parse_container_networks(stdout: &str) -> Vec<ContainerNetworks> {
    let mut out = Vec::new();
    for line in stdout.lines() {
        let mut parts = line.split('|');
        let name = parts.next().unwrap_or("").trim().trim_start_matches('/');
        if name.is_empty() {
            continue;
        }
        let mode = parts.next().unwrap_or("").trim();
        let list = parts.next().unwrap_or("").trim();
        let mut networks: Vec<String> = list
            .split(',')
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(ToOwned::to_owned)
            .collect();
        if !mode.is_empty()
            && mode != "default"
            && !mode.starts_with("container:")
            && !networks.iter().any(|n| n == mode)
        {
            networks.push(mode.to_string());
        }
        if networks.is_empty() {
            continue;
        }
        out.push(ContainerNetworks {
            name: name.to_string(),
            networks,
        });
    }
    out
}

/// 镜像 ID 归一化：去掉 `sha256:`，取前 12 位小写十六进制。
pub(crate) fn normalize_image_id(raw: &str) -> String {
    let raw = raw.trim();
    let hex = raw.strip_prefix("sha256:").unwrap_or(raw);
    hex.chars().take(12).collect::<String>().to_ascii_lowercase()
}

/// `docker inspect --format '{{.Image}}'`：运行中容器引用的镜像 ID，每行一个。
///
/// 调用方只传运行中容器的 id，所以计数就是「被多少运行中容器使用」。非十六进制的
/// 行（例如混进来的报错）直接跳过，避免生成假 key。
pub(crate) fn parse_image_usage(stdout: &str) -> HashMap<String, u32> {
    let mut out: HashMap<String, u32> = HashMap::new();
    for line in stdout.lines() {
        let raw = line.trim();
        let hex = raw.strip_prefix("sha256:").unwrap_or(raw);
        if hex.len() < 12 || !hex.bytes().all(|byte| byte.is_ascii_hexdigit()) {
            continue;
        }
        *out.entry(normalize_image_id(raw)).or_insert(0) += 1;
    }
    out
}

/// `docker ps` 快照里 state == Running 的容器 id，保持 ps 顺序。
///
/// 「使用中」只算运行中的容器；与概览的「N 运行」同一判据。
pub(crate) fn running_container_ids(containers: &[DockerContainerInfo]) -> Vec<String> {
    containers
        .iter()
        .filter(|item| item.state == ContainerState::Running)
        .map(|item| item.id.clone())
        .collect()
}

/// 容器 inspect 输出 → 网络名 → 容器名（排序、去重）。
///
/// 含已停止容器：`docker network inspect` 的成员只含运行中的，停止后 endpooint
/// 消失，所以统一从容器侧汇总。空输入返回空 map（=「确实没有容器」）。
pub(crate) fn network_members_by_network(stdout: &str) -> HashMap<String, Vec<String>> {
    let mut map: HashMap<String, Vec<String>> = HashMap::new();
    for container in parse_container_networks(stdout) {
        for network in container.networks {
            map.entry(network).or_default().push(container.name.clone());
        }
    }
    for names in map.values_mut() {
        names.sort();
        names.dedup();
    }
    map
}

#[derive(Deserialize)]
struct SearchRow {
    #[serde(rename = "Name")]
    name: String,
    #[serde(rename = "Description", default)]
    description: String,
    #[serde(rename = "StarCount", default)]
    star_count: String,
    #[serde(rename = "IsOfficial", default)]
    is_official: String,
}

/// `docker search --format '{{json .}}'`：走远端 daemon 的 registry 配置 / 加速源。
pub(crate) fn parse_docker_search(stdout: &str) -> Parsed<RegistryRepo> {
    let mut rows = Vec::new();
    let mut bad_lines = 0;
    for line in stdout.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        match serde_json::from_str::<SearchRow>(line) {
            Ok(row) => {
                let stars = row.star_count.trim().parse::<i64>().unwrap_or(0);
                let official = row.is_official.eq_ignore_ascii_case("true")
                    || row.is_official.eq_ignore_ascii_case("[ok]");
                rows.push(RegistryRepo {
                    name: row.name,
                    description: row.description,
                    pulls: 0,
                    stars,
                    display_pulls: String::new(),
                    official,
                });
            }
            Err(_) => bad_lines += 1,
        }
    }
    Parsed { rows, bad_lines }
}

fn short_created(raw: &str) -> String {
    raw.trim().chars().take(19).collect()
}

/// `docker logs` 的 stdout/stderr 合并：stdout 在前，stderr 追加；按行截断到 `max_lines`。
pub(crate) fn parse_logs(stdout: &str, stderr: &str, max_lines: usize) -> (Vec<String>, bool) {
    let mut lines: Vec<String> = stdout.lines().map(ToOwned::to_owned).collect();
    if !stderr.trim().is_empty() {
        lines.extend(stderr.lines().map(ToOwned::to_owned));
    }
    let max_lines = max_lines.max(1);
    let truncated = lines.len() > max_lines;
    if truncated {
        lines.drain(..lines.len() - max_lines);
    }
    (lines, truncated)
}

/// `docker version --format '{{.Server.Version}}'`：取首行，空 / 含空白 / 超长视为未知。
pub(crate) fn parse_version(stdout: &str) -> Option<String> {
    let line = stdout.lines().next()?.trim();
    (!line.is_empty() && line.len() <= 64 && !line.contains(char::is_whitespace))
        .then(|| line.to_string())
}

/// `Names` 可能是逗号分隔的多个别名，列表只显示第一个。
fn first_name(names: &str) -> &str {
    names.split(',').next().unwrap_or("").trim()
}

/// 只保留真实端口映射（`host:port->container/tcp`）。
///
/// `docker ps` 的 `Ports` 里还会混着只声明未发布的项（如 `80/tcp`），以及 host
/// 网络容器的空串；这些对用户没有信息量，列表里一律不展示。
fn mapped_ports(ports: &str) -> String {
    split_ports(ports).join(", ")
}

/// 把 docker 的 `Ports` 字段拆成「每条映射一行」。
///
/// docker 用 `,` 分隔多个映射；只保留已发布项（含 `->`），
/// 只声明未发布的 `80/tcp` 与空串都不返回。
pub(crate) fn split_ports(ports: &str) -> Vec<String> {
    ports
        .split(',')
        .map(str::trim)
        .filter(|item| item.contains("->"))
        .map(str::to_string)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn first_name_takes_the_leading_alias() {
        assert_eq!(first_name("web,web-1"), "web");
        assert_eq!(first_name(" solo "), "solo");
        assert_eq!(first_name(""), "");
    }

    #[test]
    fn split_ports_returns_each_published_mapping() {
        assert_eq!(
            split_ports("0.0.0.0:3300->3300/tcp, :::3300->3300/tcp"),
            vec!["0.0.0.0:3300->3300/tcp", ":::3300->3300/tcp"]
        );
        assert_eq!(
            split_ports("0.0.0.0:8080->80/tcp, 80/tcp"),
            vec!["0.0.0.0:8080->80/tcp"]
        );
        assert!(split_ports("80/tcp").is_empty());
        assert!(split_ports("").is_empty());
    }

    #[test]
    fn ports_keep_only_published_mappings() {
        assert_eq!(
            mapped_ports("0.0.0.0:8080->80/tcp, 80/tcp"),
            "0.0.0.0:8080->80/tcp"
        );
        assert_eq!(
            mapped_ports("0.0.0.0:80->80/tcp, :::80->80/tcp"),
            "0.0.0.0:80->80/tcp, :::80->80/tcp"
        );
        assert_eq!(mapped_ports("80/tcp"), "");
        assert_eq!(mapped_ports(""), "");
    }

    #[test]
    fn parses_container_detail() {
        let stdout = r#"[{
            "Id": "sha256:9f2c1a3b4d5e6f708192a3b4c5d6e7f8",
            "Name": "/gopeed",
            "Created": "2026-12-01T02:03:04.567890123Z",
            "Path": "/bin/sh",
            "Args": ["-c", "/app/start"],
            "Image": "sha256:aaaabbbbccccddddeeeeffff00001111",
            "State": {
                "Status": "running",
                "Pid": 4242,
                "StartedAt": "2026-12-08T09:30:00.123456789Z",
                "FinishedAt": "0001-01-01T00:00:00Z"
            },
            "RestartCount": 3,
            "Config": {
                "Image": "liwei2633/gopeed:v2.0.0",
                "Entrypoint": ["/entry.sh"],
                "Env": ["TZ=Asia/Shanghai", "PUID=1000"]
            },
            "HostConfig": {
                "NetworkMode": "bridge",
                "RestartPolicy": {"Name": "unless-stopped"},
                "CpuShares": 512,
                "Memory": 536870912,
                "Privileged": true,
                "CapAdd": ["NET_ADMIN"],
                "CapDrop": ["MKNOD"]
            },
            "NetworkSettings": {
                "Ports": {
                    "9999/tcp": [
                        {"HostIp": "0.0.0.0", "HostPort": "10001"},
                        {"HostIp": "::", "HostPort": "10001"}
                    ],
                    "8080/tcp": null
                },
                "Networks": {"bridge": {"IPAddress": "172.17.0.2"}}
            },
            "Mounts": [
                {"Type": "bind", "Source": "/mnt/hub", "Destination": "/data", "RW": true},
                {"Type": "volume", "Name": "appdata", "Source": "/var/lib/docker/volumes/appdata/_data", "Destination": "/var/lib", "RW": true},
                {"Type": "bind", "Source": "/etc/localtime", "Destination": "/etc/localtime", "RW": false}
            ]
        }]"#;
        let detail = parse_container_detail(stdout).expect("detail");
        assert_eq!(detail.id, "9f2c1a3b4d5e");
        assert_eq!(detail.name, "gopeed");
        assert_eq!(detail.image, "liwei2633/gopeed:v2.0.0");
        assert_eq!(detail.image_id, "aaaabbbbcccc");
        assert_eq!(detail.state, "running");
        assert_eq!(detail.started_at, "2026-12-08 09:30:00");
        // 未设置的时间不能显示成 0001-01-01。
        assert_eq!(detail.finished_at, "—");
        assert_eq!(detail.created, "2026-12-01 02:03:04");
        assert_eq!(detail.pid, 4242);
        assert_eq!(detail.restart_count, 3);
        assert_eq!(detail.restart_policy, "unless-stopped");
        assert_eq!(detail.command, "/bin/sh -c /app/start");
        assert_eq!(detail.entrypoint, "/entry.sh");
        // 报文里没有 Config.Cmd 时为空数组（该镜像用 CMD 默认值）。
        assert!(detail.cmd.is_empty());
        // 已发布带宿主、未发布只写容器端口；`0.0.0.0` 前缀省略。
        let ports: Vec<String> = detail.ports.iter().map(|p| p.display()).collect();
        assert_eq!(ports, vec!["8080/tcp", "10001 → 9999/tcp"]);
        // 结构化字段：导出配置要拿原始端口号，不能只靠展示串。
        assert_eq!(detail.ports[1].host_port, "10001");
        assert_eq!(detail.ports[1].container, "9999");
        assert_eq!(detail.ports[1].protocol, "tcp");
        assert!(detail.ports[0].host_port.is_empty());

        let networks: Vec<String> = detail.networks.iter().map(|n| n.display()).collect();
        assert_eq!(networks, vec!["bridge · 172.17.0.2"]);
        assert_eq!(detail.networks[0].name, "bridge");

        let mounts: Vec<String> = detail.mounts.iter().map(|m| m.display()).collect();
        assert_eq!(
            mounts,
            vec![
                "/mnt/hub → /data（rw）",
                "/var/lib/docker/volumes/appdata/_data → /var/lib（rw）",
                "/etc/localtime → /etc/localtime（ro）",
            ]
        );
        assert_eq!(detail.mounts[0].kind, "bind");
        // 卷挂载要能拿到卷名：导出配置时用它，而不是宿主路径。
        assert_eq!(detail.mounts[1].kind, "volume");
        assert_eq!(detail.mounts[1].name, "appdata");
        assert!(detail.mounts[2].read_only);
        assert!(!detail.mounts[0].read_only);
        assert_eq!(detail.env.len(), 2);
        assert_eq!(detail.cpu_shares, 512);
        assert_eq!(detail.memory, 536870912);
        assert!(detail.privileged);
        assert_eq!(detail.cap_add, vec!["NET_ADMIN"]);
        assert_eq!(detail.cap_drop, vec!["MKNOD"]);

        assert!(parse_container_detail("").is_none());
        assert!(parse_container_detail("[]").is_none());
        assert!(parse_container_detail("not json").is_none());
    }

    #[test]
    fn parses_stats_sample_numbers() {
        // docker stats 混用十进制（kB/MB）与二进制（GiB）单位。
        let stdout = concat!(
            r#"{"ID":"9f2c","CPUPerc":"3.10%","MemUsage":"186.66MB / 1.944GiB","NetIO":"1.2kB / 3.4kB"}"#,
            "\n",
        );
        let sample = parse_stats_sample(stdout).expect("sample");
        assert!((sample.cpu_pct - 3.10).abs() < 0.01);
        assert!((sample.mem_used - 186.66e6).abs() < 1.0);
        assert!((sample.mem_limit - 1.944 * 1024.0 * 1024.0 * 1024.0).abs() < 1.0);
        assert!((sample.net_rx - 1200.0).abs() < 0.1);
        assert!((sample.net_tx - 3400.0).abs() < 0.1);
        assert!(parse_stats_sample("").is_none());
    }

    #[test]
    fn parses_stats_rows() {
        let stdout = concat!(
            r#"{"ID":"9f2c1a3b4d5e","CPUPerc":"3.10%","MemUsage":"186.66MB / 1.944GiB","NetIO":"1.2kB / 3.4kB"}"#,
            "\n",
            r#"{"ID":"aa11bb22cc33","CPUPerc":"0.04%","MemUsage":"43.12MB / 1.944GiB","NetIO":"0B / 0B"}"#,
            "\n",
            "garbage line\n",
        );
        let map = parse_stats(stdout);
        assert_eq!(map.len(), 2);
        let first = map.get("9f2c1a3b4d5e").expect("first row");
        assert_eq!(first.cpu, "3.10%");
        // 内存只留用量，不要 " / 上限"。
        assert_eq!(first.mem, "186.66MB");
        // NetIO 是 `rx / tx`：前者是下载。
        assert_eq!(first.net_down, "1.2kB");
        assert_eq!(first.net_up, "3.4kB");
        let second = map.get("aa11bb22cc33").expect("second row");
        assert_eq!(second.net_down, "0B");
        assert_eq!(second.net_up, "0B");
    }

    #[test]
    fn parses_images_json_lines() {
        let stdout = concat!(
            r#"{"ID":"sha256:abc","Repository":"alpine","Tag":"3.22","Size":"8.14MB","CreatedAt":"2026-11-06 02:01:07 +0800 CST"}"#,
            "\n",
            r#"{"ID":"sha256:def","Repository":"<none>","Tag":"<none>","Size":"0B","CreatedAt":"2026-01-01 00:00:00 +0000 UTC"}"#,
            "\nnot-json\n"
        );
        let out = parse_images(stdout);
        assert_eq!(out.rows.len(), 2);
        assert_eq!(out.bad_lines, 1);
        assert_eq!(out.rows[0].display_name, "alpine:3.22");
        assert_eq!(out.rows[0].created, "2026-11-06 02:01:07");
        assert!(!out.rows[0].dangling);
        assert!(out.rows[1].dangling);
    }

    #[test]
    fn parses_compose_status_and_rows() {
        assert_eq!(ComposeProjectInfo::parse_status("running(2)"), (true, 2));
        assert_eq!(ComposeProjectInfo::parse_status("exited(0)"), (false, 0));
        assert_eq!(ComposeProjectInfo::parse_status("unknown"), (false, 0));

        // `--format json`：带缩进的数组。
        let out = parse_compose_ls(
            r#"[
  {"Name":"easytier","Status":"running(1)","ConfigFiles":"/opt/easytier/docker-compose.yml"},
  {"Name":"homebox","Status":"exited(0)","ConfigFiles":"/opt/homebox/docker-compose.yml"}
]"#,
        );
        assert_eq!(out.rows.len(), 2);
        assert_eq!(out.bad_lines, 0);
        assert!(out.rows[0].running);
        assert!(!out.rows[1].running);
        assert!(out.rows[1].config_files.ends_with("docker-compose.yml"));

        // 老版本 legacy `{{json .}}`：多个对象首尾相接、没有换行。
        let out = parse_compose_ls(
            r#"{"Name":"a","Status":"running(2)","ConfigFiles":"/a.yml"}{"Name":"b","Status":"running(1)","ConfigFiles":"/b.yml"}"#,
        );
        assert_eq!(out.rows.len(), 2);
        assert_eq!(out.rows[0].name, "a");
        assert_eq!(out.rows[0].containers, 2);

        assert!(parse_compose_ls("[]").rows.is_empty());
        assert!(parse_compose_ls("null").rows.is_empty());
        assert!(parse_compose_ls("").rows.is_empty());
        assert_eq!(parse_compose_ls("not-json").bad_lines, 1);
    }

    #[test]
    fn parses_compose_ps_both_shapes() {
        // compose v2 新版本：整体数组。
        let out = parse_compose_ps(
            r#"[{"Name":"web-app-1","Service":"app","State":"running","Image":"nginx:alpine","Ports":"0.0.0.0:8080->80/tcp"},
                {"Name":"web-db-1","Service":"db","State":"exited","Image":"postgres:16","Ports":""}]"#,
        );
        assert_eq!(out.rows.len(), 2);
        assert_eq!(out.bad_lines, 0);
        assert_eq!(out.rows[0].service, "app");
        assert_eq!(out.rows[1].state, "exited");
        assert!(out.rows[1].ports.is_empty());

        // 老版本：逐行对象，坏行只计数。
        let out = parse_compose_ps(concat!(
            r#"{"Name":"a-1","Service":"a","State":"running"}"#,
            "\noops\n",
            r#"{"Name":"b-1","Service":"b","State":"created"}"#
        ));
        assert_eq!(out.rows.len(), 2);
        assert_eq!(out.bad_lines, 1);

        // 缺 Name 时退回 Service；两者都空则丢弃。
        let out = parse_compose_ps(r#"{"Service":"only-svc"}"#);
        assert_eq!(out.rows[0].name, "only-svc");
        assert!(parse_compose_ps(r#"{"Image":"x"}"#).rows.is_empty());
        assert!(parse_compose_ps("[]").rows.is_empty());
        assert!(parse_compose_ps("").rows.is_empty());
    }

    #[test]
    fn parses_networks_and_container_membership() {
        let out = parse_network_ls(concat!(
            r#"{"ID":"n1","Name":"bridge","Driver":"bridge","Scope":"local"}"#,
            "\nbad\n"
        ));
        assert_eq!(out.rows.len(), 1);
        assert_eq!(out.bad_lines, 1);
        assert_eq!(out.rows[0].driver, "bridge");

        let rows = parse_container_networks(concat!(
            "/web|bridge|backend,bridge,\n",
            "/old|default|bridge,\n",
            "/agent|container:abc||\n"
        ));
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0].name, "web");
        assert_eq!(rows[0].networks, vec!["backend", "bridge"]);
        assert_eq!(rows[1].name, "old");
        assert_eq!(rows[1].networks, vec!["bridge"]);
    }

    #[test]
    fn network_ls_reads_ipv6_and_internal() {
        let out = parse_network_ls(concat!(
            r#"{"ID":"n1","Name":"dual","Driver":"bridge","Scope":"local","IPv6":"true","Internal":"false"}"#,
            "\n",
            r#"{"ID":"n2","Name":"old","Driver":"bridge","Scope":"local"}"#
        ));
        assert_eq!(out.rows.len(), 2);
        assert_eq!(out.rows[0].ipv6, Some(true));
        assert!(!out.rows[0].internal);
        // 老版本 docker 没有这两个字段：ipv6 必须是「未知」而不是「已禁用」。
        assert_eq!(out.rows[1].ipv6, None);
        assert!(!out.rows[1].internal);
    }

    #[test]
    fn network_inspect_reads_ipam() {
        let out = parse_network_inspect(concat!(
            "mynet|bridge|false|false|172.18.0.0/16~172.18.0.1;\n",
            "dual|bridge|true|false|172.19.0.0/16~172.19.0.1;2001:db8::/64~2001:db8::1;\n",
            "host|host|false|false|\n",
            "none|null|false|false|\n",
            "weird|bridge|false|false|<no value>~<no value>;\n",
            "broken|bridge\n"
        ));
        assert_eq!(out.rows.len(), 5);
        assert_eq!(out.bad_lines, 1);
        assert_eq!(out.rows[0].ipam.subnet, "172.18.0.0/16");
        assert_eq!(out.rows[0].ipam.gateway, "172.18.0.1");
        assert_eq!(out.rows[1].ipam.subnet, "172.19.0.0/16, 2001:db8::/64");
        assert_eq!(out.rows[1].ipam.gateway, "172.19.0.1, 2001:db8::1");
        assert_eq!(out.rows[1].ipam.ipv6, Some(true));
        assert_eq!(out.rows[2].ipam.subnet, "");
        assert_eq!(out.rows[4].ipam.subnet, "");
        assert!(parse_network_inspect("").rows.is_empty());
    }

    #[test]
    fn netifs_filter_loopback() {
        assert_eq!(
            parse_netifs("lo\neth0\neth0.50\n\n"),
            vec!["eth0".to_string(), "eth0.50".to_string()]
        );
        assert!(parse_netifs("").is_empty());
        assert!(parse_netifs("lo\n").is_empty());
    }

    #[test]
    fn counts_running_container_images() {
        // 用户三台运行中容器引用的镜像；已停止的 easytier（452191afc864）不在这里。
        let usage = parse_image_usage(concat!(
            "sha256:062964a69725aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa\n",
            "sha256:d0aa3e6f1600bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb\n",
            "sha256:75dcd3f28c57cccccccccccccccccccccccccccccccccccccccccccccccc\n"
        ));
        assert_eq!(usage.len(), 3);
        assert_eq!(usage.get("062964a69725").copied(), Some(1));
        assert_eq!(usage.get("d0aa3e6f1600").copied(), Some(1));
        assert_eq!(usage.get("75dcd3f28c57").copied(), Some(1));
        assert!(!usage.contains_key("452191afc864"));

        // 同一个镜像跑了两个运行中容器。
        let twice = parse_image_usage("sha256:062964a69725\n062964a69725\n");
        assert_eq!(twice.get("062964a69725").copied(), Some(2));

        // 混进来的报错行不能变成假 key。
        assert!(parse_image_usage("Error: No such object: abc\n").is_empty());
        assert!(parse_image_usage("").is_empty());
    }

    #[test]
    fn running_ids_skip_stopped_and_paused() {
        let ps = concat!(
            r#"{"ID":"c1","Names":"web","Image":"nginx","State":"running","Status":"Up"}"#,
            "\n",
            r#"{"ID":"c2","Names":"old","Image":"alpine","State":"exited","Status":"Exited"}"#,
            "\n",
            r#"{"ID":"c3","Names":"paused","Image":"redis","State":"paused","Status":"Up (Paused)"}"#,
            "\n",
            r#"{"ID":"c4","Names":"db","Image":"postgres","State":"running","Status":"Up"}"#
        );
        let ids = running_container_ids(&parse_ps(ps).rows);
        assert_eq!(ids, vec!["c1".to_string(), "c4".to_string()]);
        assert!(running_container_ids(&[]).is_empty());
    }

    #[test]
    fn network_members_group_sort_and_dedup() {
        let map = network_members_by_network(concat!(
            "/web|bridge|backend,bridge,\n",
            "/web2|bridge|bridge,backend,\n",
            "/old|default|bridge,\n",
            "/agent|container:abc||\n"
        ));
        assert_eq!(map["backend"], vec!["web", "web2"]);
        assert_eq!(map["bridge"], vec!["old", "web", "web2"]);
        assert!(!map.contains_key("container:abc"));
        assert!(network_members_by_network("").is_empty());
    }

    #[test]
    fn normalizes_image_ids_for_matching() {
        assert_eq!(normalize_image_id("sha256:452191afc8641111"), "452191afc864");
        assert_eq!(normalize_image_id(" 062964A69725 "), "062964a69725");
    }

    #[test]
    fn ps_reads_compose_project_label() {
        let out = parse_ps(
            r#"{"ID":"c1","Names":"web","Image":"nginx","State":"running","Status":"Up","Labels":"com.docker.compose.project=easytier,com.docker.compose.service=web"}"#,
        );
        assert_eq!(out.rows.len(), 1);
        assert_eq!(out.rows[0].compose_project.as_deref(), Some("easytier"));

        let out = parse_ps(
            r#"{"ID":"c2","Names":"solo","Image":"alpine","State":"exited","Status":"Exited","Labels":""}"#,
        );
        assert!(out.rows[0].compose_project.is_none());
    }

    #[test]
    fn parses_docker_search_rows() {
        let out = parse_docker_search(concat!(
            r#"{"Description":"Official build of Nginx.","IsAutomated":"false","IsOfficial":"true","Name":"nginx","StarCount":"21000"}"#,
            "\n",
            r#"{"Description":"community","IsAutomated":"false","IsOfficial":"false","Name":"someone/app","StarCount":"12"}"#,
            "\nnot-json\n"
        ));
        assert_eq!(out.rows.len(), 2);
        assert_eq!(out.bad_lines, 1);
        assert_eq!(out.rows[0].name, "nginx");
        assert!(out.rows[0].official);
        assert_eq!(out.rows[0].stars, 21000);
        assert!(!out.rows[1].official);
    }

    #[test]
    fn parses_json_lines_and_ignores_bad_rows() {
        let stdout = concat!(
            r#"{"ID":"abc","Names":"web,web-1","Image":"nginx:1","State":"running","Status":"Up 3h","Ports":"0.0.0.0:80->80/tcp","CreatedAt":"2026-11-20"}"#,
            "\n",
            "not-json\n",
            r#"{"ID":"def","Names":"db","Image":"pg:16","State":"exited","Status":"Exited (0) 2h ago"}"#,
        );
        let out = parse_ps(stdout);
        assert_eq!(out.rows.len(), 2);
        assert_eq!(out.bad_lines, 1);
        assert_eq!(out.rows[0].name, "web");
        assert_eq!(out.rows[0].state, ContainerState::Running);
        assert_eq!(out.rows[1].state, ContainerState::Exited);
        assert!(out.rows[1].ports.is_empty());
        assert!(out.rows[1].created.is_empty());
    }

    #[test]
    fn empty_output_is_empty_result() {
        let out = parse_ps("\n \n");
        assert!(out.rows.is_empty());
        assert_eq!(out.bad_lines, 0);
    }

    #[test]
    fn logs_merge_and_tail() {
        let (lines, truncated) = parse_logs("a\nb\nc\n", "err\n", 2);
        assert_eq!(lines, vec!["c".to_string(), "err".to_string()]);
        assert!(truncated);
        let (lines, truncated) = parse_logs("only\n", "", 10);
        assert_eq!(lines, vec!["only".to_string()]);
        assert!(!truncated);
    }

    #[test]
    fn version_accepts_a_single_token_and_rejects_noise() {
        assert_eq!(parse_version("27.1.1\n"), Some("27.1.1".to_string()));
        assert_eq!(parse_version("24.0.7"), Some("24.0.7".to_string()));
        assert_eq!(parse_version(""), None);
        assert_eq!(parse_version("  \n"), None);
        assert_eq!(parse_version("cannot connect to the daemon"), None);
    }
}
