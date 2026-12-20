//! 容器配置（`rudder.container/v1`）：导出 / 导入的 JSON 契约。
//!
//! UI 的「导出容器配置」与 MCP 的 `docker_export_container_config` 共用同一份
//! 结构，避免两边字段漂移。字段全部 `#[serde(default)]`：老文件缺字段、新文件
//! 多字段都能读进来，只有 `schema` 前缀由调用方严格校验。

use crate::docker::parse::ContainerDetail;

/// 配置文件的 schema 标识；导入端只校验这个前缀。
pub(crate) const SCHEMA: &str = "rudder.container/v1";


// ---------------------------------------------------------------------------
// 配置 JSON
// ---------------------------------------------------------------------------

/// 导出 / 导入的契约。字段全部 `#[serde(default)]`：老文件缺字段、新文件多字段
/// 都能读进来，只有 `schema` 前缀会被严格校验。
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub(crate) struct ContainerConfig {
    pub(crate) schema: String,
    pub(crate) exported_at: String,
    pub(crate) source_host: String,
    pub(crate) name: String,
    pub(crate) image: String,
    pub(crate) restart_policy: String,
    pub(crate) resources: Resources,
    pub(crate) ports: Vec<PortCfg>,
    pub(crate) network: NetworkCfg,
    pub(crate) volumes: Vec<VolumeCfg>,
    pub(crate) env: Vec<EnvCfg>,
    pub(crate) capabilities: CapsCfg,
    pub(crate) command: CommandCfg,
}

#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub(crate) struct Resources {
    /// `null` = 不限制。
    pub(crate) cpu_shares: Option<u32>,
    /// 字节；`null` = 不限制。
    pub(crate) memory: Option<u64>,
}

#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub(crate) struct PortCfg {
    /// 宿主端口；空 = 由 docker 随机分配。
    pub(crate) host: String,
    pub(crate) container: String,
    pub(crate) protocol: String,
}

#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub(crate) struct NetworkCfg {
    /// custom / host / none。
    pub(crate) mode: String,
    pub(crate) networks: Vec<String>,
    pub(crate) ipv4: Option<String>,
}

#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub(crate) struct VolumeCfg {
    pub(crate) source: String,
    pub(crate) target: String,
    pub(crate) read_only: bool,
}

#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub(crate) struct EnvCfg {
    pub(crate) key: String,
    pub(crate) value: String,
}

#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub(crate) struct CapsCfg {
    pub(crate) privileged: bool,
    pub(crate) add: Vec<String>,
    pub(crate) drop: Vec<String>,
}

#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub(crate) struct CommandCfg {
    pub(crate) entrypoint: Option<String>,
    pub(crate) args: Vec<String>,
}

impl Default for NetworkCfg {
    fn default() -> Self {
        Self {
            // 与创建向导的默认一致：自定义 + bridge。
            mode: "custom".to_string(),
            networks: vec!["bridge".to_string()],
            ipv4: None,
        }
    }
}

impl Default for ContainerConfig {
    fn default() -> Self {
        Self {
            schema: SCHEMA.to_string(),
            exported_at: String::new(),
            source_host: String::new(),
            name: String::new(),
            image: String::new(),
            restart_policy: "no".to_string(),
            resources: Resources::default(),
            ports: Vec::new(),
            network: NetworkCfg::default(),
            volumes: Vec::new(),
            env: Vec::new(),
            capabilities: CapsCfg::default(),
            command: CommandCfg::default(),
        }
    }
}

impl ContainerConfig {
    /// inspect 结果 → 配置。端口保留原始宿主端口，克隆时再清空。
    pub(crate) fn from_detail(detail: &ContainerDetail, host: &str) -> Self {
        let ports = detail
            .ports
            .iter()
            .map(|port| PortCfg {
                host: port.host_port.clone(),
                container: port.container.clone(),
                protocol: port.protocol.clone(),
            })
            .collect();

        let network = match detail.network_mode.as_str() {
            "host" | "none" => NetworkCfg {
                mode: detail.network_mode.clone(),
                networks: Vec::new(),
                ipv4: None,
            },
            _ => {
                let mut networks: Vec<String> = detail
                    .networks
                    .iter()
                    .map(|net| net.name.clone())
                    .collect();
                if networks.is_empty() {
                    networks.push("bridge".to_string());
                }
                // 固定 IP 只在单网络下有意义，与创建向导的校验一致。
                let ipv4 = if networks.len() == 1 {
                    detail
                        .networks
                        .iter()
                        .find(|net| !net.ip.is_empty())
                        .map(|net| net.ip.clone())
                } else {
                    None
                };
                NetworkCfg {
                    mode: "custom".to_string(),
                    networks,
                    ipv4,
                }
            }
        };

        Self {
            schema: SCHEMA.to_string(),
            exported_at: chrono::Local::now()
                .to_rfc3339_opts(chrono::SecondsFormat::Secs, false),
            source_host: host.to_string(),
            name: detail.name.clone(),
            image: detail.image.clone(),
            restart_policy: detail.restart_policy.clone(),
            resources: Resources {
                cpu_shares: (detail.cpu_shares > 0).then_some(detail.cpu_shares as u32),
                memory: (detail.memory > 0).then_some(detail.memory),
            },
            ports,
            network,
            volumes: detail
                .mounts
                .iter()
                // 卷挂载写**卷名**：写宿主路径（/var/lib/docker/volumes/...）搬到
                // 另一台机器时路径不存在，docker 会建个空目录，数据静默丢失。
                .map(|mount| VolumeCfg {
                    source: if mount.kind == "volume" && !mount.name.is_empty() {
                        mount.name.clone()
                    } else {
                        mount.source.clone()
                    },
                    target: mount.target.clone(),
                    read_only: mount.read_only,
                })
                .collect(),
            env: detail
                .env
                .iter()
                .filter_map(|line| {
                    let (key, value) = line.split_once('=')?;
                    Some(EnvCfg {
                        key: key.to_string(),
                        value: value.to_string(),
                    })
                })
                .collect(),
            capabilities: CapsCfg {
                privileged: detail.privileged,
                add: detail.cap_add.clone(),
                drop: detail.cap_drop.clone(),
            },
            command: CommandCfg {
                entrypoint: (!detail.entrypoint.is_empty()).then(|| detail.entrypoint.clone()),
                args: detail.cmd.clone(),
            },
        }
    }
}

