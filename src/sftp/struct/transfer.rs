use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use tokio::sync::mpsc::UnboundedSender;
use tokio::sync::oneshot;

use crate::ssh::RemoteEntry;

/// MCP 单次传输的字节上限。超过就明确拒绝，而不是把整台机器的内存吃掉 ——
/// 大文件请用界面上的 SFTP 面板（它是流式的）。
pub(crate) const MCP_TRANSFER_LIMIT: usize = 64 * 1024 * 1024;

/// Commands sent to the SFTP worker task from the UI thread.
#[derive(Debug)]
pub enum SftpCommand {
    /// List the contents of a remote directory.
    ListDir(String),
    /// Refresh button: re-list the directory *and* re-sync the whole expanded
    /// left tree, so external/own changes (deleted/created dirs) show up without
    /// a reconnect (#189). Plain navigation uses `ListDir` to avoid the extra
    /// per-click tree round-trips.
    RefreshDir(String),
    /// Toggle a directory node in the tree (expand if collapsed, collapse if expanded).
    ToggleTreeNode(String),
    /// Download a remote file to a local directory. `conflict` is resolved in
    /// the UI thread (it may prompt) before the command is sent.
    Download {
        remote: String,
        local_dir: String,
        conflict: DownloadConflict,
    },
    /// Multi-select download (#100): tar the named entries under `remote_dir`
    /// into one archive on the remote, download it, then delete the temp.
    DownloadArchive {
        remote_dir: String,
        names: Vec<String>,
        local_dir: String,
    },
    /// Cancel an in-progress transfer by its id (#100). The partial local file
    /// (and any remote temp archive) are cleaned up.
    CancelTransfer(String),
    /// Upload a local file into a remote directory.
    Upload {
        local: PathBuf,
        remote_dir: String,
        cleanup_after: Option<PathBuf>,
    },
    /// Re-upload an externally edited temp copy to its exact original remote
    /// path (#318). Unlike `Upload`, the destination is the full remote file
    /// path rather than a directory, so the watcher cannot derive a wrong
    /// target from a prefixed temp filename.
    UploadEdited { local: PathBuf, remote: String },
    /// Copy remote entries from this session into another SFTP session.
    CopyTo {
        remotes: Vec<String>,
        target: UnboundedSender<SftpCommand>,
        target_dir: String,
    },
    /// Delete a remote file (falls back to removing an empty directory).
    Delete(String),
    /// Download a file to a temp dir and open it with the OS default app
    /// ("Open/Edit externally", #81). When `edit` is set, watch the temp copy
    /// and re-upload on every change.
    OpenTemp { remote: String, edit: bool },
    /// Rename / move a remote file or directory (#69).
    Rename { from: String, to: String },
    /// Change a remote path's permission bits (POSIX mode, e.g. 0o755) (#69).
    Chmod { path: String, mode: u32 },
    /// Create an empty remote directory (#69).
    MkDir(String),
    /// Create an empty remote file (#69).
    TouchFile(String),
    /// Read a remote file's text for the built-in viewer/editor (#70).
    ReadText { remote: String, edit: bool },
    /// Overwrite a remote file with text from the built-in editor (#70).
    WriteText {
        remote: String,
        content: String,
        /// 一次性回执：成功才允许清 dirty / 关窗。
        reply: oneshot::Sender<Result<(), String>>,
    },
    /// Gracefully shut down the SFTP worker.
    /// MCP：列目录，结果直接回给调用方（不经过界面）。
    McpList {
        path: String,
        reply: oneshot::Sender<Result<Vec<RemoteEntry>, String>>,
    },
    /// MCP：把远端文件整份读下来，写到下载目录里一个不冲突的文件名。
    /// 返回 (实际路径, 是否改名, 字节数)。
    McpDownloadAuto {
        remote: String,
        dir: std::path::PathBuf,
        reply: oneshot::Sender<Result<(std::path::PathBuf, bool, u64), String>>,
    },
    /// MCP：把本地文件整份写到远端路径。
    McpUpload {
        local: PathBuf,
        remote: String,
        reply: oneshot::Sender<Result<u64, String>>,
    },
    /// MCP：新建目录（单层，父目录必须存在）。
    McpMkDir {
        path: String,
        reply: oneshot::Sender<Result<(), String>>,
    },
    /// MCP：删除一条路径。`recursive=false` 时目录必须为空。
    McpRemove {
        path: String,
        recursive: bool,
        reply: oneshot::Sender<Result<(), String>>,
    },
    /// MCP：改名 / 移动（目标已存在会被覆盖，SFTP v3 没有 no-clobber）。
    McpRename {
        from: String,
        to: String,
        reply: oneshot::Sender<Result<(), String>>,
    },
    /// MCP：改权限位。
    McpChmod {
        path: String,
        mode: u32,
        reply: oneshot::Sender<Result<(), String>>,
    },
    /// 精确路径传输（上传 / 下载）+ 进度事件 + 一次性回执。
    ///
    /// 与 MCP 那两个的区别：目标点写死成完整文件路径（不是目录）、不吃 64MB
    /// 上限，供 docker 镜像导入导出这类大文件使用；`id` 由调用方给，便于在
    /// 全局传输列表里按前缀认出「这条是我发的」。
    TransferExact {
        local: PathBuf,
        remote: String,
        upload: bool,
        id: String,
        reply: oneshot::Sender<Result<u64, String>>,
    },
    Close,
}

/// How to resolve a download whose target file already exists. Chosen by the
/// user in the UI thread, before the transfer task starts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DownloadConflict {
    /// Overwrite the existing local file.
    Replace,
    /// Write to a numbered sibling (`report (1).txt`) and keep both.
    KeepBoth,
}

/// Handle retained by the UI to drive a running SFTP worker.
///
/// 只有 `commands`：worker 的 `JoinHandle` 在 `spawn_sftp` 里直接丢弃 —— tokio 里丢弃
/// `JoinHandle` 只是 **detach**，任务照跑；要停它靠下面 `Drop` 发的那条 `Close`。
pub struct SftpHandle {
    pub commands: UnboundedSender<SftpCommand>,
}

impl Drop for SftpHandle {
    fn drop(&mut self) {
        // 没有这个 `Drop`，UI 直接丢弃句柄（关标签页 / 会话结束）不会让 worker 停下来：
        // worker 自己持有一份 `self_tx`（编辑监视器 spawn_edit_watcher 要用），所以
        // `commands.recv()` **永远不会返回 `None`** —— 那条专用 SSH 连接会一直挂着（B1.5）。
        // 显式发 `Close`，worker 收到后即 `break`，连接随之释放。
        let _ = self.commands.send(SftpCommand::Close);
    }
}

pub(crate) type SftpHandles = Arc<Mutex<HashMap<String, SftpHandle>>>;

/// Last terminal cwd followed by each SFTP panel.
pub(crate) type SftpLastCwd = Arc<Mutex<HashMap<String, String>>>;
