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

/// Docker Compose 项目列表（compose v2 插件）。
///
/// `ls` 的 `--format` 只接受 `table | json`，不认 Go 模板：传 `{{json .}}` 会落进
/// legacy 分支，把多个项目拼成一行且不带换行，逐行解析永远拿到 0 条。
pub(crate) fn compose_ls(all: bool, elev: &Elevation) -> String {
    let all = if all { " --all" } else { "" };
    wrap(elev, &format!("docker compose ls{all} --format json"))
}

/// 本地镜像列表。
pub(crate) fn images(elev: &Elevation) -> String {
    wrap(elev, "docker images --format '{{json .}}'")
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
    range_start: &str,
    range_end: &str,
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
    if !range_start.trim().is_empty() || !range_end.trim().is_empty() {
        // docker 要求 --ip-range 必须与 --subnet 同时出现，且只收 CIDR。
        if subnet.trim().is_empty() {
            return Err(());
        }
        let cidr = ipv4_range_to_cidr(range_start, range_end)?;
        let net = cidr.split_once('/').map_or("", |(addr, _)| addr);
        // 池是连续块，两端都在子网内即整块在内。
        if !subnet_contains(subnet, net) || !subnet_contains(subnet, range_end) {
            return Err(());
        }
        cmd.push_str(&format!(" --ip-range {cidr}"));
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

/// 「起始 IP + 结束 IP」合成 `--ip-range` 需要的 CIDR。
///
/// Docker 的 IP 池只接受 CIDR，且必须恰好是一个按块大小对齐的 2 的幂块
/// （`.0`–`.255` → `/24`）。随便给两个地址 docker 会拒绝或按整段分配。
pub(crate) fn ipv4_range_to_cidr(start: &str, end: &str) -> Result<String, ()> {
    let start: std::net::Ipv4Addr = start.trim().parse().map_err(|_| ())?;
    let end: std::net::Ipv4Addr = end.trim().parse().map_err(|_| ())?;
    let (s, e) = (u32::from(start), u32::from(end));
    if e < s {
        return Err(());
    }
    // u64：0.0.0.0–255.255.255.255 时 count = 2^32，u32 会溢出。
    let count = u64::from(e - s) + 1;
    if !count.is_power_of_two() || u64::from(s) % count != 0 {
        return Err(());
    }
    let prefix = 32 - count.trailing_zeros() as u8;
    Ok(format!("{}/{}", std::net::Ipv4Addr::from(s), prefix))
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
            "",
            "",
            false,
            &elev,
        )
        .unwrap();
        assert!(cmd.ends_with(
            "docker network create --driver bridge --subnet 172.18.0.0/16 --gateway 172.18.0.1 -- mynet"
        ));
        assert!(!cmd.contains("--ipv6"));

        // 起止 IP 合成 CIDR：.0–.255 → /24，.128–.255 → /25。
        let cmd = network_create(
            "pool", "bridge", "", "", "10.0.0.0/24", "", "10.0.0.0", "10.0.0.255", false, &elev,
        )
        .unwrap();
        assert!(cmd.contains("--ip-range 10.0.0.0/24"));

        let cmd = network_create(
            "half", "bridge", "", "", "10.0.0.0/24", "", "10.0.0.128", "10.0.0.255", false, &elev,
        )
        .unwrap();
        assert!(cmd.contains("--ip-range 10.0.0.128/25"));

        let cmd = network_create("mac", "macvlan", "eth0.50", "", "", "", "", "", true, &elev).unwrap();
        assert!(cmd.contains("-o parent=eth0.50"));
        assert!(cmd.contains("--ipv6"));
        assert!(!cmd.contains("ipvlan_mode"));

        let cmd = network_create(
            "ipnet", "ipvlan", "eth0", "l3", "10.0.0.0/24", "", "", "", false, &elev,
        )
        .unwrap();
        assert!(cmd.contains("-o parent=eth0"));
        assert!(cmd.contains("-o ipvlan_mode=l3"));
        assert!(cmd.ends_with("-- ipnet"));

        // 驱动与附加参数不匹配时直接拒绝，避免拼出 docker 不认识的参数。
        assert!(network_create("b", "bridge", "eth0", "", "", "", "", "", false, &elev).is_err());
        assert!(network_create("b", "bridge", "", "l2", "", "", "", "", false, &elev).is_err());
        assert!(network_create("m", "macvlan", "eth0", "l2", "", "", "", "", false, &elev).is_err());
        // 非法驱动 / 名称 / 网卡 / 子网 / 起止不成网段 / 范围在子网外 / 网关在子网外。
        assert!(network_create("x", "host", "", "", "", "", "", "", false, &elev).is_err());
        assert!(network_create("a", "bridge", "", "", "", "", "", "", false, &elev).is_err());
        assert!(network_create("m", "macvlan", "eth 0", "", "", "", "", "", false, &elev).is_err());
        assert!(network_create("m", "bridge", "", "", "10.0.0.0", "", "", "", false, &elev).is_err());
        assert!(network_create("m", "bridge", "", "", "10.0.0.5/24", "", "", "", false, &elev).is_err());
        assert!(network_create("m", "bridge", "", "", "", "", "10.0.0.0", "10.0.0.255", false, &elev).is_err());
        assert!(network_create("m", "bridge", "", "", "10.0.0.0/24", "", "10.0.0.1", "10.0.0.254", false, &elev).is_err());
        assert!(network_create("m", "bridge", "", "", "10.0.0.0/24", "", "", "10.0.0.255", false, &elev).is_err());
        assert!(network_create("m", "bridge", "", "", "10.0.0.0/24", "", "10.0.1.0", "10.0.1.255", false, &elev).is_err());
        assert!(network_create("m", "bridge", "", "", "10.0.0.0/24", "10.0.1.1", "", "", false, &elev).is_err());

        // su 档整段被单引号包住，名称里的字符不会破坏外层。
        let su = Elevation::su("root");
        let cmd = network_create("my-net", "bridge", "", "", "", "", "", "", false, &su).unwrap();
        assert!(cmd.contains("su - root -c '") && cmd.contains("docker network create"));
    }

    #[test]
    fn ipv4_range_maps_to_aligned_cidr() {
        assert_eq!(ipv4_range_to_cidr("192.168.1.0", "192.168.1.255").unwrap(), "192.168.1.0/24");
        assert_eq!(ipv4_range_to_cidr("192.168.1.128", "192.168.1.255").unwrap(), "192.168.1.128/25");
        assert_eq!(ipv4_range_to_cidr("192.168.1.0", "192.168.1.127").unwrap(), "192.168.1.0/25");
        assert_eq!(ipv4_range_to_cidr("10.0.0.0", "10.0.255.255").unwrap(), "10.0.0.0/16");
        assert_eq!(ipv4_range_to_cidr("10.0.0.0", "10.0.0.63").unwrap(), "10.0.0.0/26");
        assert_eq!(ipv4_range_to_cidr("10.0.0.1", "10.0.0.1").unwrap(), "10.0.0.1/32");
        // 全 0 到全 1：count = 2^32，只有 u64 不溢出。
        assert_eq!(ipv4_range_to_cidr("0.0.0.0", "255.255.255.255").unwrap(), "0.0.0.0/0");
        // 前后空格被 trim。
        assert_eq!(ipv4_range_to_cidr(" 10.0.0.0 ", "10.0.0.255 ").unwrap(), "10.0.0.0/24");

        // 起 > 止 / 段数不是 2 的幂 / 未对齐 / 带斜杠 / 空串。
        assert!(ipv4_range_to_cidr("10.0.0.255", "10.0.0.0").is_err());
        assert!(ipv4_range_to_cidr("10.0.0.1", "10.0.0.254").is_err());
        assert!(ipv4_range_to_cidr("10.0.0.100", "10.0.0.227").is_err());
        assert!(ipv4_range_to_cidr("10.0.0.64", "10.0.0.128").is_err());
        assert!(ipv4_range_to_cidr("10.0.0.0/24", "10.0.0.255").is_err());
        assert!(ipv4_range_to_cidr("", "").is_err());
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
}
