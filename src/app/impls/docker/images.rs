//! 本地镜像页的写操作：拉取 / 导入 / 导出 / 删除 / 清理。
//!
//! 全部走「命令层 `crate::docker::command` + 现有 SSH exec」，二进制传输走 SFTP
//! 的精确路径通道（`sftp::launcher::transfer_exact`）。本文件只做：
//! 参数校验、进程编排、把状态写回 Slint 属性。
//!
//! 进度：传输用全局 `SftpTransfer` 事件（id 前缀 `docker-image-`），由
//! [`on_transfer`] 折算成导入弹窗的百分比；拉取这类纯文本输出走「构建」输出窗。

use std::cell::{Cell, RefCell};
use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use slint::ComponentHandle;
use tokio::runtime::Runtime;

use crate::docker::{command, DockerFailure};
use crate::i18n::t;
use crate::sftp::SftpHandles;
use crate::ssh::SessionHandle;
use crate::ui::AppWindow;

use super::super::sub_windows;
use super::{
    classify_docker, compose_host_label, elevation_and_password, error_brief, error_text,
    flush_output_text, log_text_cell, refresh_section_now, set_pending, show_action, Pending, HUB,
};

/// 拉取可能很慢（大层 + 慢镜像源），给足 15 分钟。
const PULL_TIMEOUT: Duration = Duration::from_secs(900);
/// save / load 要读写整份镜像，同样放宽。
const TAR_TIMEOUT: Duration = Duration::from_secs(900);
const LOGIN_TIMEOUT: Duration = Duration::from_secs(60);
const OP_MAX_OUTPUT: usize = 256 * 1024;
/// 导入文件上限：`docker save` 产物可以很大，但要有兜底避免误选超大文件。
pub(crate) const IMAGE_FILE_MAX: u64 = 8 * 1024 * 1024 * 1024;

const TRANSFER_PREFIX: &str = "docker-image-";

thread_local! {
    /// 传输 id 序号：前缀固定，镜像弹窗据此从全局传输里认出自己的那条。
    static TRANSFER_SEQ: Cell<u64> = const { Cell::new(0) };
}

fn next_transfer_id() -> String {
    TRANSFER_SEQ.with(|seq| {
        let next = seq.get() + 1;
        seq.set(next);
        format!("{TRANSFER_PREFIX}{next}")
    })
}

fn remote_temp() -> String {
    let ts = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    format!("/tmp/rudder-image-{ts}.tar")
}

fn host_tab_id(key: &str) -> Option<String> {
    HUB.with(|hub| hub.borrow().hosts.get(key).map(|rt| rt.tab_id.clone()))
}

fn clone_handle(
    handles: &RefCell<std::collections::HashMap<String, SessionHandle>>,
    tab_id: &str,
) -> Option<SessionHandle> {
    handles.borrow().get(tab_id).map(|handle| SessionHandle {
        commands: handle.commands.clone(),
    })
}

/// 镜像尺寸字符串 → 字节数（`docker images` 的 `142MB` / `1.2GB`）。
fn size_bytes(text: &str) -> u64 {
    let text = text.trim();
    let split = text
        .find(|c: char| !c.is_ascii_digit() && c != '.')
        .unwrap_or(text.len());
    let (number, unit) = text.split_at(split);
    let Ok(value) = number.parse::<f64>() else {
        return 0;
    };
    let factor = match unit.trim().to_ascii_uppercase().as_str() {
        "B" | "" => 1.0,
        "KB" | "K" => 1024.0,
        "MB" | "M" => 1024.0 * 1024.0,
        "GB" | "G" => 1024.0 * 1024.0 * 1024.0,
        "TB" | "T" => 1024.0 * 1024.0 * 1024.0 * 1024.0,
        _ => 1.0,
    };
    (value * factor) as u64
}

fn human_size(bytes: u64) -> String {
    const UNITS: [&str; 4] = ["B", "KB", "MB", "GB"];
    let mut value = bytes as f64;
    let mut index = 0;
    while value >= 1024.0 && index < UNITS.len() - 1 {
        value /= 1024.0;
        index += 1;
    }
    if index == 0 {
        format!("{bytes} B")
    } else {
        format!("{value:.1} {}", UNITS[index])
    }
}

// ---------------------------------------------------------------------------
// 从 URL 添加（pull，可带私有仓库凭据）
// ---------------------------------------------------------------------------

pub(crate) fn open_url_dialog(window: &AppWindow) {
    if window.get_docker_image_url_busy() {
        return;
    }
    window.set_docker_image_url_error("".into());
    window.set_docker_image_url_progress("".into());
    window.set_docker_image_url_open(true);
}

pub(crate) fn dismiss_url_dialog(window: &AppWindow) {
    if window.get_docker_image_url_busy() {
        return;
    }
    window.set_docker_image_url_open(false);
    window.set_docker_image_url_error("".into());
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn pull(
    window: &AppWindow,
    runtime: &Arc<Runtime>,
    handles: &std::rc::Rc<RefCell<std::collections::HashMap<String, SessionHandle>>>,
    key: &str,
    input: &str,
    user: &str,
    password: &str,
    keep_login: bool,
) {
    if window.get_docker_image_url_busy() {
        return;
    }
    let fail = |message: &str| window.set_docker_image_url_error(message.into());
    let Some((reference, registry)) = command::normalize_image_ref(input) else {
        fail(t(
            "请填写镜像名（如 nginx、redis:7）或 Docker Hub 页面地址",
            "Enter an image name (e.g. nginx, redis:7) or a Docker Hub page URL",
        ));
        return;
    };
    let user = user.trim();
    let password = password.trim();
    if user.is_empty() != password.is_empty() {
        fail(t(
            "用户名和密码需要同时填写",
            "Fill in both the user name and the password",
        ));
        return;
    }
    let (elev, sudo_password) = elevation_and_password(window, key);
    // 登录数据走 exec 的 stdin；提权口令也走 stdin，两者不能同时占用。
    if !user.is_empty() && elev.mode.uses_password() {
        fail(t(
            "该主机需要 sudo 密码，暂不支持在界面里登录私有仓库",
            "This host needs a sudo password — private registry login is not supported here",
        ));
        return;
    }
    let Some(tab_id) = host_tab_id(key) else {
        fail(t(
            "当前主机没有可用的 SSH 会话",
            "No live SSH session for this host",
        ));
        return;
    };
    let Some(handle) = clone_handle(handles, &tab_id) else {
        fail(t(
            "会话已关闭，操作未下发",
            "The session closed; the action was not sent",
        ));
        return;
    };
    let Ok(pull_cmd) = command::image_pull(&reference, &elev) else {
        fail(t("镜像名不合法", "Invalid image name"));
        return;
    };

    window.set_docker_image_url_error("".into());
    window.set_docker_image_url_busy(true);
    window.set_docker_image_url_progress(
        if user.is_empty() {
            t("正在拉取…", "Pulling…")
        } else {
            t("正在登录并拉取…", "Logging in and pulling…")
        }
        .into(),
    );

    // 输出窗立刻打开，并先把「要执行的命令」写进去：镜像源卡住时 docker pull 可能
    // 长时间一个字都不吐，窗口若只有「加载中」，看起来就跟卡死一样。
    let title = format!("{} - {}", t("拉取镜像", "Pull image"), reference);
    let mut echo = String::new();
    if !user.is_empty() {
        echo.push_str(&format!(
            "$ docker login {} -u {}\n",
            if registry.is_empty() {
                "docker.io"
            } else {
                registry.as_str()
            },
            user
        ));
    }
    echo.push_str(&format!("$ docker pull {reference}\n"));
    let text_cell = log_text_cell();
    *text_cell.borrow_mut() = echo.clone();
    let host_label = compose_host_label(key);
    sub_windows::show_output_window(window, &text_cell, &host_label, &title, false);

    let login_cmd = if user.is_empty() {
        None
    } else {
        command::image_login(&registry, user, &elev).ok()
    };
    let logout_cmd = if keep_login || user.is_empty() {
        None
    } else {
        command::image_logout(&registry, &elev).ok()
    };
    let stdin = if user.is_empty() {
        None
    } else {
        let mut data = password.as_bytes().to_vec();
        data.push(b'\n');
        Some(data)
    };

    let weak = window.as_weak();
    let reference_out = reference.clone();
    runtime.spawn(async move {
        // 1) 登录：口令只经 stdin，失败就没必要再 pull。
        if let Some(cmd) = login_cmd {
            let Some(input) = stdin else {
                let weak = weak.clone();
                let echo = echo.clone();
                let _ = slint::invoke_from_event_loop(move || {
                    if let Some(window) = weak.upgrade() {
                        window.set_docker_image_url_busy(false);
                        window.set_docker_image_url_progress("".into());
                        let message =
                            t("登录数据丢失，请重试", "The login data was lost; please retry");
                        window.set_docker_image_url_error(message.into());
                        write_output_text(&format!("{echo}{message}\n"));
                    }
                });
                return;
            };
            let login = handle
                .exec_with_stdin(cmd, input, LOGIN_TIMEOUT, OP_MAX_OUTPUT)
                .await;
            let ok = login.as_ref().is_ok_and(|res| {
                !res.timed_out && res.error.is_none() && res.exit_code.unwrap_or(1) == 0
            });
            if !ok {
                let detail = login
                    .map(|res| error_brief(&res.stderr))
                    .unwrap_or_default();
                let message = if detail.is_empty() {
                    t("登录镜像仓库失败", "Registry login failed").to_string()
                } else {
                    format!("{}: {detail}", t("登录镜像仓库失败", "Registry login failed"))
                };
                let weak = weak.clone();
                let echo = echo.clone();
                let _ = slint::invoke_from_event_loop(move || {
                    if let Some(window) = weak.upgrade() {
                        window.set_docker_image_url_busy(false);
                        window.set_docker_image_url_progress("".into());
                        window.set_docker_image_url_error(message.clone().into());
                        write_output_text(&format!("{echo}{message}\n"));
                    }
                });
                return;
            }
        }

        // 2) pull：增量输出边读边刷到输出窗。
        let (tx, mut chunk_rx) = tokio::sync::mpsc::unbounded_channel::<Vec<u8>>();
        let mut result_rx =
            handle.exec_streaming(pull_cmd, sudo_password.clone(), PULL_TIMEOUT, OP_MAX_OUTPUT, tx);
        // 累积内容从「命令回显」开始：第一块输出到达时整段替换，回显不会丢。
        let mut streamed = echo.clone();
        let mut last_flush = std::time::Instant::now();
        // 兜底：镜像源迟迟不吐字节时补一行说明，窗口不会只剩一条命令像卡死。
        let notice = tokio::time::sleep(Duration::from_secs(3));
        tokio::pin!(notice);
        let mut noticed = false;
        // 是否真的收到过增量字节（判断最终结果要不要补内容）。
        let mut received = false;
        let result = loop {
            tokio::select! {
                _ = &mut notice, if !noticed => {
                    noticed = true;
                    streamed.push_str(&format!(
                        "{}…\n",
                        t(
                            "（等待镜像源响应，输出会实时追加）",
                            "(waiting for the registry; output streams in as it arrives)"
                        )
                    ));
                    flush_output_text(&weak, &streamed);
                }
                chunk = chunk_rx.recv() => match chunk {
                    Some(bytes) => {
                        received = true;
                        streamed.push_str(&String::from_utf8_lossy(&bytes));
                        if last_flush.elapsed() >= Duration::from_millis(120) {
                            last_flush = std::time::Instant::now();
                            flush_output_text(&weak, &streamed);
                        }
                    }
                    None => break (&mut result_rx).await,
                },
                res = &mut result_rx => break res,
            }
        };

        // 3) 尽力登出：不勾「保持登录」就不在远端留凭据。失败静默。
        if let Some(cmd) = logout_cmd {
            let rx = match sudo_password.clone() {
                Some(password) => handle.exec_privileged(cmd, password, LOGIN_TIMEOUT, OP_MAX_OUTPUT),
                None => handle.exec(cmd, LOGIN_TIMEOUT, OP_MAX_OUTPUT),
            };
            let _ = rx.await;
        }

        let _ = slint::invoke_from_event_loop(move || {
            let Some(window) = weak.upgrade() else { return };
            window.set_docker_image_url_busy(false);
            window.set_docker_image_url_progress("".into());
            let (ok, message, why, body) = match result {
                Err(_) => (
                    false,
                    t(
                        "会话已关闭，拉取结果未知",
                        "The session closed before the pull finished",
                    )
                    .to_string(),
                    t("会话已关闭", "session closed").to_string(),
                    streamed,
                ),
                Ok(res) => {
                    let ok = !res.timed_out
                        && res.error.is_none()
                        && res.exit_code.unwrap_or(1) == 0;
                    // 增量一块都没收到（例如秒失败）时，用最终结果补齐内容。
                    let mut body = streamed;
                    if !received {
                        body.push_str(&res.stdout);
                        body.push_str(&res.stderr);
                    }
                    if !ok {
                        body.push_str(&format!(
                            "\nExited:{}",
                            if res.timed_out {
                                "timeout".to_string()
                            } else {
                                res.exit_code.unwrap_or(-1).to_string()
                            }
                        ));
                    }
                    let detail = error_brief(if res.stderr.trim().is_empty() {
                        &res.stdout
                    } else {
                        &res.stderr
                    });
                    let message = if ok {
                        "".to_string()
                    } else if detail.is_empty() {
                        t("拉取镜像失败", "Pull failed").to_string()
                    } else {
                        format!("{}: {detail}", t("拉取镜像失败", "Pull failed"))
                    };
                    (ok, message, detail, body)
                }
            };
            write_output_text(&body);
            if ok {
                window.set_docker_image_url_open(false);
                show_action(
                    &window,
                    format!("{} {}", t("镜像已拉取", "Image pulled"), reference_out),
                    false,
                );
                refresh_section_now(&window, "images");
            } else {
                show_action(&window, message.clone(), true);
                if why.is_empty() {
                    window.set_docker_image_url_error(message.into());
                } else {
                    window.set_docker_image_url_error(
                        t(
                            "拉取失败，详见输出窗口",
                            "Pull failed — see the output window",
                        )
                        .into(),
                    );
                }
            }
        });
    });
}

// ---------------------------------------------------------------------------
// 导入（本机文件 → SFTP 上传 → docker load）
// ---------------------------------------------------------------------------

pub(crate) fn open_import_dialog(window: &AppWindow) {
    if window.get_docker_image_import_busy() {
        return;
    }
    window.set_docker_image_import_file("".into());
    window.set_docker_image_import_error("".into());
    window.set_docker_image_import_status("".into());
    window.set_docker_image_import_percent(-1.0);
    window.set_docker_image_import_open(true);
}

pub(crate) fn dismiss_import_dialog(window: &AppWindow) {
    if window.get_docker_image_import_busy() {
        return;
    }
    window.set_docker_image_import_open(false);
    window.set_docker_image_import_error("".into());
}

pub(crate) fn import(
    window: &AppWindow,
    runtime: &Arc<Runtime>,
    handles: &std::rc::Rc<RefCell<std::collections::HashMap<String, SessionHandle>>>,
    sftp_handles: &SftpHandles,
    key: &str,
    path: &str,
) {
    if window.get_docker_image_import_busy() {
        return;
    }
    let fail = |message: &str| window.set_docker_image_import_error(message.into());
    let path = path.trim();
    if path.is_empty() {
        fail(t("请选择镜像归档文件", "Choose an image archive first"));
        return;
    }
    let local = PathBuf::from(path);
    let lower = path.to_ascii_lowercase();
    if !(lower.ends_with(".tar")
        || lower.ends_with(".tar.gz")
        || lower.ends_with(".tgz")
        || lower.ends_with(".tar.zst"))
    {
        fail(t(
            "只支持 .tar / .tar.gz / .tgz / .tar.zst",
            "Only .tar / .tar.gz / .tgz / .tar.zst are supported",
        ));
        return;
    }
    let size = match std::fs::metadata(&local) {
        Ok(meta) if meta.is_file() => meta.len(),
        _ => {
            fail(t("无法读取所选文件", "The selected file cannot be read"));
            return;
        }
    };
    if size > IMAGE_FILE_MAX {
        fail(t(
            "文件超过 8GB，请改用 docker load 手动导入",
            "The file is larger than 8GB — use docker load manually",
        ));
        return;
    }
    let (elev, password) = elevation_and_password(window, key);
    let Some(tab_id) = host_tab_id(key) else {
        fail(t(
            "当前主机没有可用的 SSH 会话",
            "No live SSH session for this host",
        ));
        return;
    };
    let Some(handle) = clone_handle(handles, &tab_id) else {
        fail(t(
            "会话已关闭，操作未下发",
            "The session closed; the action was not sent",
        ));
        return;
    };
    let remote = remote_temp();
    let Ok(load_cmd) = command::image_load(&remote, &elev) else {
        fail(t("临时路径不合法", "Invalid temporary path"));
        return;
    };
    let cleanup_cmd = command::remove_remote_file(&remote, &elev).ok();

    window.set_docker_image_import_error("".into());
    window.set_docker_image_import_busy(true);
    window.set_docker_image_import_status(
        format!("{} ({})", t("正在上传镜像文件…", "Uploading…"), human_size(size)).into(),
    );
    window.set_docker_image_import_percent(0.0);

    let sftp = sftp_handles.clone();
    let transfer_id = next_transfer_id();
    let weak = window.as_weak();
    // `local` 会被上传动作吃掉，补名时还要用它去找同目录的 `.meta.json`。
    let local_for_tag = local.clone();
    let file_name = local
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_default();
    let mode = elev.mode;
    let tag_elev = elev.clone();
    // 异步任务里还要按 key 查现有镜像名，这里取一份所有权。
    let key_owned = key.to_string();
    runtime.spawn(async move {
        let upload = crate::sftp::transfer_exact(
            &sftp,
            &tab_id,
            local,
            remote.clone(),
            true,
            transfer_id,
        )
        .await;
        if let Err(err) = upload {
            // 半截的远端临时文件不能留。
            if let Some(cmd) = cleanup_cmd.clone() {
                let rx = match password.clone() {
                    Some(password) => {
                        handle.exec_privileged(cmd, password, LOGIN_TIMEOUT, OP_MAX_OUTPUT)
                    }
                    None => handle.exec(cmd, LOGIN_TIMEOUT, OP_MAX_OUTPUT),
                };
                let _ = rx.await;
            }
            let weak = weak.clone();
            let _ = slint::invoke_from_event_loop(move || {
                if let Some(window) = weak.upgrade() {
                    window.set_docker_image_import_busy(false);
                    window.set_docker_image_import_status("".into());
                    window.set_docker_image_import_error(
                        format!("{}: {err}", t("上传镜像文件失败", "Uploading the archive failed"))
                            .into(),
                    );
                }
            });
            return;
        }

        let weak1 = weak.clone();
        let _ = slint::invoke_from_event_loop(move || {
            if let Some(window) = weak1.upgrade() {
                window.set_docker_image_import_percent(1.0);
                window.set_docker_image_import_status(
                    t("正在导入镜像…", "Loading the image…").into(),
                );
            }
        });

        let rx = match password.clone() {
            Some(password) => handle.exec_privileged(load_cmd, password, TAR_TIMEOUT, OP_MAX_OUTPUT),
            None => handle.exec(load_cmd, TAR_TIMEOUT, OP_MAX_OUTPUT),
        };
        let result = rx.await;
        // 归档里没有 RepoTags（`docker save` 自未打标签的镜像产生）时，docker 只会
        // 载入一个 `<none>:<none>`。列表里显示 none 对用户毫无用处，按归档文件名补一个
        // `名字:latest`，撞名时自动加后缀（docker tag 撞名会挪走旧引用，不能硬覆盖）。
        let tagged_as = match result.as_ref() {
            Ok(res) if !res.timed_out && res.error.is_none() && res.exit_code.unwrap_or(1) == 0 => {
                tag_untagged_import(
                    &handle,
                    &password,
                    &tag_elev,
                    &key_owned,
                    &local_for_tag,
                    &res.stdout,
                )
                .await
            }
            _ => None,
        };
        if let Some(cmd) = cleanup_cmd {
            let rx = match password {
                Some(password) => handle.exec_privileged(cmd, password, LOGIN_TIMEOUT, OP_MAX_OUTPUT),
                None => handle.exec(cmd, LOGIN_TIMEOUT, OP_MAX_OUTPUT),
            };
            let _ = rx.await;
        }

        let _ = slint::invoke_from_event_loop(move || {
            let Some(window) = weak.upgrade() else { return };
            window.set_docker_image_import_busy(false);
            let (ok, message) = match result {
                Err(_) => (
                    false,
                    t(
                        "会话已关闭，导入结果未知",
                        "The session closed before the import finished",
                    )
                    .to_string(),
                ),
                Ok(res) => {
                    let ok = !res.timed_out
                        && res.error.is_none()
                        && res.exit_code.unwrap_or(1) == 0;
                    if ok {
                        (true, String::new())
                    } else {
                        let detail = error_brief(&res.stderr);
                        (
                            false,
                            if detail.is_empty() {
                                error_text(
                                    Some(classify_docker(&res.stderr, res.exit_code, res.timed_out)),
                                    mode,
                                )
                                .to_string()
                            } else {
                                format!("{}: {detail}", t("导入镜像失败", "Import failed"))
                            },
                        )
                    }
                }
            };
            if ok {
                window.set_docker_image_import_open(false);
                window.set_docker_image_import_status("".into());
                window.set_docker_image_import_error("".into());
                let text = match tagged_as {
                    Some(tag) => format!(
                        "{} {} → {tag}",
                        t("镜像已导入", "Image imported"),
                        file_name
                    ),
                    None => format!("{} {}", t("镜像已导入", "Image imported"), file_name),
                };
                show_action(&window, text, false);
                refresh_section_now(&window, "images");
            } else {
                window.set_docker_image_import_status("".into());
                window.set_docker_image_import_error(message.into());
            }
        });
    });
}

/// 归档未携带标签时给载入的镜像补一个名字。
///
/// 名字来源优先级：同目录 `<归档>.meta.json` 的 tags（Rudder 自己导出的归档都有）
/// → 归档文件名。返回实际用的名字；无需补标签或全部失败时返回 `None`。
async fn tag_untagged_import(
    handle: &SessionHandle,
    password: &Option<crate::config::Secret>,
    elev: &command::Elevation,
    key: &str,
    local: &std::path::Path,
    stdout: &str,
) -> Option<String> {
    let file_name = local
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_default();
    // 归档本身带标签（`Loaded image: repo:tag`）时不动它 —— 里面的 `<none>` 只是中间层。
    if stdout
        .lines()
        .any(|line| line.trim_start().starts_with("Loaded image:"))
    {
        return None;
    }
    let ids: Vec<&str> = stdout
        .lines()
        .filter_map(|line| line.trim().strip_prefix("Loaded image ID:"))
        .map(str::trim)
        .filter(|id| !id.is_empty())
        .collect();
    // 优先用导出时留下的元数据（`<归档>.meta.json` 的 tags），其次按文件名推。
    let preferred = sidecar_tag(local);
    let stem = sanitize_repo_stem(&file_name);
    let mut applied: Option<String> = None;
    for (index, id) in ids.iter().enumerate() {
        let base = match (index, preferred.as_deref(), stem.as_deref()) {
            (0, Some(name), _) => name.to_string(),
            (0, None, Some(stem)) => format!("{stem}:latest"),
            (n, None, Some(stem)) => format!("{stem}-{n}:latest"),
            // 既没有元数据、文件名也推不出可用仓库名：只能保持无名（短 ID 可辨识）。
            _ => continue,
        };
        let name = free_tag(key, &base);
        let Ok(cmd) = command::image_tag(id, &name, elev) else {
            continue;
        };
        let rx = match password.clone() {
            Some(password) => handle.exec_privileged(
                cmd,
                password,
                LOGIN_TIMEOUT,
                OP_MAX_OUTPUT,
            ),
            None => handle.exec(cmd, LOGIN_TIMEOUT, OP_MAX_OUTPUT),
        };
        if let Ok(res) = rx.await
            && !res.timed_out
            && res.error.is_none()
            && res.exit_code.unwrap_or(1) == 0
        {
            applied.get_or_insert(name);
        }
    }
    applied
}

/// 归档文件名 → 可用的仓库名片段（小写、只留 `[a-z0-9._-]`）。
fn sanitize_repo_stem(file_name: &str) -> Option<String> {
    let lower = file_name.to_ascii_lowercase();
    let stem = [".tar.gz", ".tar.zst", ".tgz", ".tar"]
        .iter()
        .find_map(|suffix| lower.strip_suffix(suffix))
        .unwrap_or(&lower);
    let sanitized: String = stem
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-') {
                c
            } else {
                '-'
            }
        })
        .collect();
    let trimmed = sanitized.trim_matches(|c: char| !c.is_ascii_alphanumeric());
    (!trimmed.is_empty()).then(|| trimmed.to_string())
}

/// 与现有镜像不冲突的名字：占用时依次退让 `-imported`、`-imported-2`…
///
/// `docker tag` 撞名会把旧引用挪到新镜像上，所以必须先避让。
fn free_tag(key: &str, base: &str) -> String {
    let existing: Vec<String> = HUB.with(|hub| {
        hub.borrow()
            .hosts
            .get(key)
            .map(|rt| rt.images.iter().map(|i| i.display_name.clone()).collect())
            .unwrap_or_default()
    });
    if !existing.contains(&base.to_string()) {
        return base.to_string();
    }
    let (repo, tag) = base.rsplit_once(':').unwrap_or((base, "latest"));
    for n in 1..=20 {
        let candidate = if n == 1 {
            format!("{repo}-imported:{tag}")
        } else {
            format!("{repo}-imported-{n}:{tag}")
        };
        if !existing.contains(&candidate) {
            return candidate;
        }
    }
    base.to_string()
}

/// 读导出时写的 `<归档>.meta.json`，取第一个可用标签。
#[derive(serde::Deserialize)]
struct ImageMetaFile {
    #[serde(default)]
    tags: Vec<String>,
}

fn sidecar_tag(path: &std::path::Path) -> Option<String> {
    let meta_path = format!("{}.meta.json", path.display());
    let text = std::fs::read_to_string(meta_path).ok()?;
    let meta: ImageMetaFile = serde_json::from_str(&text).ok()?;
    meta.tags
        .into_iter()
        .find(|tag| command::checked_image_ref(tag).is_ok())
}

// ---------------------------------------------------------------------------
// 导出（docker save → SFTP 下载到本机）
// ---------------------------------------------------------------------------

/// 导出时的建议文件名：`repo-tag.tar`，dangling 镜像退回短 id。
pub(crate) fn export_suggest_name(key: &str, id: &str) -> String {
    let found = HUB.with(|hub| {
        hub.borrow().hosts.get(key).and_then(|rt| {
            rt.images
                .iter()
                .find(|image| image.id == id)
                .map(|image| (image.repository.clone(), image.tag.clone(), image.id.clone()))
        })
    });
    let Some((repository, tag, image_id)) = found else {
        return "image.tar".to_string();
    };
    if repository.is_empty() || repository == "<none>" {
        return format!("{}.tar", image_id.replace(':', "_"));
    }
    let repo = repository.replace('/', "-");
    if tag.is_empty() || tag == "<none>" {
        format!("{repo}.tar")
    } else {
        format!("{repo}-{tag}.tar")
    }
}

/// 该镜像在本地缓存里的**所有** `repo:tag`（同一 ID 常挂多个名字）。
///
/// 按 ID 保存出来的归档不含 RepoTags，再 `docker load` 回来就是 `<none>:<none>`；
/// 导出必须按引用走，并且把同一 ID 的所有名字都带上，换台机器也不丢标签。
fn image_tags(key: &str, id: &str) -> Vec<String> {
    HUB.with(|hub| {
        hub.borrow()
            .hosts
            .get(key)
            .map(|rt| {
                rt.images
                    .iter()
                    .filter(|image| image.id == id && !image.dangling)
                    .map(|image| image.display_name.clone())
                    .collect()
            })
            .unwrap_or_default()
    })
}

/// 缓存里的 (大小, 创建时间)，写进导出元数据。
fn image_facts(key: &str, id: &str) -> (String, String) {
    HUB.with(|hub| {
        hub.borrow()
            .hosts
            .get(key)
            .and_then(|rt| rt.images.iter().find(|image| image.id == id))
            .map(|image| (image.size.clone(), image.created.clone()))
            .unwrap_or_default()
    })
}

pub(crate) fn export_to(
    window: &AppWindow,
    runtime: &Arc<Runtime>,
    handles: &std::rc::Rc<RefCell<std::collections::HashMap<String, SessionHandle>>>,
    sftp_handles: &SftpHandles,
    key: &str,
    id: &str,
    local_path: &str,
) {
    let fail = |message: &str| show_action(window, message, true);
    let id = id.trim();
    if id.is_empty() {
        fail(t("镜像 ID 非法", "Invalid image id"));
        return;
    }
    if window.get_docker_image_pending().as_str() == id {
        return;
    }
    let local = PathBuf::from(local_path.trim());
    if local.as_os_str().is_empty() {
        return;
    }
    let (elev, password) = elevation_and_password(window, key);
    let remote = remote_temp();
    // 导出按「所有标签」走：归档里 RepoTags 齐全，导入端才能还原名字。
    let tags = image_tags(key, id);
    let target = tags
        .first()
        .cloned()
        .unwrap_or_else(|| id.to_string());
    let refs: Vec<String> = if tags.is_empty() {
        vec![id.to_string()]
    } else {
        tags.clone()
    };
    let Ok(save_cmd) = command::image_save_many(&refs, &remote, &elev) else {
        fail(t("镜像 ID 非法", "Invalid image id"));
        return;
    };
    // 详情单独取一次，随归档落一份 meta（导入时用它兜底还原名字）。
    // 「设置 → Docker → 导出镜像时同时保存元数据」关掉时完全不碰这条路径。
    let export_meta = window.get_docker_export_meta();
    let inspect_cmd = if export_meta {
        command::image_inspect(&target, &elev).ok()
    } else {
        None
    };
    let (size, created) = image_facts(key, id);
    let mut meta = serde_json::json!({
        "name": target,
        "tags": tags,
        "id": id,
        "size": size,
        "created": created,
        "host": compose_host_label(key),
        "exported_at": SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0),
    });
    let cleanup_cmd = command::remove_remote_file(&remote, &elev).ok();
    let Some(tab_id) = host_tab_id(key) else {
        fail(t("当前主机没有可用的 SSH 会话", "No live SSH session for this host"));
        return;
    };
    let Some(handle) = clone_handle(handles, &tab_id) else {
        fail(t("会话已关闭，操作未下发", "The session closed; the action was not sent"));
        return;
    };

    set_pending(window, Pending::Image, id);
    show_action(window, t("正在导出镜像…", "Exporting the image…"), false);

    let sftp = sftp_handles.clone();
    let transfer_id = next_transfer_id();
    let weak = window.as_weak();
    // 提示里用 `repo:tag` 而不是短 ID；无标签镜像才退回 ID。
    let label = target.clone();
    let meta_path = format!("{}.meta.json", local.display());
    runtime.spawn(async move {
        let mut result: Result<(), String> = Ok(());
        // 0) 详情：失败不影响导出，只是 meta 里少一块。
        if let Some(cmd) = inspect_cmd {
            let rx = match password.clone() {
                Some(password) => {
                    handle.exec_privileged(cmd, password, LOGIN_TIMEOUT, 1024 * 1024)
                }
                None => handle.exec(cmd, LOGIN_TIMEOUT, 1024 * 1024),
            };
            if let Ok(res) = rx.await
                && let Ok(value) = serde_json::from_str::<serde_json::Value>(res.stdout.trim())
            {
                meta["inspect"] = value;
            }
        }
        // 1) save 到远端临时文件。
        let rx = match password.clone() {
            Some(password) => handle.exec_privileged(save_cmd, password, TAR_TIMEOUT, OP_MAX_OUTPUT),
            None => handle.exec(save_cmd, TAR_TIMEOUT, OP_MAX_OUTPUT),
        };
        match rx.await {
            Err(_) => {
                result = Err(t("会话已关闭，导出结果未知", "The session closed during the export")
                    .to_string())
            }
            Ok(res) if res.timed_out || res.error.is_some() || res.exit_code.unwrap_or(1) != 0 => {
                let detail = error_brief(&res.stderr);
                result = Err(if detail.is_empty() {
                    t("保存镜像归档失败", "Saving the image archive failed").to_string()
                } else {
                    format!("{}: {detail}", t("保存镜像归档失败", "Saving the image archive failed"))
                });
            }
            Ok(_) => {
                // 2) 下载到用户选的位置（同名直接覆盖：用户刚刚在保存框里选过）。
                if let Err(err) = crate::sftp::transfer_exact(
                    &sftp,
                    &tab_id,
                    local.clone(),
                    remote.clone(),
                    false,
                    transfer_id,
                )
                .await
                {
                    result = Err(format!("{}: {err}", t("下载镜像归档失败", "Downloading failed")));
                } else if export_meta {
                    // 元数据与归档并排放：名字 / 标签 / ID / 详情，导入端优先用
                    // 它还原名字（归档本身丢了 RepoTags 时也能救回来）。
                    let text = serde_json::to_string_pretty(&meta).unwrap_or_default();
                    if let Err(err) = std::fs::write(&meta_path, text) {
                        tracing::debug!(target: "rudder::docker", "image meta write failed: {err}");
                    }
                }
            }
        }
        // 3) 清理远端临时文件。
        if let Some(cmd) = cleanup_cmd {
            let rx = match password {
                Some(password) => handle.exec_privileged(cmd, password, LOGIN_TIMEOUT, OP_MAX_OUTPUT),
                None => handle.exec(cmd, LOGIN_TIMEOUT, OP_MAX_OUTPUT),
            };
            let _ = rx.await;
        }
        let _ = slint::invoke_from_event_loop(move || {
            let Some(window) = weak.upgrade() else { return };
            set_pending(&window, Pending::Image, "");
            match result {
                Ok(()) => show_action(
                    &window,
                    if export_meta {
                        format!(
                            "{} {} ({})",
                            t("镜像已导出", "Image exported"),
                            label,
                            t("含元数据", "with metadata")
                        )
                    } else {
                        format!("{} {}", t("镜像已导出", "Image exported"), label)
                    },
                    false,
                ),
                Err(message) => show_action(&window, message, true),
            }
        });
    });
}

// ---------------------------------------------------------------------------
// 删除 / 清理
// ---------------------------------------------------------------------------

/// 打开「删除镜像」确认：把镜像名与「是否仍被容器使用」一起写进弹窗。
pub(crate) fn request_remove(window: &AppWindow, key: &str, id: &str) {
    let id = id.trim();
    if id.is_empty() {
        return;
    }
    let info = HUB.with(|hub| {
        hub.borrow().hosts.get(key).and_then(|rt| {
            let image = rt.images.iter().find(|image| image.id == id)?;
            let used = rt
                .image_usage
                .as_ref()
                .and_then(|map| {
                    map.get(&crate::docker::parse::normalize_image_id(&image.id))
                        .copied()
                })
                .unwrap_or(0);
            Some((image.display_name.clone(), used))
        })
    });
    let Some((name, used)) = info else {
        return;
    };
    let note = if used > 0 {
        format!(
            "{} {} {}",
            t("该镜像仍被", "This image is still used by"),
            used,
            t("个容器使用，将强制删除", "containers and will be force-removed")
        )
    } else {
        String::new()
    };
    window.set_docker_image_confirm_name(name.into());
    window.set_docker_image_confirm_note(note.into());
    window.set_docker_image_confirm_id(id.into());
    window.set_docker_image_confirm_open(true);
}

pub(crate) fn dismiss_confirm(window: &AppWindow) {
    window.set_docker_image_confirm_open(false);
    window.set_docker_image_confirm_id("".into());
}

pub(crate) fn confirm_remove(
    window: &AppWindow,
    runtime: &Arc<Runtime>,
    handles: &std::rc::Rc<RefCell<std::collections::HashMap<String, SessionHandle>>>,
    key: &str,
) {
    let id = window.get_docker_image_confirm_id().to_string();
    dismiss_confirm(window);
    let id = id.trim();
    if id.is_empty() || window.get_docker_image_pending().as_str() == id {
        return;
    }
    let (elev, password) = elevation_and_password(window, key);
    let force = HUB.with(|hub| {
        hub.borrow()
            .hosts
            .get(key)
            .and_then(|rt| {
                let image = rt.images.iter().find(|image| image.id == id)?;
                let used = rt
                    .image_usage
                    .as_ref()
                    .and_then(|map| {
                        map.get(&crate::docker::parse::normalize_image_id(&image.id))
                            .copied()
                    })
                    .unwrap_or(0);
                Some(used > 0)
            })
            .unwrap_or(false)
    });
    let Ok(cmd) = command::image_rm(id, force, &elev) else {
        show_action(window, t("镜像 ID 非法", "Invalid image id"), true);
        return;
    };
    let Some(tab_id) = host_tab_id(key) else {
        show_action(
            window,
            t("当前主机没有可用的 SSH 会话", "No live SSH session for this host"),
            true,
        );
        return;
    };
    let rx = {
        let hs = handles.borrow();
        hs.get(&tab_id).map(|handle| match password {
            Some(password) => handle.exec_privileged(cmd, password, LOGIN_TIMEOUT, OP_MAX_OUTPUT),
            None => handle.exec(cmd, LOGIN_TIMEOUT, OP_MAX_OUTPUT),
        })
    };
    let Some(rx) = rx else {
        show_action(
            window,
            t("会话已关闭，操作未下发", "The session closed; the action was not sent"),
            true,
        );
        return;
    };
    set_pending(window, Pending::Image, id);
    let weak = window.as_weak();
    let label = id.to_string();
    let mode = elev.mode;
    runtime.spawn(async move {
        let result = rx.await;
        let _ = slint::invoke_from_event_loop(move || {
            let Some(window) = weak.upgrade() else { return };
            set_pending(&window, Pending::Image, "");
            match result {
                Err(_) => show_action(
                    &window,
                    t("会话已关闭，操作结果未知", "The session closed before the action finished"),
                    true,
                ),
                Ok(res) => {
                    let ok = !res.timed_out && res.error.is_none() && res.exit_code.unwrap_or(1) == 0;
                    if ok {
                        show_action(
                            &window,
                            format!("{} {}", t("镜像已删除", "Image removed"), label),
                            false,
                        );
                    } else {
                        let failure = classify_docker(&res.stderr, res.exit_code, res.timed_out);
                        let why = if failure == DockerFailure::Conflict {
                            t(
                                "镜像仍被容器使用，请先删除相关容器",
                                "The image is still used by a container — remove it first",
                            )
                            .to_string()
                        } else {
                            error_text(Some(failure), mode).to_string()
                        };
                        show_action(
                            &window,
                            format!("{}: {}", t("操作失败", "Action failed"), why),
                            true,
                        );
                    }
                }
            }
            refresh_section_now(&window, "images");
        });
    });
}

/// 打开「删除未使用的镜像」确认：算清可清理的数量、总大小，并列出具体镜像。
///
/// 列表是必要的：用户点「删除」前得先看到**到底要删哪些**；被容器占用的镜像
/// 会自动跳过，所以清单为空时按钮必须置灰并给出原因，而不是静默点不动。
pub(crate) fn open_prune(window: &AppWindow, key: &str) {
    let (items, bytes, known) = HUB.with(|hub| {
        let hub = hub.borrow();
        let Some(rt) = hub.hosts.get(key) else {
            return (Vec::new(), 0u64, false);
        };
        let Some(usage) = rt.image_usage.as_ref() else {
            return (Vec::new(), 0u64, false);
        };
        let mut items: Vec<String> = Vec::new();
        let mut bytes = 0u64;
        for image in &rt.images {
            let used = usage
                .get(&crate::docker::parse::normalize_image_id(&image.id))
                .copied()
                .unwrap_or(0);
            if used > 0 {
                continue;
            }
            bytes += size_bytes(&image.size);
            let label = if image.dangling {
                crate::docker::parse::normalize_image_id(&image.id)
            } else {
                image.display_name.clone()
            };
            items.push(format!("{label} · {}", image.size));
        }
        items.sort();
        (items, bytes, true)
    });
    let count = items.len();
    let note = if !known {
        t(
            "容器使用情况尚未采集，先刷新一次容器列表",
            "Container usage is not known yet — refresh the container list first",
        )
        .to_string()
    } else if count == 0 {
        t(
            "所有镜像都仍被容器使用（含已停止的容器），暂无可清理的镜像",
            "Every image is still used by a container (including stopped ones) — nothing to remove",
        )
        .to_string()
    } else {
        format!(
            "{} {count} · {}",
            t("可清理", "Reclaimable"),
            human_size(bytes)
        )
    };
    let model: Vec<slint::SharedString> = items.into_iter().map(Into::into).collect();
    window.set_docker_image_prune_items(slint::ModelRc::from(
        std::rc::Rc::new(slint::VecModel::from(model)),
    ));
    window.set_docker_image_prune_count(count as i32);
    window.set_docker_image_prune_size(human_size(bytes).into());
    window.set_docker_image_prune_note(note.into());
    window.set_docker_image_prune_open(true);
}

pub(crate) fn dismiss_prune(window: &AppWindow) {
    if window.get_docker_image_prune_busy() {
        return;
    }
    window.set_docker_image_prune_open(false);
}

pub(crate) fn confirm_prune(
    window: &AppWindow,
    runtime: &Arc<Runtime>,
    handles: &std::rc::Rc<RefCell<std::collections::HashMap<String, SessionHandle>>>,
    key: &str,
) {
    if window.get_docker_image_prune_busy() {
        return;
    }
    // 清单为空（全被容器占用 / 使用情况未知）时不该下发 prune。
    if window.get_docker_image_prune_count() <= 0 {
        dismiss_prune(window);
        return;
    }
    let (elev, password) = elevation_and_password(window, key);
    let cmd = command::image_prune_all(&elev);
    let Some(tab_id) = host_tab_id(key) else {
        show_action(
            window,
            t("当前主机没有可用的 SSH 会话", "No live SSH session for this host"),
            true,
        );
        return;
    };
    let rx = {
        let hs = handles.borrow();
        hs.get(&tab_id).map(|handle| match password {
            Some(password) => handle.exec_privileged(cmd, password, TAR_TIMEOUT, OP_MAX_OUTPUT),
            None => handle.exec(cmd, TAR_TIMEOUT, OP_MAX_OUTPUT),
        })
    };
    let Some(rx) = rx else {
        show_action(
            window,
            t("会话已关闭，操作未下发", "The session closed; the action was not sent"),
            true,
        );
        return;
    };
    window.set_docker_image_prune_busy(true);
    let weak = window.as_weak();
    let mode = elev.mode;
    runtime.spawn(async move {
        let result = rx.await;
        let _ = slint::invoke_from_event_loop(move || {
            let Some(window) = weak.upgrade() else { return };
            window.set_docker_image_prune_busy(false);
            window.set_docker_image_prune_open(false);
            match result {
                Err(_) => show_action(
                    &window,
                    t("会话已关闭，操作结果未知", "The session closed before the action finished"),
                    true,
                ),
                Ok(res) => {
                    let ok = !res.timed_out && res.error.is_none() && res.exit_code.unwrap_or(1) == 0;
                    if ok {
                        // 末行是 `Total reclaimed space: 1.2GB`，直接把结论带出来。
                        let summary = res
                            .stdout
                            .lines()
                            .rev()
                            .find(|line| line.to_ascii_lowercase().contains("reclaimed"))
                            .map(|line| line.trim().to_string());
                        let text = match summary {
                            Some(summary) => format!(
                                "{} · {summary}",
                                t("已清理未使用的镜像", "Unused images removed")
                            ),
                            None => t("已清理未使用的镜像", "Unused images removed").to_string(),
                        };
                        show_action(&window, text, false);
                    } else {
                        show_action(
                            &window,
                            format!(
                                "{}: {}",
                                t("清理失败", "Cleanup failed"),
                                error_text(
                                    Some(classify_docker(&res.stderr, res.exit_code, res.timed_out)),
                                    mode
                                )
                            ),
                            true,
                        );
                    }
                }
            }
            refresh_section_now(&window, "images");
        });
    });
}

// ---------------------------------------------------------------------------
// 传输进度 → 导入弹窗
// ---------------------------------------------------------------------------

/// 整段写入输出窗（含命令回显），并收掉「加载中」；窗口已关时只更新缓存。
fn write_output_text(text: &str) {
    let text = super::displayable(text);
    let cell = log_text_cell();
    *cell.borrow_mut() = text.clone();
    if let Some(log) = sub_windows::docker_log_weak().upgrade() {
        log.set_loading(false);
        log.set_log_text(text.into());
    }
}

/// 全局 `SftpTransfer` 事件的旁路：只认 `docker-image-` 前缀，写导入弹窗进度。
pub(crate) fn on_transfer(win: &AppWindow, id: &str, percent: f32, state: u8, detail: &str) {
    if !id.starts_with(TRANSFER_PREFIX) {
        return;
    }
    if !win.get_docker_image_import_open() {
        return;
    }
    win.set_docker_image_import_percent(percent);
    // 传输阶段的状态文案：上传中带百分比，失败直接显示原因。
    let text = match state {
        2 => format!("{}: {detail}", t("上传失败", "Upload failed")),
        4 => t("已取消", "Cancelled").to_string(),
        1 => t("正在导入镜像…", "Loading the image…").to_string(),
        _ => format!(
            "{} {}%",
            t("正在上传镜像文件…", "Uploading…"),
            (percent * 100.0).round() as i32
        ),
    };
    win.set_docker_image_import_status(text.into());
}
