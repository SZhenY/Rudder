//! Docker MCP 工具：参数 → `crate::docker` 命令 → 现有 SSH exec → 解析。
//!
//! 命令与解析全部复用 UI 控制器同一份 `crate::docker`，这里只做 MCP 参数校验与
//! host/tab 解析，避免两套实现漂移。

use std::time::Duration;

use serde_json::{Value, json};

use super::args::{bool_arg, int_arg, opt_str_arg, str_arg};
use super::text::truncate_chars;
use super::types::{McpError, SharedState};
use crate::config::SessionKind;
use crate::docker::classify::classify as classify_docker;
use crate::docker::{command, parse, DockerHostKey};

const READ_TIMEOUT: Duration = Duration::from_secs(20);

pub(super) async fn call(state: &SharedState, name: &str, args: &Value) -> Result<Value, McpError> {
    let (tab_id, host) = resolve_session(state, args)?;
    // MCP 没有交互输入，也不能读会话里的提权密码：只支持直连或免密 sudo。
    let elev = if state.config().docker_use_sudo {
        command::Elevation::sudo_nopass("")
    } else {
        command::Elevation::direct()
    };
    match name {
        "docker_list_containers" => {
            let all = bool_arg(args, "all", true);
            let res = exec(state, &tab_id, command::ps(all, &elev), READ_TIMEOUT, 512 * 1024).await?;
            let parsed = parse::parse_ps(&res.stdout);
            let running = parsed
                .rows
                .iter()
                .filter(|c| c.state == crate::docker::ContainerState::Running)
                .count();
            Ok(json!({
                "host": host,
                "tab_id": tab_id,
                "total": parsed.rows.len(),
                "running": running,
                "bad_lines": parsed.bad_lines,
                "containers": parsed.rows.iter().map(|c| json!({
                    "id": c.id,
                    "name": c.name,
                    "image": c.image,
                    "state": c.state.key(),
                    "status": c.status,
                    "ports": c.ports,
                    "created": c.created,
                })).collect::<Vec<_>>(),
            }))
        }
        "docker_container_logs" => {
            let container = str_arg(args, "container_id")?;
            let tail = int_arg(args, "tail", 200, 1, 2000) as u32;
            let timestamps = bool_arg(args, "timestamps", false);
            let cmd = command::logs(&container, tail, timestamps, &elev)
                .map_err(|_| McpError::Invalid("invalid container_id".into()))?;
            let res = exec(state, &tab_id, cmd, READ_TIMEOUT, 512 * 1024).await?;
            let (lines, truncated) = parse::parse_logs(&res.stdout, &res.stderr, tail as usize);
            Ok(json!({
                "host": host,
                "tab_id": tab_id,
                "container_id": container,
                "lines": lines.iter().map(|l| truncate_chars(l.clone(), 2000).0).collect::<Vec<_>>(),
                "truncated": truncated,
            }))
        }
        "docker_list_images" => {
            let res = exec(state, &tab_id, command::images(&elev), READ_TIMEOUT, 512 * 1024).await?;
            let parsed = parse::parse_images(&res.stdout);
            // 「使用中」按运行中容器统计，与界面口径一致：停止的容器不算占用。
            let usage = image_usage_map(state, &tab_id, &elev).await;
            Ok(json!({
                "host": host,
                "tab_id": tab_id,
                "total": parsed.rows.len(),
                "bad_lines": parsed.bad_lines,
                "usage_known": usage.is_some(),
                "images": parsed.rows.iter().map(|image| {
                    let used = usage.as_ref()
                        .and_then(|map| map.get(&parse::normalize_image_id(&image.id)).copied());
                    json!({
                        "id": image.id,
                        "repository": image.repository,
                        "tag": image.tag,
                        "name": image.display_name,
                        "size": image.size,
                        "created": image.created,
                        "dangling": image.dangling,
                        "in_use": used.is_some_and(|count| count > 0),
                        "use_count": used.unwrap_or(0),
                    })
                }).collect::<Vec<_>>(),
            }))
        }
        "docker_pull_image" => {
            let image = str_arg(args, "image")?;
            let (reference, _registry) = command::normalize_image_ref(&image)
                .ok_or_else(|| McpError::Invalid(format!("invalid image reference: {image}")))?;
            let cmd = command::image_pull(&reference, &elev)
                .map_err(|_| McpError::Invalid("invalid image reference".into()))?;
            let res = exec(state, &tab_id, cmd, Duration::from_secs(300), 512 * 1024).await?;
            let tail: Vec<String> = res
                .stdout
                .lines()
                .filter(|line| !line.trim().is_empty())
                .rev()
                .take(8)
                .map(|line| truncate_chars(line.to_string(), 400).0)
                .collect::<Vec<_>>()
                .into_iter()
                .rev()
                .collect();
            Ok(json!({
                "host": host,
                "tab_id": tab_id,
                "image": reference,
                "ok": true,
                "output_tail": tail,
            }))
        }
        "docker_remove_image" => {
            let image = str_arg(args, "image_id")?;
            let force = bool_arg(args, "force", false);
            let cmd = command::image_rm(&image, force, &elev)
                .map_err(|_| McpError::Invalid("invalid image_id".into()))?;
            exec(state, &tab_id, cmd, Duration::from_secs(120), 64 * 1024).await?;
            Ok(json!({
                "host": host,
                "tab_id": tab_id,
                "image_id": image,
                "force": force,
                "ok": true,
            }))
        }
        "docker_prune_images" => {
            let cmd = command::image_prune_all(&elev);
            let res = exec(state, &tab_id, cmd, Duration::from_secs(180), 128 * 1024).await?;
            Ok(json!({
                "host": host,
                "tab_id": tab_id,
                "ok": true,
                "output": truncate_chars(res.stdout.trim().to_string(), 4000).0,
            }))
        }
        "docker_save_image" => {
            let image = str_arg(args, "image_id")?;
            let path = str_arg(args, "path")?;
            let cmd = command::image_save(&image, &path, &elev)
                .map_err(|_| McpError::Invalid("invalid image_id or path".into()))?;
            exec(state, &tab_id, cmd, Duration::from_secs(600), 64 * 1024).await?;
            Ok(json!({
                "host": host,
                "tab_id": tab_id,
                "image_id": image,
                "path": path,
                "ok": true,
            }))
        }
        "docker_load_image" => {
            let path = str_arg(args, "path")?;
            let cmd = command::image_load(&path, &elev)
                .map_err(|_| McpError::Invalid("invalid path".into()))?;
            let res = exec(state, &tab_id, cmd, Duration::from_secs(600), 128 * 1024).await?;
            Ok(json!({
                "host": host,
                "tab_id": tab_id,
                "path": path,
                "ok": true,
                "output": truncate_chars(res.stdout.trim().to_string(), 2000).0,
            }))
        }
        _ => {
            let container = str_arg(args, "container_id")?;
            let timeout_ms = int_arg(args, "timeout_ms", 30_000, 5_000, 120_000);
            let force = bool_arg(args, "force", false);
            let (cmd, action) = match name {
                "docker_start_container" => (
                    command::start(&container, &elev).map_err(|_| McpError::Invalid("invalid container_id".into()))?,
                    "start",
                ),
                "docker_stop_container" => (
                    command::stop(&container, &elev).map_err(|_| McpError::Invalid("invalid container_id".into()))?,
                    "stop",
                ),
                "docker_restart_container" => (
                    command::restart(&container, &elev).map_err(|_| McpError::Invalid("invalid container_id".into()))?,
                    "restart",
                ),
                "docker_remove_container" if force => (
                    command::remove(&container, true, &elev).map_err(|_| McpError::Invalid("invalid container_id".into()))?,
                    "remove",
                ),
                "docker_remove_container" => (
                    command::remove_sequence(&container, &elev).map_err(|_| McpError::Invalid("invalid container_id".into()))?,
                    "remove",
                ),
                _ => return Err(McpError::Invalid(format!("unknown tool: {name}"))),
            };
            let res = exec(
                state,
                &tab_id,
                cmd,
                Duration::from_millis(timeout_ms),
                64 * 1024,
            )
            .await?;
            let ok = !res.timed_out && res.error.is_none() && res.exit_code.unwrap_or(1) == 0;
            if !ok {
                return Err(McpError::TransferFailed(format!(
                    "docker {action} failed: {}",
                    if res.stderr.trim().is_empty() {
                        format!("exit code {:?}", res.exit_code)
                    } else {
                        truncate_chars(res.stderr.trim().to_string(), 400).0
                    }
                )));
            }
            Ok(json!({
                "host": host,
                "tab_id": tab_id,
                "container_id": container,
                "action": action,
                "ok": true,
            }))
        }
    }
}

/// 镜像短 ID → 引用它的**运行中**容器数；任一步失败返回 `None`（未知）。
async fn image_usage_map(
    state: &SharedState,
    tab_id: &str,
    elev: &command::Elevation,
) -> Option<std::collections::HashMap<String, u32>> {
    let ps = exec(state, tab_id, command::ps(false, elev), READ_TIMEOUT, 512 * 1024)
        .await
        .ok()?;
    let ids: Vec<String> = parse::parse_ps(&ps.stdout)
        .rows
        .iter()
        .map(|container| container.id.clone())
        .collect();
    if ids.is_empty() {
        return Some(std::collections::HashMap::new());
    }
    let cmd = command::image_usage(&ids, elev)?;
    let res = exec(state, tab_id, cmd, READ_TIMEOUT, 512 * 1024).await.ok()?;
    let mut usage: std::collections::HashMap<String, u32> = std::collections::HashMap::new();
    for line in res.stdout.lines() {
        let id = parse::normalize_image_id(line.trim());
        if !id.is_empty() {
            *usage.entry(id).or_insert(0) += 1;
        }
    }
    Some(usage)
}

fn resolve_session(state: &SharedState, args: &Value) -> Result<(String, String), McpError> {    let statuses = state
        .app
        .tab_statuses
        .lock()
        .map_err(|_| McpError::UiUnavailable)?;

    if let Some(tab_id) = opt_str_arg(args, "tab_id") {
        let st = statuses
            .get(&tab_id)
            .ok_or_else(|| McpError::Invalid(format!("unknown tab_id: {tab_id}")))?;
        if st.kind != SessionKind::Ssh || st.is_local {
            return Err(McpError::NotSupported("Docker requires an SSH session"));
        }
        if st.state != 1 {
            return Err(McpError::NotConnected("the SSH session is not connected"));
        }
        let host = DockerHostKey::parse(&st.host, &st.user)
            .ok_or_else(|| McpError::Invalid("session has no SSH host".into()))?;
        return Ok((tab_id, host.as_str().to_string()));
    }

    let host = str_arg(args, "host")?;
    let key = DockerHostKey::parse(&host, "")
        .ok_or_else(|| McpError::Invalid(format!("invalid host: {host}")))?;
    let mut available = Vec::new();
    let mut candidate = None;
    for (tab_id, st) in statuses.iter() {
        if st.kind != SessionKind::Ssh || st.is_local {
            continue;
        }
        let Some(k) = DockerHostKey::parse(&st.host, &st.user) else {
            continue;
        };
        if k.as_str() == key.as_str() {
            if st.state == 1 {
                candidate = Some(tab_id.clone());
                break;
            }
        } else if st.state == 1 {
            available.push(k.as_str().to_string());
        }
    }
    let tab_id = candidate.ok_or_else(|| {
        if available.is_empty() {
            McpError::NotConnected("no live SSH host matches `host`")
        } else {
            McpError::Invalid(format!(
                "no live SSH host matches `{host}`; available: {}",
                available.join(", ")
            ))
        }
    })?;
    Ok((tab_id, key.as_str().to_string()))
}

async fn exec(
    _state: &SharedState,
    tab_id: &str,
    command: String,
    timeout: Duration,
    max_output: usize,
) -> Result<crate::ssh::ExecResult, McpError> {
    let rx = crate::app::mcp_ui::ssh_exec(tab_id.to_string(), command, timeout, max_output).await?;
    let res = tokio::time::timeout(timeout + Duration::from_secs(2), rx)
        .await
        .map_err(|_| McpError::TimedOut)?
        .map_err(|_| McpError::NotConnected("the SSH session closed"))?;
    if res.timed_out {
        return Err(McpError::TimedOut);
    }
    if res.error.is_some() {
        return Err(McpError::NotSupported("docker exec failed"));
    }
    if res.exit_code.unwrap_or(1) != 0 {
        let failure = classify_docker(&res.stderr, res.exit_code, false);
        return Err(match failure {
            crate::docker::DockerFailure::NoPermission => {
                McpError::Invalid("no Docker permission on the remote host".into())
            }
            crate::docker::DockerFailure::NoCli => {
                McpError::Invalid("docker CLI is not installed on the remote host".into())
            }
            crate::docker::DockerFailure::DaemonDown => {
                McpError::NotConnected("remote Docker daemon is not reachable")
            }
            _ => McpError::TransferFailed(truncate_chars(res.stderr.trim().to_string(), 400).0),
        });
    }
    Ok(res)
}
