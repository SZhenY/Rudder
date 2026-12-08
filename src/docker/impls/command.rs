//! Docker CLI 命令构造。
//!
//! 远端 SSH exec 是非交互 shell，PATH 常常不含 `/usr/local/bin`；所有命令统一带
//! PATH 前缀。容器 id / name 先做字符白名单校验，避免把 MCP / UI 参数拼进 shell。
//!
//! 提权分三档：
//! - `Direct`：按登录用户执行（用户已在 docker 组时最优）；
//! - `SudoNoPass`：`sudo -n`，依赖 NOPASSWD；
//! - `SudoPassword` / `SuPassword`：`sudo -S` / `su -c`，密码经 exec 通道 stdin 写入。
//!
//! `sudo` 不是简单地插在命令前面：sudo 默认 `secure_path` 不含 snap / 自编译安装
//! 目录，所以用 `env PATH="$PATH"` 把外层 shell 已经展开的 PATH 传进去。

pub(crate) const PATH_PREFIX: &str =
    "PATH=/usr/bin:/bin:/usr/sbin:/sbin:/usr/local/bin:/snap/bin; export PATH; ";

const CONTAINER_ID_MAX: usize = 128;
const ACCOUNT_MAX: usize = 64;

/// 提权方式。`SudoPassword` / `SuPassword` 需要配合 `exec_privileged` 写入密码。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Mode {
    Direct,
    SudoNoPass,
    SudoPassword,
    SuPassword,
}

impl Mode {
    /// 是否要通过 exec 通道把密码写进 stdin。
    pub(crate) fn uses_password(self) -> bool {
        matches!(self, Mode::SudoPassword | Mode::SuPassword)
    }
}

/// 一条命令的提权参数。`target_user` 为空时按 root 处理。
#[derive(Clone, PartialEq, Eq, Debug)]
pub(crate) struct Elevation {
    pub mode: Mode,
    pub target_user: String,
}

impl Elevation {
    pub(crate) fn direct() -> Self {
        Self {
            mode: Mode::Direct,
            target_user: String::new(),
        }
    }

    pub(crate) fn sudo_nopass(user: &str) -> Self {
        Self {
            mode: Mode::SudoNoPass,
            target_user: user.to_string(),
        }
    }

    pub(crate) fn sudo_password(user: &str) -> Self {
        Self {
            mode: Mode::SudoPassword,
            target_user: user.to_string(),
        }
    }

    pub(crate) fn su(user: &str) -> Self {
        Self {
            mode: Mode::SuPassword,
            target_user: user.to_string(),
        }
    }
}

/// 统一的命令外壳。
fn wrap(elev: &Elevation, argv: &str) -> String {
    match elev.mode {
        Mode::Direct => format!("{PATH_PREFIX}{argv}"),
        Mode::SudoNoPass => {
            let user = sudo_user_flag(&elev.target_user);
            format!("{PATH_PREFIX}sudo -n{user} env PATH=\"$PATH\" {argv}")
        }
        Mode::SudoPassword => {
            let user = sudo_user_flag(&elev.target_user);
            format!("{PATH_PREFIX}LC_ALL=C sudo -S -p 'Password:'{user} env PATH=\"$PATH\" {argv}")
        }
        Mode::SuPassword => {
            // `su -` 会重置 PATH，内层命令必须自带 PATH 前缀；整段命令单引号转义后
            // 交给 `su -c`，避免容器 id / format 里的引号破坏外层。
            let inner = format!("{PATH_PREFIX}{argv}");
            format!(
                "LC_ALL=C su - {user} -c {quoted}",
                user = account_name(&elev.target_user),
                quoted = shell_single_quote(&inner)
            )
        }
    }
}

/// `sudo -u`：空 / root 时不加参数，root 是默认目标。
fn sudo_user_flag(user: &str) -> String {
    let user = user.trim();
    if user.is_empty() || user == "root" {
        String::new()
    } else {
        format!(" -u {}", account_name(user))
    }
}

/// 账号名白名单；非法值退回 root，绝不把 UI 输入原样拼进 shell。
fn account_name(user: &str) -> String {
    let user = user.trim();
    if !user.is_empty()
        && user.len() <= ACCOUNT_MAX
        && user
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'.' | b'-'))
    {
        user.to_string()
    } else {
        "root".to_string()
    }
}

fn shell_single_quote(s: &str) -> String {
    format!("'{}'", s.replace('\'', "'\\''"))
}

/// `docker ps` 输出每行一个 JSON 对象，字段由 `PsRow` 解析。
pub(crate) fn ps(all: bool, elev: &Elevation) -> String {
    let all = if all { " --all" } else { "" };
    wrap(elev, &format!("docker ps{all} --format '{{{{json .}}}}'"))
}

// ---------------------------------------------------------------------------
// 创建容器：把向导里的结构化输入拼成一条 `docker create`
// ---------------------------------------------------------------------------

/// 一条端口映射。`host` 为空 = 由 docker 分配随机宿主端口。
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct PortMap {
    pub(crate) host: String,
    pub(crate) container: String,
    /// `tcp` / `udp`，空值按 tcp。
    pub(crate) proto: String,
}

/// 一条挂载。
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct VolumeMap {
    /// 宿主绝对路径或卷名。
    pub(crate) source: String,
    pub(crate) target: String,
    pub(crate) read_only: bool,
}

/// `docker create` 的输入。空字符串 / 空集合表示不下发对应参数。
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct ContainerSpec {
    pub(crate) image: String,
    pub(crate) name: String,
    pub(crate) restart_unless_stopped: bool,
    /// 0 = 自动（不下发 `--cpu-shares`）。
    pub(crate) cpu_shares: u32,
    /// 空 = 自动（不下发 `--memory`）。
    pub(crate) memory: String,
    pub(crate) ports: Vec<PortMap>,
    /// `custom` / `host` / `none`。
    pub(crate) network_mode: String,
    /// `custom` 模式下要接入的网络名。
    pub(crate) networks: Vec<String>,
    pub(crate) ipv4: String,
    pub(crate) volumes: Vec<VolumeMap>,
    pub(crate) env: Vec<(String, String)>,
    pub(crate) privileged: bool,
    pub(crate) cap_add: Vec<String>,
    pub(crate) cap_drop: Vec<String>,
    /// 覆盖镜像的 ENTRYPOINT；空 = 用镜像自带的。
    pub(crate) entrypoint: String,
    /// 覆盖 CMD；空 = 用镜像自带的。
    pub(crate) command: Vec<String>,
}

/// 容器名：与 docker 的规则一致，首字符字母数字，其余允许 `_.-`，最长 63。
pub(crate) fn checked_container_name(name: &str) -> Result<&str, ()> {
    let name = name.trim();
    let bytes = name.as_bytes();
    if bytes.is_empty() || bytes.len() > 63 {
        return Err(());
    }
    if !bytes[0].is_ascii_alphanumeric() {
        return Err(());
    }
    if !bytes
        .iter()
        .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'.' | b'-'))
    {
        return Err(());
    }
    Ok(name)
}

/// 内存上限：`256m` / `1g` / `512`（默认字节）。只允许 6m–1024g。
fn checked_memory(raw: &str) -> Result<&str, ()> {
    let text = raw.trim();
    let split = text
        .find(|c: char| !c.is_ascii_digit() && c != '.')
        .unwrap_or(text.len());
    let (number, unit) = text.split_at(split);
    let Ok(value) = number.parse::<f64>() else {
        return Err(());
    };
    let factor = match unit.trim().to_ascii_lowercase().as_str() {
        "" | "b" => 1.0,
        "k" | "kb" => 1024.0,
        "m" | "mb" => 1024.0 * 1024.0,
        "g" | "gb" => 1024.0 * 1024.0 * 1024.0,
        _ => return Err(()),
    };
    let bytes = value * factor;
    // docker 的最小内存限制是 6MB；上限给 1TB 兜底，防止手滑。
    if !(6.0 * 1024.0 * 1024.0..=1024.0 * 1024.0 * 1024.0 * 1024.0).contains(&bytes) {
        return Err(());
    }
    Ok(text)
}

/// 端口号：1–65535 的十进制。
fn checked_port(raw: &str) -> Result<&str, ()> {
    let text = raw.trim();
    if text.is_empty() || text.len() > 5 || !text.bytes().all(|b| b.is_ascii_digit()) {
        return Err(());
    }
    match text.parse::<u32>() {
        Ok(port) if (1..=65535).contains(&port) => Ok(text),
        _ => Err(()),
    }
}

fn port_arg(port: &PortMap) -> Result<String, ()> {
    let container = checked_port(&port.container)?;
    let proto = match port.proto.trim().to_ascii_lowercase().as_str() {
        "" | "tcp" => "tcp",
        "udp" => "udp",
        _ => return Err(()),
    };
    let host = port.host.trim();
    if host.is_empty() {
        return Ok(format!("{container}/{proto}"));
    }
    Ok(format!("{host}:{container}/{proto}"))
}

/// 挂载：宿主侧是绝对路径或合法卷名，容器侧必须绝对路径。
fn volume_arg(volume: &VolumeMap) -> Result<String, ()> {
    let source = volume.source.trim();
    let target = checked_remote_path(&volume.target)?;
    let source = if source.starts_with('/') {
        checked_remote_path(source)?.to_string()
    } else if source.is_empty()
        || source.len() > 128
        || !source.as_bytes()[0].is_ascii_alphanumeric()
        || !source
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'.' | b'-'))
    {
        return Err(());
    } else {
        source.to_string()
    };
    let ro = if volume.read_only { ":ro" } else { "" };
    Ok(shell_single_quote(&format!("{source}:{target}{ro}")))
}

/// 环境变量名：`[A-Za-z_][A-Za-z0-9_]*`。
pub(crate) fn checked_env_key(key: &str) -> Result<&str, ()> {
    let key = key.trim();
    let bytes = key.as_bytes();
    if bytes.is_empty() || bytes.len() > 128 {
        return Err(());
    }
    if !(bytes[0].is_ascii_alphabetic() || bytes[0] == b'_') {
        return Err(());
    }
    if !bytes
        .iter()
        .all(|b| b.is_ascii_alphanumeric() || *b == b'_')
    {
        return Err(());
    }
    Ok(key)
}

/// capability 名：`[A-Z][A-Z0-9_]*`（如 `NET_ADMIN`）。
fn checked_cap(cap: &str) -> Result<&str, ()> {
    let cap = cap.trim();
    let bytes = cap.as_bytes();
    if bytes.is_empty() || bytes.len() > 64 || !bytes[0].is_ascii_uppercase() {
        return Err(());
    }
    if !bytes
        .iter()
        .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit() || *b == b'_')
    {
        return Err(());
    }
    Ok(cap)
}

/// IPv4 点分十进制。
fn checked_ipv4(raw: &str) -> Result<&str, ()> {
    let text = raw.trim();
    let parts: Vec<&str> = text.split('.').collect();
    if parts.len() != 4 {
        return Err(());
    }
    for part in parts {
        if part.is_empty() || part.len() > 3 || !part.bytes().all(|b| b.is_ascii_digit()) {
            return Err(());
        }
        match part.parse::<u32>() {
            Ok(value) if value <= 255 => {}
            _ => return Err(()),
        }
    }
    Ok(text)
}

/// 拼一条 `docker create`。
///
/// 所有自由文本（环境变量值、entrypoint、命令参数）都走单引号转义；容器名、
/// 端口、路径、capability 全部先过白名单，避免把 UI 输入拼进 shell。
pub(crate) fn container_create(spec: &ContainerSpec, elev: &Elevation) -> Result<String, ()> {
    let image = checked_image_ref(&spec.image)?;
    let name = checked_container_name(&spec.name)?;
    let mut args = format!("docker create --name {name}");

    if spec.restart_unless_stopped {
        args.push_str(" --restart unless-stopped");
    }
    if spec.cpu_shares > 0 {
        if spec.cpu_shares > 1024 {
            return Err(());
        }
        args.push_str(&format!(" --cpu-shares {}", spec.cpu_shares));
    }
    if !spec.memory.trim().is_empty() {
        args.push_str(&format!(" --memory {}", checked_memory(&spec.memory)?));
    }
    for port in &spec.ports {
        args.push_str(&format!(" -p {}", port_arg(port)?));
    }
    match spec.network_mode.trim() {
        "host" => args.push_str(" --network host"),
        "none" => args.push_str(" --network none"),
        _ => {
            for network in &spec.networks {
                args.push_str(&format!(" --network {}", checked_network_name(network)?));
            }
            if !spec.ipv4.trim().is_empty() {
                // `--ip` 只对单一用户自定义网络有效。
                if spec.networks.len() != 1 {
                    return Err(());
                }
                args.push_str(&format!(" --ip {}", checked_ipv4(&spec.ipv4)?));
            }
        }
    }
    for volume in &spec.volumes {
        args.push_str(&format!(" -v {}", volume_arg(volume)?));
    }
    for (key, value) in &spec.env {
        let key = checked_env_key(key)?;
        args.push_str(&format!(
            " -e {}",
            shell_single_quote(&format!("{key}={value}"))
        ));
    }
    if spec.privileged {
        args.push_str(" --privileged");
    }
    for cap in &spec.cap_add {
        args.push_str(&format!(" --cap-add {}", checked_cap(cap)?));
    }
    for cap in &spec.cap_drop {
        args.push_str(&format!(" --cap-drop {}", checked_cap(cap)?));
    }
    if !spec.entrypoint.trim().is_empty() {
        args.push_str(&format!(
            " --entrypoint {}",
            shell_single_quote(spec.entrypoint.trim())
        ));
    }
    // `--` 之后是镜像与 CMD：镜像名已过白名单，不会以 `-` 开头。
    args.push_str(&format!(" -- {image}"));
    for arg in &spec.command {
        args.push_str(&format!(" {}", shell_single_quote(arg)));
    }
    Ok(wrap(elev, &args))
}

/// `docker export -o <path> -- <id>`：把容器文件系统导出成 tar（不含镜像层元数据）。
pub(crate) fn container_export(id: &str, path: &str, elev: &Elevation) -> Result<String, ()> {
    let id = checked_id(id)?;
    let path = checked_remote_path(path)?;
    Ok(wrap(elev, &format!("docker export -o {path} -- {id}")))
}

/// `docker inspect --type container -- <id>`：详情窗、克隆与导出配置共用。
pub(crate) fn container_inspect(id: &str, elev: &Elevation) -> Result<String, ()> {
    let id = checked_id(id)?;
    Ok(wrap(
        elev,
        &format!("docker inspect --type container -- {id}"),
    ))
}

/// `docker stats --no-stream --format '{{json .}}'`：一次拿到运行中容器的资源快照。
///
/// 不带 `ids` 时统计全部运行中容器（列表页）；带 `ids` 时只统计这些（详情窗）。
/// 容器数量上限 200，避免一条命令拉太久把 exec 队列占死。
pub(crate) fn container_stats(ids: Option<&[String]>, elev: &Elevation) -> Option<String> {
    let mut args = String::new();
    if let Some(ids) = ids {
        if ids.is_empty() || ids.len() > 200 {
            return None;
        }
        for id in ids {
            let id = checked_id(id).ok()?;
            args.push(' ');
            args.push_str(id);
        }
    }
    Some(wrap(
        elev,
        &format!("docker stats --no-stream --format '{{{{json .}}}}'{args}"),
    ))
}

/// Docker Compose 项目列表（compose v2 插件）。
///
/// `ls` 的 `--format` 只接受 `table | json`，不认 Go 模板：传 `{{json .}}` 会落进
/// legacy 分支，把多个项目拼成一行且不带换行，逐行解析永远拿到 0 条。
pub(crate) fn compose_ls(all: bool, elev: &Elevation) -> String {
    let all = if all { " --all" } else { "" };
    wrap(elev, &format!("docker compose ls{all} --format json"))
}

/// Compose 项目名白名单：小写字母 / 数字打头，仅含小写字母、数字、`-`、`_`，1–63 位。
///
/// 同时挡住 `-f`、`--project-directory` 这类会被当成参数的值。
pub(crate) fn checked_compose_name(name: &str) -> Result<&str, ()> {
    let name = name.trim();
    if name.is_empty() || name.len() > 63 {
        return Err(());
    }
    let first = name.as_bytes()[0];
    if !first.is_ascii_lowercase() && !first.is_ascii_digit() {
        return Err(());
    }
    if !name
        .bytes()
        .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'-' | b'_'))
    {
        return Err(());
    }
    Ok(name)
}

/// 读远端 compose 文件内容（详情页展示用）。
///
/// 只接受绝对路径；`cat` 的参数用单引号包裹，路径里的空格与 shell 元字符不会生效。
pub(crate) fn compose_read_file(path: &str, elev: &Elevation) -> Result<String, ()> {
    let path = path.trim();
    if path.is_empty()
        || !path.starts_with('/')
        || path.len() > 512
        || path.contains('\n')
        || path.contains('\r')
        || path.contains('\'')
    {
        return Err(());
    }
    Ok(wrap(elev, &format!("cat {}", shell_single_quote(path))))
}

/// 项目级子命令。全部带上 `-f` / `--project-directory`：
/// compose v2 的 `start|stop|restart|logs|ps|down` 都会先加载项目配置，只给 `-p`
/// 在「当前目录没有 compose 文件」时会直接报 `no configuration file provided`。
pub(crate) fn compose_start(
    name: &str,
    config_files: &str,
    elev: &Elevation,
) -> Result<String, ()> {
    compose_project_cmd(name, config_files, "start", elev)
}

pub(crate) fn compose_stop(
    name: &str,
    config_files: &str,
    elev: &Elevation,
) -> Result<String, ()> {
    // 与容器 `stop -t 5` 一致：默认 10 秒太长，列表看起来像卡住。
    compose_project_cmd(name, config_files, "stop -t 5", elev)
}

pub(crate) fn compose_restart(
    name: &str,
    config_files: &str,
    elev: &Elevation,
) -> Result<String, ()> {
    compose_project_cmd(name, config_files, "restart -t 5", elev)
}

/// `down` 不带 `--volumes`：默认保留数据卷，避免误删业务数据。
pub(crate) fn compose_down(
    name: &str,
    config_files: &str,
    elev: &Elevation,
) -> Result<String, ()> {
    compose_project_cmd(name, config_files, "down", elev)
}

pub(crate) fn compose_logs(
    name: &str,
    config_files: &str,
    tail: usize,
    elev: &Elevation,
) -> Result<String, ()> {
    let tail = tail.clamp(1, 5000);
    compose_project_cmd(name, config_files, &format!("logs --tail {tail} --no-color"), elev)
}

pub(crate) fn compose_ps(
    name: &str,
    config_files: &str,
    elev: &Elevation,
) -> Result<String, ()> {
    compose_project_cmd(name, config_files, "ps --format json", elev)
}

/// `docker compose -p NAME [--project-directory D] [-f F]… <sub>`。
///
/// `config_files` 由 `compose ls` 给出，多文件时逗号分隔，逐个转成 `-f`；第一个
/// 文件的父目录作为项目目录 —— 远端 home 不存在时 shell 的 cwd 落在 `/`，不显式
/// 指定的话 compose 会按 `/` 解析相对路径（build context、bind mount）。
fn compose_project_cmd(
    name: &str,
    config_files: &str,
    sub: &str,
    elev: &Elevation,
) -> Result<String, ()> {
    let name = checked_compose_name(name)?;
    let mut args = String::new();
    let mut count = 0;
    let mut first_dir: Option<&str> = None;
    for file in config_files.split(',') {
        let file = file.trim();
        if file.is_empty() {
            continue;
        }
        if file.len() > 512 || file.contains('\n') || file.contains('\r') {
            return Err(());
        }
        if first_dir.is_none() {
            first_dir = file.rsplit_once('/').map(|(dir, _)| dir);
        }
        // 路径可能有空格，整段单引号包住；su 档外层会再转义一次。
        args.push_str(&format!(" -f {}", shell_single_quote(file)));
        count += 1;
        if count > 8 {
            return Err(());
        }
    }
    let dir = match first_dir.filter(|dir| !dir.is_empty()) {
        Some(dir) => format!(" --project-directory {}", shell_single_quote(dir)),
        None => String::new(),
    };
    Ok(wrap(
        elev,
        &format!("docker compose -p {name}{dir}{args} {sub}"),
    ))
}

/// `up -d`：从未启动过的项目只有 `up` 能拉起，`start` 会报 no containers。
pub(crate) fn compose_up(name: &str, config_files: &str, elev: &Elevation) -> Result<String, ()> {
    compose_project_cmd(name, config_files, "up -d", elev)
}

/// 删除项目的 compose 配置文件（`down` 之后调用）。
///
/// 只删 `compose ls` 给出的文件，不动目录本身 —— 同目录里可能还有用户数据。
pub(crate) fn compose_remove_files(config_files: &str, elev: &Elevation) -> Result<String, ()> {
    let mut args = String::new();
    let mut count = 0;
    for file in config_files.split(',') {
        let file = file.trim();
        if file.is_empty() {
            continue;
        }
        if !file.starts_with('/')
            || file.len() > 512
            || file.contains('\n')
            || file.contains('\r')
            || file.contains('\'')
        {
            return Err(());
        }
        args.push_str(&format!(" {}", shell_single_quote(file)));
        count += 1;
        if count > 8 {
            return Err(());
        }
    }
    if count == 0 {
        return Err(());
    }
    Ok(wrap(elev, &format!("rm -f{args}")))
}

/// compose 文件大小上限（1MB）。
pub(crate) const COMPOSE_FILE_MAX_BYTES: usize = 1024 * 1024;
/// 单条 heredoc 的正文上限。Linux 单个 argv 上限 128KB，留足余量。
const COMPOSE_CHUNK_BYTES: usize = 32 * 1024;

fn checked_remote_dir(dir: &str) -> Result<&str, ()> {
    let dir = dir.trim().trim_end_matches('/');
    if dir.is_empty() || !dir.starts_with('/') || dir.len() > 512 {
        return Err(());
    }
    if !dir
        .bytes()
        .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'/' | b'.' | b'_' | b'-'))
    {
        return Err(());
    }
    Ok(dir)
}

/// 生成「写 docker-compose.yml」的命令序列：清理 → 建目录 → 分块追加 → 原子替换。
///
/// 每条都是**单命令**，两个原因：
/// 1. `sudo env … mkdir -p X && cat > X/f` 里只有 `mkdir` 提权，`cat` / `mv` 仍是
///    普通用户 —— 目录属 root 时会写失败。拆开后每条各自提权。
/// 2. 1MB 正文塞进一条 `sh -c` 会超出 Linux 单参数 128KB 上限（E2BIG），按块追加。
pub(crate) fn compose_write_commands(
    dir: &str,
    content: &str,
    elev: &Elevation,
) -> Result<Vec<String>, ()> {
    let dir = checked_remote_dir(dir)?;
    let content = content.replace("\r\n", "\n");
    let content = content.trim_end_matches('\n');
    if content.trim().is_empty() || content.len() > COMPOSE_FILE_MAX_BYTES {
        return Err(());
    }
    let chunks = chunk_lines(content, COMPOSE_CHUNK_BYTES).ok_or(())?;
    let tmp = format!("{dir}/.docker-compose.yml.rudder-tmp");
    let file = format!("{dir}/docker-compose.yml");

    let mut cmds = vec![
        // 先清掉上次失败留下的半截临时文件。
        wrap(elev, &format!("rm -f {tmp}")),
        wrap(elev, &format!("mkdir -p {dir}")),
    ];
    for chunk in chunks {
        // 正文里出现分隔符会提前结束 heredoc：换后缀直到不冲突。
        let mut delim = String::from("RUDDER_EOF");
        let mut attempt = 0;
        while chunk.lines().any(|line| line.trim() == delim) {
            attempt += 1;
            if attempt > 8 {
                return Err(());
            }
            delim = format!("RUDDER_EOF_{attempt}");
        }
        cmds.push(wrap(
            elev,
            &format!("cat >> {tmp} <<'{delim}'\n{chunk}\n{delim}"),
        ));
    }
    cmds.push(wrap(elev, &format!("mv -f {tmp} {file}")));
    Ok(cmds)
}

/// 按行切块，保证任何块都不超过 `limit`。单行自身超限时返回 `None`：
/// 硬切会在行中间插换行，等于改坏 YAML，宁可直接拒绝。
fn chunk_lines(content: &str, limit: usize) -> Option<Vec<String>> {
    let mut chunks = Vec::new();
    let mut current = String::new();
    for line in content.split_inclusive('\n') {
        if line.len() > limit {
            return None;
        }
        if !current.is_empty() && current.len() + line.len() > limit {
            chunks.push(std::mem::take(&mut current));
        }
        current.push_str(line);
    }
    if !current.is_empty() {
        chunks.push(current);
    }
    Some(chunks)
}

/// 本地镜像列表。
pub(crate) fn images(elev: &Elevation) -> String {
    wrap(elev, "docker images --format '{{json .}}'")
}

// ---------------------------------------------------------------------------
// 镜像：拉取 / 登录 / 导入导出 / 删除 / 清理
// ---------------------------------------------------------------------------

/// 镜像引用：`[registry[:port]/]repo[/repo]:tag`，可带 `@sha256:…` 摘要。
///
/// Docker 的引用本身全小写，仓库段允许 `_` 与 `.`；tag 允许大小写、`_`、`.`、`-`。
/// 首字符必须字母数字 —— 挡住 `-f`、`--help` 这类会被当成参数的值。
pub(crate) fn checked_image_ref(name: &str) -> Result<&str, ()> {
    let name = name.trim();
    if name.is_empty() || name.len() > 255 {
        return Err(());
    }
    let first = name.as_bytes()[0];
    if !first.is_ascii_alphanumeric() {
        return Err(());
    }
    if !name.bytes().all(|b| {
        b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'/' | b':' | b'-' | b'@')
    }) {
        return Err(());
    }
    // 只允许一个 `@`，且不能出现在开头 / 结尾。
    if name.matches('@').count() > 1 {
        return Err(());
    }
    if name.ends_with('@') || name.ends_with('/') || name.ends_with(':') {
        return Err(());
    }
    Ok(name)
}

/// `docker pull <name>`。
pub(crate) fn image_pull(name: &str, elev: &Elevation) -> Result<String, ()> {
    let name = checked_image_ref(name)?;
    Ok(wrap(elev, &format!("docker pull -- {name}")))
}

/// 从用户输入得到 `(规范化镜像引用, 登录用 registry)`。
///
/// 接受：`nginx`、`repo/image:tag`、`registry:5000/repo/image`、Docker Hub 页面 URL。
/// 缺 tag 补 `:latest`（有 `@sha256:` 摘要时不补）。registry 只在确实像主机名
/// （含 `.` / `:` 或是 `localhost`）时才有值，否则是 Docker Hub 默认。
///
/// UI 与 MCP 共用这一份：两边对「用户到底想要哪个镜像」的判断必须一致。
pub(crate) fn normalize_image_ref(input: &str) -> Option<(String, String)> {
    let raw = input.trim();
    if raw.is_empty() {
        return None;
    }
    let mut text = if raw.starts_with("http://") || raw.starts_with("https://") {
        hub_url_ref(raw)?
    } else {
        raw.to_string()
    };
    text = text.trim_end_matches('/').to_string();
    if text.is_empty() {
        return None;
    }

    // 已带 tag：最后一个 `:` 在最后一个 `/` 之后，且不是 `@sha256:` 摘要。
    let tag_known = !text.contains('@')
        && match (text.rfind('/'), text.rfind(':')) {
            (Some(slash), Some(colon)) => colon > slash,
            (None, Some(_)) => true,
            _ => false,
        };
    if !tag_known && !text.contains('@') {
        text.push_str(":latest");
    }
    let reference = checked_image_ref(&text).ok()?.to_string();

    let first = reference.split('/').next().unwrap_or_default();
    let is_host = reference.contains('/')
        && (first.contains('.') || first.contains(':') || first == "localhost");
    let registry = if is_host { first.to_string() } else { String::new() };
    Some((reference, registry))
}

/// Docker Hub 页面 URL → 镜像引用。
///
/// 支持 `hub.docker.com/r/<ns>/<repo>`、`/_/<repo>`，以及带 `/tags?name=<tag>`
/// 的页面（把 tag 带出来）。其它站点的 URL 一律拒绝 —— 猜不出仓库路径时宁可
/// 报错，也不要拼出一个看起来能跑错的镜像名。
fn hub_url_ref(url: &str) -> Option<String> {
    let rest = url
        .trim_start_matches("https://")
        .trim_start_matches("http://");
    let (host, path) = rest.split_once('/').unwrap_or((rest, ""));
    if host != "hub.docker.com" && !host.ends_with(".hub.docker.com") {
        return None;
    }
    let path = path.split(['?', '#']).next().unwrap_or("");
    let segments: Vec<&str> = path.split('/').filter(|s| !s.is_empty()).collect();
    let repo = match segments.as_slice() {
        ["r", ns, repo, ..] => format!("{ns}/{repo}"),
        ["_", repo, ..] => (*repo).to_string(),
        _ => return None,
    };
    let tag = url
        .split_once('?')
        .and_then(|(_, query)| query.split('&').find_map(|pair| pair.strip_prefix("name=")))
        .map(str::trim)
        .filter(|tag| !tag.is_empty());
    Some(match tag {
        Some(tag) => format!("{repo}:{tag}"),
        None => repo,
    })
}

/// 登录用的 registry 主机名：`host[:port]`，不含路径。空串 = Docker Hub 默认。
pub(crate) fn checked_registry(host: &str) -> Result<&str, ()> {
    let host = host.trim();
    if host.is_empty() {
        return Ok("");
    }
    if host.len() > 255 {
        return Err(());
    }
    let (name, port) = match host.rsplit_once(':') {
        Some((name, port)) if !port.is_empty() => (name, Some(port)),
        _ => (host, None),
    };
    if name.is_empty() || name.starts_with('.') || name.starts_with('-') {
        return Err(());
    }
    if !name
        .bytes()
        .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'-' | b'_'))
    {
        return Err(());
    }
    if let Some(port) = port
        && !port.bytes().all(|b| b.is_ascii_digit())
    {
        return Err(());
    }
    Ok(host)
}

/// `docker login [-u user] --password-stdin`。
///
/// 口令只经 exec 通道的 stdin 写入（见 `SessionHandle::exec_with_stdin`），
/// 既不在命令行里，也不会进远端 shell 的历史。
pub(crate) fn image_login(registry: &str, user: &str, elev: &Elevation) -> Result<String, ()> {
    let registry = checked_registry(registry)?;
    let server = if registry.is_empty() {
        String::new()
    } else {
        format!(" {registry}")
    };
    let user = user.trim();
    let user_flag = if user.is_empty() {
        String::new()
    } else {
        format!(" -u {}", account_name(user))
    };
    Ok(wrap(
        elev,
        &format!("docker login{server}{user_flag} --password-stdin"),
    ))
}

/// `docker logout <registry>`：清理拉取后残留的凭据。
pub(crate) fn image_logout(registry: &str, elev: &Elevation) -> Result<String, ()> {
    let registry = checked_registry(registry)?;
    let server = if registry.is_empty() {
        String::new()
    } else {
        format!(" {registry}")
    };
    Ok(wrap(elev, &format!("docker logout{server}")))
}

/// 远端绝对文件路径白名单：只允许字母数字与 `/ . _ - :`，拒绝引号与换行。
pub(crate) fn checked_remote_path(path: &str) -> Result<&str, ()> {
    let path = path.trim();
    if path.is_empty() || path.len() > 512 || !path.starts_with('/') {
        return Err(());
    }
    if !path
        .bytes()
        .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'/' | b'.' | b'_' | b'-' | b':'))
    {
        return Err(());
    }
    if path.ends_with('/') {
        return Err(());
    }
    Ok(path)
}

/// `docker save -o <path> <id>`：导出镜像为 tar。
/// 保存目标：`repo:tag` 引用或镜像 ID（可带 `sha256:` 前缀）。
fn checked_image_target(target: &str) -> Result<&str, ()> {
    checked_image_id(target).or_else(|_| checked_image_ref(target))
}

pub(crate) fn image_save(target: &str, path: &str, elev: &Elevation) -> Result<String, ()> {
    image_save_many(&[target.to_string()], path, elev)
}

/// 一次导出多个引用（同一镜像的所有标签）：归档里的 RepoTags 会带上全部名字，
/// 换台机器 load 回来仍是完整的 `repo:tag`，不会退化成 `<none>`。
pub(crate) fn image_save_many(
    targets: &[String],
    path: &str,
    elev: &Elevation,
) -> Result<String, ()> {
    const MAX_TARGETS: usize = 32;
    if targets.is_empty() || targets.len() > MAX_TARGETS {
        return Err(());
    }
    let path = checked_remote_path(path)?;
    let mut refs = String::new();
    for target in targets {
        let target = checked_image_target(target)?;
        if !refs.is_empty() {
            refs.push(' ');
        }
        refs.push_str(target);
    }
    Ok(wrap(elev, &format!("docker save -o {path} -- {refs}")))
}

/// `docker image inspect <target>`：导出时连同镜像详情一起存下来。
pub(crate) fn image_inspect(target: &str, elev: &Elevation) -> Result<String, ()> {
    let target = checked_image_target(target)?;
    Ok(wrap(
        elev,
        &format!("docker image inspect -- {target}"),
    ))
}

/// `docker load -i <path>`：从 tar 导入镜像。
pub(crate) fn image_load(path: &str, elev: &Elevation) -> Result<String, ()> {
    let path = checked_remote_path(path)?;
    Ok(wrap(elev, &format!("docker load -i {path}")))
}

/// 镜像 ID：允许 `sha256:` 前缀（`docker load` 的 `Loaded image ID` 就带前缀）。
fn checked_image_id(id: &str) -> Result<&str, ()> {
    let id = id.trim();
    let bare = id.strip_prefix("sha256:").unwrap_or(id);
    if bare.is_empty()
        || bare.len() > CONTAINER_ID_MAX
        || !bare.bytes().all(|b| b.is_ascii_alphanumeric())
    {
        return Err(());
    }
    Ok(id)
}

/// `docker tag <id> <name>`：给无标签的镜像补一个可引用的名字。
pub(crate) fn image_tag(id: &str, name: &str, elev: &Elevation) -> Result<String, ()> {
    let id = checked_image_id(id)?;
    let name = checked_image_ref(name)?;
    Ok(wrap(elev, &format!("docker tag {id} {name}")))
}

/// `docker rmi [-f] <id>`。
pub(crate) fn image_rm(id: &str, force: bool, elev: &Elevation) -> Result<String, ()> {
    let id = checked_id(id)?;
    let force = if force { "-f " } else { "" };
    Ok(wrap(elev, &format!("docker rmi {force}-- {id}")))
}

/// `docker image prune -a -f`：删除所有未被容器使用的镜像。
///
/// `-f` 跳过交互确认 —— 确认由 UI 承担（红色弹窗 + 「我已知晓」勾选）。
pub(crate) fn image_prune_all(elev: &Elevation) -> String {
    wrap(elev, "docker image prune -a -f")
}

/// `rm -f <path>`：清理导入/导出用的远端临时归档。
pub(crate) fn remove_remote_file(path: &str, elev: &Elevation) -> Result<String, ()> {
    let path = checked_remote_path(path)?;
    Ok(wrap(elev, &format!("rm -f {path}")))
}

/// 网络列表。
pub(crate) fn network_ls(elev: &Elevation) -> String {
    wrap(elev, "docker network ls --format '{{json .}}'")
}

/// 建网驱动。`host` / `none` 只用于内置网络、不能再新建；`overlay` 需要 Swarm。
pub(crate) const NETWORK_DRIVERS: &[&str] = &["bridge", "macvlan", "ipvlan"];
/// ipvlan 的运行模式（`-o ipvlan_mode=`）。Docker 的 macvlan 不暴露运行模式。
pub(crate) const IPVLAN_MODES: &[&str] = &["l2", "l3"];

/// 网络名：2–128 位、首字符字母或数字、仅 `A-Za-z0-9_.-`（Docker libnetwork 规则）。
///
/// 不复用 `checked_id`：容器 id 允许单字符且错误文案是「容器 ID 非法」。
pub(crate) fn checked_network_name(name: &str) -> Result<&str, ()> {
    let name = name.trim();
    let bytes = name.as_bytes();
    if bytes.len() < 2 || bytes.len() > 128 {
        return Err(());
    }
    if !bytes[0].is_ascii_alphanumeric() {
        return Err(());
    }
    if !bytes
        .iter()
        .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'.' | b'-'))
    {
        return Err(());
    }
    Ok(name)
}

/// 网卡名（`-o parent=`）：`A-Za-z0-9_.:@-`，最长 64 位。VLAN 子接口形如 `eth0.50`。
pub(crate) fn checked_iface(name: &str) -> Result<&str, ()> {
    let name = name.trim();
    if name.is_empty() || name.len() > 64 {
        return Err(());
    }
    if !name
        .bytes()
        .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'.' | b':' | b'@' | b'-'))
    {
        return Err(());
    }
    Ok(name)
}

/// 一次 `network inspect` 取全部网络的 IPAM，每个网络一行。
///
/// 显式传网络名（来自 `network ls`，已过白名单），不用 `$(...)`；`;` 只出现在
/// 模板字符串内部，四档提权都能直接用。
pub(crate) fn network_inspect(names: &[String], elev: &Elevation) -> Option<String> {
    const MAX_NAMES: usize = 500;
    if names.is_empty() || names.len() > MAX_NAMES {
        return None;
    }
    let mut list = String::new();
    for name in names {
        let name = checked_network_name(name).ok()?;
        if !list.is_empty() {
            list.push(' ');
        }
        list.push_str(name);
    }
    Some(wrap(
        elev,
        &format!(
            "docker network inspect --format '{{{{.Name}}}}|{{{{.Driver}}}}|{{{{.EnableIPv6}}}}|{{{{.Internal}}}}|{{{{range .IPAM.Config}}}}{{{{.Subnet}}}}~{{{{.Gateway}}}};{{{{end}}}}' {list}"
        ),
    ))
}

/// `docker network rm -- NAME`。
pub(crate) fn network_rm(name: &str, elev: &Elevation) -> Result<String, ()> {
    let name = checked_network_name(name)?;
    Ok(wrap(elev, &format!("docker network rm -- {name}")))
}

/// `docker network create`。
///
/// `parent` 只对 macvlan / ipvlan 生效，`mode` 只对 ipvlan 生效；传错直接拒绝，
/// 避免拼出 docker 不认识的参数。子网 / 网关 / IP 范围留空即由 Docker 自动分配。
#[allow(clippy::too_many_arguments)]
pub(crate) fn network_create(
    name: &str,
    driver: &str,
    parent: &str,
    mode: &str,
    subnet: &str,
    gateway: &str,
    ipv6: bool,
    elev: &Elevation,
) -> Result<String, ()> {
    let name = checked_network_name(name)?;
    if !NETWORK_DRIVERS.contains(&driver) {
        return Err(());
    }
    let mut cmd = format!("docker network create --driver {driver}");
    if !subnet.trim().is_empty() {
        cmd.push_str(&format!(" --subnet {}", checked_subnet(subnet)?));
    }
    if !gateway.trim().is_empty() {
        let gateway = checked_gateway(gateway)?;
        // IPv4 网关必须落在子网内；IPv6 交给 docker 判。
        if !subnet.trim().is_empty() && !gateway.contains(':') && !subnet_contains(subnet, gateway) {
            return Err(());
        }
        cmd.push_str(&format!(" --gateway {gateway}"));
    }
    if ipv6 {
        cmd.push_str(" --ipv6");
    }
    match driver {
        "macvlan" | "ipvlan" => {
            cmd.push_str(&format!(" -o parent={}", checked_iface(parent)?));
        }
        _ => {
            if !parent.trim().is_empty() || !mode.trim().is_empty() {
                return Err(());
            }
        }
    }
    if driver == "ipvlan" {
        if !mode.trim().is_empty() {
            if !IPVLAN_MODES.contains(&mode) {
                return Err(());
            }
            cmd.push_str(&format!(" -o ipvlan_mode={mode}"));
        }
    } else if !mode.trim().is_empty() {
        return Err(());
    }
    Ok(wrap(elev, &format!("{cmd} -- {name}")))
}

/// 远端网卡列表：新增网络的「父接口」下拉候选。只用 `ls`，不依赖 iproute2。
pub(crate) fn host_netifs(elev: &Elevation) -> String {
    wrap(elev, "ls -1 /sys/class/net")
}

/// 严格 IPv4 CIDR：必须是网络地址、前缀 1–32；含 `:` 的仍走宽松校验（保留 IPv6 能力）。
fn checked_subnet(value: &str) -> Result<&str, ()> {
    let value = value.trim();
    if value.contains(':') {
        return checked_cidr(value);
    }
    let (addr, bits) = value.split_once('/').ok_or(())?;
    let ip: std::net::Ipv4Addr = addr.parse().map_err(|_| ())?;
    let prefix: u8 = bits.parse().map_err(|_| ())?;
    if prefix == 0 || prefix > 32 {
        return Err(());
    }
    let size = 1u64 << (32 - prefix);
    if u64::from(u32::from(ip)) % size != 0 {
        return Err(());
    }
    Ok(value)
}

/// 网关地址：IPv4 严格解析，IPv6 沿用宽松形状校验。
fn checked_gateway(value: &str) -> Result<&str, ()> {
    let value = value.trim();
    if value.contains(':') {
        return checked_ip(value);
    }
    let _: std::net::Ipv4Addr = value.parse().map_err(|_| ())?;
    Ok(value)
}

/// `addr` 是否落在 `subnet`（CIDR）内；任一侧解析失败一律 false。
pub(crate) fn subnet_contains(subnet: &str, addr: &str) -> bool {
    let (Some((net, bits)), Ok(addr)) = (
        subnet.trim().split_once('/'),
        addr.trim().parse::<std::net::Ipv4Addr>(),
    ) else {
        return false;
    };
    let (Ok(net), Ok(prefix)) = (net.parse::<std::net::Ipv4Addr>(), bits.parse::<u8>()) else {
        return false;
    };
    if prefix > 32 {
        return false;
    }
    let size = 1u64 << (32 - prefix);
    let base = u64::from(u32::from(net));
    let value = u64::from(u32::from(addr));
    value >= base && value < base + size
}

/// CIDR 形状校验（`addr/bits`）。真正的合法性由 docker 判定，这里只挡明显错误。
fn checked_cidr(value: &str) -> Result<&str, ()> {
    let value = value.trim();
    let (addr, bits) = value.split_once('/').ok_or(())?;
    if addr.is_empty() || bits.is_empty() {
        return Err(());
    }
    if !addr
        .bytes()
        .all(|b| b.is_ascii_hexdigit() || matches!(b, b'.' | b':'))
    {
        return Err(());
    }
    let bits: u8 = bits.parse().map_err(|_| ())?;
    if bits > 128 {
        return Err(());
    }
    Ok(value)
}

/// IPv4 / IPv6 地址形状校验，同上。
fn checked_ip(value: &str) -> Result<&str, ()> {
    let value = value.trim();
    if value.is_empty() {
        return Err(());
    }
    if !value
        .bytes()
        .all(|b| b.is_ascii_hexdigit() || matches!(b, b'.' | b':'))
    {
        return Err(());
    }
    Ok(value)
}

/// 镜像使用情况：运行中容器引用的镜像 ID，每行一个。
///
/// 只传入 `docker ps` 里 state 为 running 的容器（调用方过滤），stop 掉的容器不再
/// 算「使用中」。显式 id 列表，不依赖远端 shell 的变量展开，也没有 `$(...)` / `;`，
/// 四档提权都直接可用。
pub(crate) fn image_usage(ids: &[String], elev: &Elevation) -> Option<String> {
    let ids = checked_ids(ids)?;
    Some(wrap(
        elev,
        &format!("docker inspect --format '{{{{.Image}}}}' {ids}"),
    ))
}

/// 容器所属网络：`name|network-mode|net1,net2,`，每行一个容器。
///
/// 显式传入容器 id 列表（来自 `docker ps --all`），不依赖远端 shell 的变量展开；
/// 从容器侧汇总，停掉的容器也算在内（停止后 `network inspect` 里没有 endpoint）。
pub(crate) fn container_networks(ids: &[String], elev: &Elevation) -> Option<String> {
    let ids = checked_ids(ids)?;
    Some(wrap(
        elev,
        &format!(
            "docker inspect --format '{{{{.Name}}}}|{{{{.HostConfig.NetworkMode}}}}|{{{{range $k,$v := .NetworkSettings.Networks}}}}{{{{$k}}}},{{{{end}}}}' {ids}"
        ),
    ))
}

/// 逐条校验容器 id 并拼成一行参数；空列表、任一非法或超过上限都整条放弃。
///
/// 上限按命令行长度兜底：2000 个 12 位 id 约 26KB，远低于 `ARG_MAX`。
fn checked_ids(ids: &[String]) -> Option<String> {
    const MAX_IDS: usize = 2000;
    if ids.is_empty() || ids.len() > MAX_IDS {
        return None;
    }
    let mut out = String::new();
    for id in ids {
        let id = checked_id(id).ok()?;
        if !out.is_empty() {
            out.push(' ');
        }
        out.push_str(id);
    }
    Some(out)
}

pub(crate) fn start(id: &str, elev: &Elevation) -> Result<String, ()> {
    with_id("start", id, "", elev)
}

pub(crate) fn stop(id: &str, elev: &Elevation) -> Result<String, ()> {
    with_id("stop", id, "-t 5 ", elev)
}

pub(crate) fn restart(id: &str, elev: &Elevation) -> Result<String, ()> {
    with_id("restart", id, "", elev)
}

pub(crate) fn remove(id: &str, force: bool, elev: &Elevation) -> Result<String, ()> {
    with_id("rm", id, if force { "-f " } else { "" }, elev)
}

/// 删除：运行中先 `stop -t 5`，再 `rm`；stop 失败不阻断 rm（已停止时 stop 会报错）。
/// 两段都要带同一套提权前缀。
pub(crate) fn remove_sequence(id: &str, elev: &Elevation) -> Result<String, ()> {
    let id = checked_id(id)?;
    let stop = wrap(
        elev,
        &format!("docker stop -t 5 -- {id} >/dev/null 2>&1 || true"),
    );
    let rm = wrap(elev, &format!("docker rm -- {id}"));
    Ok(format!("{stop}; {rm}"))
}

pub(crate) fn logs(id: &str, tail: u32, timestamps: bool, elev: &Elevation) -> Result<String, ()> {
    let id = checked_id(id)?;
    let tail = tail.clamp(1, 2000);
    let ts = if timestamps { "--timestamps " } else { "" };
    Ok(wrap(
        elev,
        &format!("docker logs --tail {tail} {ts}-- {id}"),
    ))
}

pub(crate) fn exec_shell(id: &str, elev: &Elevation) -> Result<String, ()> {
    let id = checked_id(id)?;
    Ok(wrap(elev, &format!("docker exec -it -- {id} sh")))
}

/// 远端 Docker Hub 搜索：走 daemon 的 registry 配置 / 加速源。
pub(crate) fn search_images(term: &str, limit: u32, elev: &Elevation) -> Result<String, ()> {
    let term = checked_search(term)?;
    let limit = limit.clamp(1, 100);
    Ok(wrap(
        elev,
        &format!("docker search --limit {limit} --format '{{{{json .}}}}' {term}"),
    ))
}

fn checked_search(term: &str) -> Result<&str, ()> {
    let term = term.trim();
    if term.is_empty() || term.len() > 100 {
        return Err(());
    }
    if !term
        .bytes()
        .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'.' | b'-' | b'/' | b':'))
    {
        return Err(());
    }
    Ok(term)
}

/// Docker 服务端版本；daemon 未启动 / 无权限时输出为空，调用方按「未知」处理。
/// 单独一条命令是因为 `probe()` 不带提权，仅 sudo 可用的主机会永远取不到版本。
pub(crate) fn version(elev: &Elevation) -> String {
    wrap(elev, "docker version --format '{{.Server.Version}}'")
}

/// 一次探测：服务状态 / 开机自启 / 能否直连 docker / 是否有免密 sudo。
///
/// 全部用标记行走，解析不依赖行序；`docker ps` 只用于判断直连能力，daemon
/// 未运行时它也会失败，但错误分类仍以真实命令的 stderr 为准。
pub(crate) fn probe() -> String {
    format!(
        "{PATH_PREFIX}\
         echo RUDDER_ACTIVE=$(systemctl is-active docker 2>/dev/null || true); \
         echo RUDDER_ENABLED=$(systemctl is-enabled docker 2>/dev/null || true); \
         docker ps >/dev/null 2>&1 && echo RUDDER_DIRECT=1 || echo RUDDER_DIRECT=0; \
         sudo -n true >/dev/null 2>&1 && echo RUDDER_SUDO=1 || echo RUDDER_SUDO=0"
    )
}

#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub(crate) struct Probe {
    pub service_up: Option<bool>,
    pub service_enabled: Option<bool>,
    pub direct: Option<bool>,
    pub sudo_nopass: Option<bool>,
}

impl Probe {
    pub(crate) fn is_empty(self) -> bool {
        self.service_up.is_none()
            && self.service_enabled.is_none()
            && self.direct.is_none()
            && self.sudo_nopass.is_none()
    }
}

/// 解析 [`probe`] 的输出；未知 / 缺行的字段留 `None`。
pub(crate) fn parse_probe(text: &str) -> Probe {
    let mut probe = Probe::default();
    for line in text.lines() {
        let line = line.trim();
        if let Some(value) = line.strip_prefix("RUDDER_ACTIVE=") {
            probe.service_up = match value {
                "active" => Some(true),
                "inactive" | "failed" => Some(false),
                _ => None,
            };
        } else if let Some(value) = line.strip_prefix("RUDDER_ENABLED=") {
            probe.service_enabled = match value {
                "enabled" => Some(true),
                "disabled" => Some(false),
                _ => None,
            };
        } else if let Some(value) = line.strip_prefix("RUDDER_DIRECT=") {
            probe.direct = match value {
                "1" => Some(true),
                "0" => Some(false),
                _ => None,
            };
        } else if let Some(value) = line.strip_prefix("RUDDER_SUDO=") {
            probe.sudo_nopass = match value {
                "1" => Some(true),
                "0" => Some(false),
                _ => None,
            };
        }
    }
    probe
}

/// 启停 Docker 服务。
pub(crate) fn service_start(elev: &Elevation) -> String {
    wrap(elev, "systemctl start docker")
}

pub(crate) fn service_stop(elev: &Elevation) -> String {
    wrap(elev, "systemctl stop docker")
}

fn with_id(subcommand: &str, id: &str, tail: &str, elev: &Elevation) -> Result<String, ()> {
    let id = checked_id(id)?;
    let tail = tail.trim();
    let argv = if tail.is_empty() {
        format!("docker {subcommand} -- {id}")
    } else {
        format!("docker {subcommand} {tail} -- {id}")
    };
    Ok(wrap(elev, &argv))
}

fn checked_id(id: &str) -> Result<&str, ()> {
    let id = id.trim();
    if id.is_empty()
        || id.len() > CONTAINER_ID_MAX
        || !id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'.' | b'-'))
    {
        return Err(());
    }
    Ok(id)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn direct() -> Elevation {
        Elevation::direct()
    }

    #[test]
    fn ps_always_has_path_and_json_format() {
        let cmd = ps(true, &direct());
        assert!(cmd.starts_with(PATH_PREFIX));
        assert!(cmd.contains("docker ps --all --format '{{json .}}'"));
        assert!(ps(false, &direct()).contains("docker ps --format"));
    }

    #[test]
    fn compose_actions_run_under_the_project_name() {
        let elev = direct();
        let files = "/opt/web/docker-compose.yml";
        // 项目级命令都带 `-f` 与 `--project-directory`：只给 `-p` 时 compose v2 会
        // 因为「当前目录没有配置文件」直接报错。
        let start = compose_start("web", files, &elev).unwrap();
        assert!(start.contains("--project-directory '/opt/web'"));
        assert!(start.contains("-f '/opt/web/docker-compose.yml'"));
        assert!(start.ends_with("docker compose -p web --project-directory '/opt/web' -f '/opt/web/docker-compose.yml' start"));
        assert!(compose_stop("web", files, &elev).unwrap().ends_with(" stop -t 5"));
        assert!(compose_restart("web", files, &elev).unwrap().ends_with(" restart -t 5"));
        // 默认不删卷。
        let down = compose_down("web", files, &elev).unwrap();
        assert!(down.ends_with(" down"));
        assert!(!down.contains("--volumes"));
        assert!(compose_logs("web", files, 200, &elev)
            .unwrap()
            .ends_with(" logs --tail 200 --no-color"));
        assert!(compose_ps("web", files, &elev)
            .unwrap()
            .ends_with(" ps --format json"));

        // 多文件配置逐个 `-f`；路径带空格时整段单引号。
        let up = compose_up("web", "/opt/a/docker-compose.yml,/opt/b c/compose.yaml", &elev).unwrap();
        // 显式项目目录取第一个配置文件的父目录，避免 cwd 落在 `/`。
        assert!(up.contains("--project-directory '/opt/a'"));
        assert!(up.contains("-f '/opt/a/docker-compose.yml' -f '/opt/b c/compose.yaml' up -d"));
        assert!(compose_up("web", "", &elev).unwrap().ends_with("docker compose -p web up -d"));

        // 名称与路径白名单。
        assert!(compose_start("Web", files, &elev).is_err());
        assert!(compose_start("-rf", files, &elev).is_err());
        assert!(compose_start("", files, &elev).is_err());
        assert!(compose_up("web", "/opt/a\nb.yml", &elev).is_err());
        assert!(compose_start("ok", files, &Elevation::su("root"))
            .unwrap()
            .starts_with("LC_ALL=C su -"));

        // 删除项目后清配置文件：只删列出的文件，不动目录。
        let rm = compose_remove_files("/opt/web/docker-compose.yml,/opt/web/override.yml", &elev)
            .unwrap();
        assert!(rm.contains("rm -f '/opt/web/docker-compose.yml' '/opt/web/override.yml'"));
        assert!(compose_remove_files("", &elev).is_err());
        assert!(compose_remove_files("relative.yml", &elev).is_err());

        // 写文件：每条都是单命令（rm / mkdir / cat / mv），sudo 才会各自提权。
        let cmds = compose_write_commands(
            "/opt/web",
            "services://n  app://n    image: nginx:alpine\n",
            &elev,
        )
        .unwrap();
        assert_eq!(cmds.len(), 4);
        assert!(cmds[0].ends_with("rm -f /opt/web/.docker-compose.yml.rudder-tmp"));
        assert!(cmds[1].ends_with("mkdir -p /opt/web"));
        assert!(cmds[2].contains("cat >> /opt/web/.docker-compose.yml.rudder-tmp <<'RUDDER_EOF'"));
        assert!(cmds[2].contains("image: nginx:alpine"));
        assert!(cmds[3].ends_with(
            "mv -f /opt/web/.docker-compose.yml.rudder-tmp /opt/web/docker-compose.yml"
        ));
        assert!(cmds.iter().all(|c| !c.contains(" && ")));

        // 1MB 上限：超限拒绝；800KB 自动分块（单块 <=32KB，绕开 argv 128KB 限制）。
        assert!(compose_write_commands("/opt/web", &"a: b\n".repeat(300_000), &elev).is_err());
        let cmds = compose_write_commands("/opt/web", &"a: b\n".repeat(160_000), &elev).unwrap();
        assert!(cmds.len() > 20);
        assert!(cmds.iter().all(|c| c.len() < 40 * 1024));

        // 正文含独占一行的分隔符时换后缀；行内含分隔符不算冲突。
        let cmds = compose_write_commands("/opt/web", "a: b\nRUDDER_EOF\nc: d\n", &elev).unwrap();
        assert!(cmds.iter().any(|c| c.contains("<<'RUDDER_EOF_1'")));
        let cmds = compose_write_commands("/opt/web", "a: RUDDER_EOF\n", &elev).unwrap();
        assert!(cmds.iter().any(|c| c.contains("<<'RUDDER_EOF'")));

        // 空内容 / 相对路径 / 非法字符 / 超长单行（硬切会改坏 YAML，直接拒绝）。
        assert!(compose_write_commands("/opt/web", "   ", &elev).is_err());
        assert!(compose_write_commands("opt/web", "a: b", &elev).is_err());
        assert!(compose_write_commands("/opt/we b", "a: b", &elev).is_err());
        assert!(compose_write_commands(
            "/opt/web",
            &format!("a: {}\n", "x".repeat(40_000)),
            &elev
        )
        .is_err());

        // 读配置文件：绝对路径 + 单引号包裹；相对路径 / 换行 / 引号一律拒绝。
        let cmd = compose_read_file("/opt/web/docker-compose.yml", &elev).unwrap();
        assert!(cmd.ends_with("cat '/opt/web/docker-compose.yml'"));
        assert!(compose_read_file("/opt/a b/compose.yaml", &elev)
            .unwrap()
            .contains("cat '/opt/a b/compose.yaml'"));
        assert!(compose_read_file("docker-compose.yml", &elev).is_err());
        assert!(compose_read_file("/opt/a\nb.yml", &elev).is_err());
        assert!(compose_read_file("/opt/a'b.yml", &elev).is_err());
    }

    #[test]
    fn list_commands_keep_json_format_and_elevation() {
        let elev = direct();
        assert!(compose_ls(true, &elev).contains("docker compose ls --all --format json"));
        assert!(compose_ls(false, &elev).contains("docker compose ls --format json"));
        assert!(!compose_ls(true, &elev).contains("{{json"));
        assert!(images(&elev).contains("docker images --format '{{json .}}'"));
        assert!(network_ls(&elev).contains("docker network ls --format '{{json .}}'"));
        let ids = vec!["web".to_string(), "9f2c".to_string()];
        let usage = image_usage(&ids, &elev).unwrap();
        assert!(usage.contains("docker inspect --format '{{.Image}}'"));
        assert!(usage.ends_with(" web 9f2c"));
        let nets = container_networks(&ids, &elev).unwrap();
        assert!(nets.contains("docker inspect --format '{{.Name}}|{{.HostConfig.NetworkMode}}"));
        assert!(nets.contains(".NetworkSettings.Networks}}"));
        assert!(nets.ends_with(" web 9f2c"));
        // 显式 id 列表：提权前缀之后是一条完整的 docker 命令，没有命令替换 / 条件。
        for cmd in [&usage, &nets] {
            let argv = cmd.trim_start_matches(PATH_PREFIX);
            assert!(argv.starts_with("docker inspect"));
            assert!(!argv.contains("$("));
            assert!(!argv.contains(';'));
            assert!(!argv.contains(" if "));
        }
        assert!(image_usage(&[], &elev).is_none());
        assert!(container_networks(&[], &elev).is_none());
        assert!(image_usage(&["bad id".to_string()], &elev).is_none());
        assert!(container_networks(&["bad id".to_string()], &elev).is_none());

        let sudo = Elevation::sudo_nopass("");
        assert!(images(&sudo).starts_with("PATH="));
        assert!(images(&sudo).contains("sudo -n env PATH=\"$PATH\" docker images"));

        // 单条命令，提权前缀直接接 docker；容器 inspect 也一样。
        assert!(image_usage(&ids, &sudo).unwrap().contains(" env PATH=\"$PATH\" docker inspect"));
        assert!(container_networks(&ids, &sudo).unwrap().contains(" env PATH=\"$PATH\" docker inspect"));

        // su 模式整段进 `su -c`，内层仍是单条 docker 命令。
        let su = Elevation::su("");
        assert!(image_usage(&ids, &su).unwrap().contains("su - root -c"));
        assert!(image_usage(&ids, &su).unwrap().contains("docker inspect --format"));
        assert!(!image_usage(&ids, &su).unwrap().contains("sh -c"));
    }

    #[test]
    fn sudo_nopass_prefix_wraps_every_docker_call() {
        let elev = Elevation::sudo_nopass("");
        let cmd = ps(true, &elev);
        assert!(cmd.contains("sudo -n env PATH=\"$PATH\" docker ps --all"));
        let seq = remove_sequence("web", &elev).unwrap();
        assert_eq!(seq.matches("sudo -n env PATH=\"$PATH\" docker").count(), 2);
        assert!(seq.contains("docker rm -- web"));
    }

    #[test]
    fn sudo_password_and_target_user() {
        let elev = Elevation::sudo_password("deploy");
        let cmd = ps(false, &elev);
        assert!(cmd.contains("LC_ALL=C sudo -S -p 'Password:' -u deploy env PATH=\"$PATH\""));
        // root 是默认目标，不写 -u。
        let elev = Elevation::sudo_password("root");
        assert!(!ps(false, &elev).contains(" -u "));
    }

    #[test]
    fn su_mode_quotes_inner_command() {
        let elev = Elevation::su("root");
        let cmd = ps(true, &elev);
        assert!(cmd.starts_with("LC_ALL=C su - root -c '"));
        // 内层 json 格式里的单引号必须被转义，否则会截断 su -c 的参数。
        assert!(cmd.contains(r"'\''{{json .}}'\''"));
    }

    #[test]
    fn account_names_are_sanitized() {
        let elev = Elevation::sudo_password("bad; rm -rf /");
        assert!(ps(false, &elev).contains(" -u root "));
        let elev = Elevation::su("");
        assert!(ps(false, &elev).starts_with("LC_ALL=C su - root -c "));
    }

    #[test]
    fn actions_quote_and_validate_container_ids() {
        assert!(start("web_1", &direct())
            .unwrap()
            .ends_with("docker start -- web_1"));
        assert!(stop("9f2c", &direct())
            .unwrap()
            .contains("docker stop -t 5 -- 9f2c"));
        assert!(restart("web-1", &direct())
            .unwrap()
            .contains("restart -- web-1"));
        assert!(remove("web", true, &direct())
            .unwrap()
            .contains("docker rm -f -- web"));
        assert!(start("a b; rm -rf /", &direct()).is_err());
        assert!(start("", &direct()).is_err());
        assert!(start(&"x".repeat(CONTAINER_ID_MAX + 1), &direct()).is_err());
    }

    #[test]
    fn logs_clamps_tail_and_quotes_id() {
        let cmd = logs("web", 9999, true, &direct()).unwrap();
        assert!(cmd.contains("--tail 2000 --timestamps -- web"));
        let cmd = logs("web", 0, false, &direct()).unwrap();
        assert!(cmd.contains("--tail 1 "));
        assert!(logs("bad name", 10, false, &direct()).is_err());
    }

    #[test]
    fn exec_uses_interactive_shell() {
        let cmd = exec_shell("web", &direct()).unwrap();
        assert!(cmd.contains("docker exec -it -- web sh"));
        assert!(exec_shell("web", &Elevation::sudo_nopass(""))
            .unwrap()
            .contains("sudo -n env PATH=\"$PATH\" docker exec -it"));
    }

    #[test]
    fn service_commands_follow_the_elevation() {
        assert!(service_start(&Elevation::sudo_nopass(""))
            .contains("sudo -n env PATH=\"$PATH\" systemctl start docker"));
        assert!(service_start(&direct()).ends_with("systemctl start docker"));
        assert!(service_stop(&Elevation::sudo_nopass(""))
            .contains("sudo -n env PATH=\"$PATH\" systemctl stop docker"));
        assert!(service_stop(&direct()).ends_with("systemctl stop docker"));
        assert!(!probe().contains("sudo -S"));
    }

    #[test]
    fn network_commands_validate_and_quote() {
        let elev = direct();

        assert!(network_rm("web", &elev)
            .unwrap()
            .ends_with("docker network rm -- web"));
        // 内置网络在控制层拦截，命令层只做名称校验。
        assert!(network_rm("bridge", &elev).is_ok());
        assert!(network_rm("bad name", &elev).is_err());

        let cmd = network_create(
            "mynet",
            "bridge",
            "",
            "",
            "172.18.0.0/16",
            "172.18.0.1",
            false,
            &elev,
        )
        .unwrap();
        assert!(cmd.ends_with(
            "docker network create --driver bridge --subnet 172.18.0.0/16 --gateway 172.18.0.1 -- mynet"
        ));
        assert!(!cmd.contains("--ipv6"));
        // 分配池固定为整个子网，不再下发 --ip-range。
        assert!(!cmd.contains("--ip-range"));

        let cmd = network_create("mac", "macvlan", "eth0.50", "", "", "", true, &elev).unwrap();
        assert!(cmd.contains("-o parent=eth0.50"));
        assert!(cmd.contains("--ipv6"));
        assert!(!cmd.contains("ipvlan_mode"));

        let cmd = network_create(
            "ipnet", "ipvlan", "eth0", "l3", "10.0.0.0/24", "", false, &elev,
        )
        .unwrap();
        assert!(cmd.contains("-o parent=eth0"));
        assert!(cmd.contains("-o ipvlan_mode=l3"));
        assert!(cmd.ends_with("-- ipnet"));

        // 驱动与附加参数不匹配时直接拒绝，避免拼出 docker 不认识的参数。
        assert!(network_create("b", "bridge", "eth0", "", "", "", false, &elev).is_err());
        assert!(network_create("b", "bridge", "", "l2", "", "", false, &elev).is_err());
        assert!(network_create("m", "macvlan", "eth0", "l2", "", "", false, &elev).is_err());
        // 非法驱动 / 名称 / 网卡 / 子网（缺前缀、主机位非 0）/ 网关在子网外。
        assert!(network_create("x", "host", "", "", "", "", false, &elev).is_err());
        assert!(network_create("a", "bridge", "", "", "", "", false, &elev).is_err());
        assert!(network_create("m", "macvlan", "eth 0", "", "", "", false, &elev).is_err());
        assert!(network_create("m", "bridge", "", "", "10.0.0.0", "", false, &elev).is_err());
        assert!(network_create("m", "bridge", "", "", "10.0.0.5/24", "", false, &elev).is_err());
        assert!(network_create("m", "bridge", "", "", "10.0.0.0/24", "10.0.1.1", false, &elev).is_err());

        // su 档整段被单引号包住，名称里的字符不会破坏外层。
        let su = Elevation::su("root");
        let cmd = network_create("my-net", "bridge", "", "", "", "", false, &su).unwrap();
        assert!(cmd.contains("su - root -c '") && cmd.contains("docker network create"));
    }

    #[test]
    fn network_inspect_lists_names() {
        let cmd = network_inspect(&["bridge".to_string(), "web".to_string()], &direct()).unwrap();
        assert!(cmd.contains("docker network inspect --format"));
        assert!(cmd.contains("{{range .IPAM.Config}}"));
        assert!(cmd.ends_with(" bridge web"));
        assert!(network_inspect(&[], &direct()).is_none());
        assert!(network_inspect(&["bad name".to_string()], &direct()).is_none());
    }

    #[test]
    fn netifs_reads_sysfs() {
        assert!(host_netifs(&direct()).ends_with("ls -1 /sys/class/net"));
    }

    #[test]
    fn probe_emits_all_four_markers() {
        let cmd = probe();
        assert!(cmd.contains("echo RUDDER_ACTIVE=$("));
        assert!(cmd.contains("echo RUDDER_ENABLED=$("));
        assert!(cmd.contains("echo RUDDER_DIRECT=1"));
        assert!(cmd.contains("echo RUDDER_SUDO=1"));
    }

    #[test]
    fn probe_parser_is_order_tolerant() {
        let text = "RUDDER_SUDO=0\nnoise line\nRUDDER_DIRECT=1\nRUDDER_ACTIVE=active\nRUDDER_ENABLED=disabled\n";
        let probe = parse_probe(text);
        assert_eq!(probe.sudo_nopass, Some(false));
        assert_eq!(probe.direct, Some(true));
        assert_eq!(probe.service_up, Some(true));
        assert_eq!(probe.service_enabled, Some(false));
    }

    #[test]
    fn probe_parser_leaves_unknown_values_none() {
        let probe = parse_probe("RUDDER_ACTIVE=activating\nRUDDER_DIRECT=\n");
        assert_eq!(probe.service_up, None);
        assert_eq!(probe.direct, None);
        assert!(probe.is_empty());
    }

    #[test]
    fn image_commands_quote_and_validate() {
        let elev = direct();

        // pull：合法引用原样下发，非法值（含空格 / 引号 / 开头是 `-`）直接拒绝。
        assert!(image_pull("nginx", &elev)
            .unwrap()
            .ends_with("docker pull -- nginx"));
        assert!(image_pull("registry:5000/team/app:1.2-amd64", &elev)
            .unwrap()
            .ends_with("docker pull -- registry:5000/team/app:1.2-amd64"));
        assert!(image_pull("alpine@sha256:abcdef", &elev).is_ok());
        assert!(image_pull("-rf /", &elev).is_err());
        assert!(image_pull("nginx; rm -rf /", &elev).is_err());
        assert!(image_pull("nginx:latest\nrm", &elev).is_err());
        assert!(image_pull("nginx@", &elev).is_err());
        assert!(image_pull("", &elev).is_err());
        assert!(checked_image_ref(&"a".repeat(256)).is_err());

        // login：口令不在命令行里（只走 stdin），用户名走白名单。
        let cmd = image_login("registry.example.com:5000", "deploy", &elev).unwrap();
        assert!(cmd.ends_with(
            "docker login registry.example.com:5000 -u deploy --password-stdin"
        ));
        assert!(!cmd.contains("password="));
        // 空 registry = Docker Hub 默认，不写 server 参数。
        assert!(image_login("", "", &elev)
            .unwrap()
            .ends_with("docker login --password-stdin"));
        // 用户名含 shell 元字符时退回 root，绝不出现在命令里。
        assert!(!image_login("", "bad; rm -rf /", &elev)
            .unwrap()
            .contains("bad;"));
        assert!(image_login("https://index.docker.io/v1/", "", &elev).is_err());
        assert!(image_login("host:port", "", &elev).is_err());

        assert!(image_logout("registry.example.com", &elev)
            .unwrap()
            .ends_with("docker logout registry.example.com"));
        assert!(image_logout("", &elev).unwrap().ends_with("docker logout"));

        // save / load：id 与绝对路径都过白名单。
        // 按引用保存（带 RepoTags），而不是按 ID —— 否则再 load 回来就是 <none>。
        assert!(image_save("nginx:latest", "/tmp/rudder-image-1.tar", &elev)
            .unwrap()
            .ends_with("docker save -o /tmp/rudder-image-1.tar -- nginx:latest"));
        assert!(image_save("9f2c", "/tmp/rudder-image-1.tar", &elev)
            .unwrap()
            .ends_with("docker save -o /tmp/rudder-image-1.tar -- 9f2c"));
        // 多标签：一条 save 带全部引用。
        assert_eq!(
            image_save_many(
                &["nginx:latest".to_string(), "nginx:1.25".to_string()],
                "/tmp/a.tar",
                &elev
            )
            .unwrap(),
            format!(
                "{PATH_PREFIX}docker save -o /tmp/a.tar -- nginx:latest nginx:1.25"
            )
        );
        assert!(image_save_many(&[], "/tmp/a.tar", &elev).is_err());
        assert!(image_inspect("nginx:latest", &elev)
            .unwrap()
            .ends_with("docker image inspect -- nginx:latest"));
        assert!(container_inspect("9f2c", &elev)
            .unwrap()
            .ends_with("docker inspect --type container -- 9f2c"));
        assert!(container_inspect("bad id", &elev).is_err());
        assert!(container_export("9f2c", "/tmp/c.tar", &elev)
            .unwrap()
            .ends_with("docker export -o /tmp/c.tar -- 9f2c"));
        // 相对路径不允许（会被 docker 解释成容器内路径）。
        assert!(container_export("9f2c", "c.tar", &elev).is_err());
        assert!(image_load("/tmp/rudder-image-1.tar", &elev)
            .unwrap()
            .ends_with("docker load -i /tmp/rudder-image-1.tar"));
        assert!(image_save("9f2c", "relative.tar", &elev).is_err());
        assert!(image_save("9f2c", "/tmp/a b.tar", &elev).is_err());
        assert!(image_load("/tmp/a'b.tar", &elev).is_err());
        assert!(image_load("/tmp/", &elev).is_err());

        assert!(image_tag("sha256:9f2c", "app:latest", &elev)
            .unwrap()
            .ends_with("docker tag sha256:9f2c app:latest"));
        assert!(image_tag("9f2c", "bad name", &elev).is_err());

        assert!(image_rm("9f2c", false, &elev)
            .unwrap()
            .ends_with("docker rmi -- 9f2c"));
        assert!(image_rm("9f2c", true, &elev)
            .unwrap()
            .ends_with("docker rmi -f -- 9f2c"));
        assert!(image_rm("bad id", false, &elev).is_err());

        assert!(image_prune_all(&elev)
            .ends_with("docker image prune -a -f"));
        assert!(remove_remote_file("/tmp/rudder-image-1.tar", &elev)
            .unwrap()
            .ends_with("rm -f /tmp/rudder-image-1.tar"));

        // 四档提权都套同一层外壳。
        let sudo = Elevation::sudo_nopass("");
        assert!(image_pull("nginx", &sudo)
            .unwrap()
            .contains("sudo -n env PATH=\"$PATH\" docker pull"));
        assert!(image_prune_all(&Elevation::su("root"))
            .contains("su - root -c '"));
    }

    #[test]
    fn container_create_builds_a_quoted_command() {
        let elev = direct();
        let spec = ContainerSpec {
            image: "nginx:latest".into(),
            name: "web".into(),
            ..Default::default()
        };
        assert_eq!(
            container_create(&spec, &elev).unwrap(),
            format!("{PATH_PREFIX}docker create --name web -- nginx:latest")
        );

        let full = ContainerSpec {
            image: "alpine:3.22".into(),
            name: "app-1".into(),
            restart_unless_stopped: true,
            cpu_shares: 512,
            memory: "512m".into(),
            ports: vec![
                PortMap { host: "8080".into(), container: "80".into(), proto: "tcp".into() },
                // 宿主端口留空 = docker 随机分配。
                PortMap { host: String::new(), container: "53".into(), proto: "udp".into() },
            ],
            network_mode: "custom".into(),
            networks: vec!["bridge".into()],
            ipv4: "172.17.0.9".into(),
            volumes: vec![VolumeMap {
                source: "/mnt/data".into(),
                target: "/data".into(),
                read_only: true,
            }],
            env: vec![("TZ".into(), "Asia/Shanghai".into())],
            privileged: false,
            cap_add: vec!["NET_ADMIN".into()],
            cap_drop: Vec::new(),
            entrypoint: "/bin/sh".into(),
            command: vec!["-c".into(), "echo hi".into()],
        };
        let cmd = container_create(&full, &elev).unwrap();
        for expected in [
            "--name app-1",
            "--restart unless-stopped",
            "--cpu-shares 512",
            "--memory 512m",
            "-p 8080:80/tcp",
            "-p 53/udp",
            "--network bridge",
            "--ip 172.17.0.9",
            "-v '/mnt/data:/data:ro'",
            "-e 'TZ=Asia/Shanghai'",
            "--cap-add NET_ADMIN",
            "--entrypoint '/bin/sh'",
            "-- alpine:3.22 '-c' 'echo hi'",
        ] {
            assert!(cmd.contains(expected), "missing {expected} in {cmd}");
        }

        // host / none 模式不传 --network 名字。
        let host = ContainerSpec {
            image: "alpine".into(),
            name: "h".into(),
            network_mode: "host".into(),
            ..Default::default()
        };
        assert!(container_create(&host, &elev).unwrap().contains("--network host"));

        // 白名单：名字、端口、内存、环境变量键、IPv4、capability。
        let bad = |spec: ContainerSpec| container_create(&spec, &elev).is_err();
        assert!(bad(ContainerSpec { image: "alpine".into(), name: "-x".into(), ..Default::default() }));
        assert!(bad(ContainerSpec { image: "alpine".into(), name: "ok".into(), memory: "1x".into(), ..Default::default() }));
        assert!(bad(ContainerSpec { image: "alpine".into(), name: "ok".into(), memory: "1m".into(), ..Default::default() }));
        assert!(bad(ContainerSpec {
            image: "alpine".into(),
            name: "ok".into(),
            ports: vec![PortMap { host: String::new(), container: "0".into(), proto: String::new() }],
            ..Default::default()
        }));
        assert!(bad(ContainerSpec {
            image: "alpine".into(),
            name: "ok".into(),
            env: vec![("1BAD".into(), "x".into())],
            ..Default::default()
        }));
        assert!(bad(ContainerSpec {
            image: "alpine".into(),
            name: "ok".into(),
            networks: vec!["a".into(), "b".into()],
            ipv4: "172.17.0.9".into(),
            ..Default::default()
        }));
        assert!(bad(ContainerSpec {
            image: "alpine".into(),
            name: "ok".into(),
            cap_add: vec!["net_admin".into()],
            ..Default::default()
        }));
        assert!(bad(ContainerSpec {
            image: "alpine".into(),
            name: "ok".into(),
            volumes: vec![VolumeMap { source: "rel".into(), target: "data".into(), read_only: false }],
            ..Default::default()
        }));
    }

    #[test]
    fn image_refs_are_normalized_from_names_and_hub_urls() {
        let norm = |input: &str| normalize_image_ref(input);
        assert_eq!(norm("nginx").unwrap().0, "nginx:latest");
        assert!(norm("nginx").unwrap().1.is_empty());
        assert_eq!(norm("redis:7").unwrap().0, "redis:7");
        assert_eq!(norm("bitnami/redis:7.2").unwrap().0, "bitnami/redis:7.2");
        // registry 带端口：`:` 在 `/` 之前，不是 tag。
        let (reference, registry) = norm("registry:5000/team/app").unwrap();
        assert_eq!(reference, "registry:5000/team/app:latest");
        assert_eq!(registry, "registry:5000");
        assert_eq!(norm("ghcr.io/a/b").unwrap().1, "ghcr.io");
        // 摘要不补 tag。
        assert_eq!(
            norm("alpine@sha256:abcdef").unwrap().0,
            "alpine@sha256:abcdef"
        );
        // Hub 页面 URL。
        assert_eq!(norm("https://hub.docker.com/r/library/nginx").unwrap().0, "library/nginx:latest");
        assert_eq!(norm("https://hub.docker.com/_/nginx/").unwrap().0, "nginx:latest");
        assert_eq!(
            norm("https://hub.docker.com/r/bitnami/redis/tags?page=1&name=7.2").unwrap().0,
            "bitnami/redis:7.2"
        );
        // 其它站点 / 非法输入一律拒绝。
        assert!(norm("https://gitee.com/x/y").is_none());
        assert!(norm("  ").is_none());
        assert!(norm("bad name").is_none());
        assert!(norm("-rf").is_none());
    }
}
