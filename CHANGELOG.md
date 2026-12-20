# Changelog / 更新日志

All notable changes are documented here. 本文件记录所有重要变更。
中英对照（中文在前，English after）.

## [Unreleased]

## [0.8.4] - 2026-12-20

### 新增 / Added

- **容器页完整写操作**：
  - 两行式列表：第一行名称 / 项目或镜像 / 状态，第二行短 ID / 内存 / CPU / 上下行流量；随 10 秒刷新拍采集 `docker stats`。
  - 新建容器三步向导（基本信息 / 高级设置 / 确认）：支持镜像、名称、CPU 权重、内存上限、开机自启、端口、网络（自定义 / host / none，含固定 IP）、存储、环境变量、41 项 Docker 标准 capability 与启动命令，参数全走白名单。
  - 容器详情独立窗口：概览 / 监控 / 设置三页签，2 秒采样、保留 2 分钟 CPU / 内存 / 上下行曲线；设置页只读，可「按此配置创建新容器」。
  - 复制容器按源配置克隆，宿主端口随机分配、固定 IP 清空；导出支持配置 JSON（含全部标签、挂载、环境变量、功能与命令）与文件系统 tar（`docker export`，经 SFTP 下载）；导入 JSON 预填向导，名称冲突自动加序号。
- MCP 新增 4 个容器工具：`docker_inspect_container` / `docker_container_stats` / `docker_create_container` / `docker_export_container_config`。

### 变更 / Changed

- 容器详情端口去重：`docker inspect` 对同一映射返回的 IPv4 / IPv6 两条记录只保留一条。
- 容器列表端口胶囊去掉 `0.0.0.0:` 前缀，避免长文本挤压行内布局。
- 容器向导与详情窗排版调整：修复滚动区内容拉伸、控件无法滚动、行内元素双倍占位导致的空白。

## [0.8.3-beta3] - 2026-12-06

### 新增 / Added

- **网络页支持增删**：点击行展开整组详情（子网 / 网关 / IPv6 / 关联容器 / 操作）；新增「新建网络」弹窗，四段式 IPv4 输入（2×2 等宽、示例与字符校验、左右键跨段、`/` 跳前缀），按驱动显示父接口与 macvlan 模式，可填子网与网关；内置网络（bridge / host / none）不显示删除。
- **Compose 页支持项目管理**：单击选中、双击详情，行内电源启停与「…」菜单（重启 / 日志 / 详情 / 删除）；新建项目可上传或在线编写 `docker-compose.yml`（二选一，1MB 上限，分块写入远端），可选「创建后立即启动」；构建 / 启动输出实时滚动显示；详情列出服务与配置文件内容；删除项目会 `down` 并删除对应配置文件。
- **本地镜像页支持完整管理**：
  - 从 URL 添加：接受镜像名与 Docker Hub 页面地址，缺 tag 自动补 `:latest`；可选填私有仓库用户 / 密码（口令经 `--password-stdin` 传入，不进命令行），默认拉取结束即登出，可勾选「保持登录」。
  - 导入：选择本机 `.tar / .tar.gz / .tgz / .tar.zst`（上限 8GB），经 SFTP 上传后 `docker load`，弹窗内显示上传百分比与导入结果。
  - 导出：`docker save` 后下载到本机，按镜像的全部 `repo:tag` 保存；可选同时写一份 `<归档>.meta.json`（名称、标签、ID、大小、创建时间与 `docker image inspect` 详情），导入时优先用它还原镜像名。
  - 删除与清理：删除单个镜像（仍被容器使用时提示并强制删除）；「删除未使用的镜像」列出可清理清单、数量与总大小，勾选确认后执行 `docker image prune -a`。
- 设置 › Docker 新增「导出镜像时同时保存元数据」（默认开启）。
- MCP 新增 6 个 Docker 镜像工具：`docker_list_images` / `docker_pull_image` / `docker_remove_image` / `docker_prune_images` / `docker_save_image` / `docker_load_image`。

### 变更 / Changed

- 网络页展开改为整组浅底卡片：子网 / 网关 / IPv6 / 容器 / 操作用键值行呈现，行高、箭头旋转与内容淡入由同一条进度驱动，不再逐行跳变。
- 输出窗（构建 / 拉取镜像）打开即写入要执行的命令，长时间无输出时补一行等待提示；增量输出按 120ms 节流刷新，进度行里的 `\r` 转为换行，不再挤成一行，也不再只显示「加载中」。
- 镜像导入 / 导出复用 SFTP 的传输进度与取消；主机未开放 SFTP 时给出明确提示。
- 无标签镜像在列表中不再显示 `<none>`，改用 12 位短 ID，标签位显示 `—`。
- 新增网络 / 导入镜像 / 从 URL 添加共用同一套可拖动弹窗外壳：实心卡片，不透出背后列表。

## [0.8.3-beta2] - 2026-11-25

### 新增 / Added

- Docker 的 Compose / 本地镜像 / 网络 / 镜像仓库四个二级页由空态改为可浏览列表：
  - Compose：按项目显示名称、运行状态与关联容器数；容器数由容器标签统计（含已停止），不依赖 `docker compose ls` 的状态文案。
  - 本地镜像：显示仓库名 / 标签、大小、创建时间以及是否被运行中的容器使用；支持按名称与标签搜索。
  - 网络：三列表格显示网络名、驱动与关联容器数；点击行展开查看关联容器清单（含已停止容器）。
  - 镜像仓库：在当前主机上搜索 Docker Hub，走远端 registry / 加速源配置；每页 20 条、最多 100 条，支持上一页 / 下一页。
  - 四个页面的写操作按钮仍置灰，留待后续版本实现。
- Docker 容器表支持双击复制：双击容器名复制名称，双击短 ID 复制完整 12 位 ID；双击端口列打开端口映射窗口，完整展示映射规则并支持框选复制。
- Docker 容器日志窗支持拖拽调整窗口大小。

### 变更 / Changed

- Docker 容器页改用与其它四个列表页一致的外壳：统一页头（标题 / 搜索 / 刷新）、圆角卡片内容区与底部统计条；5 列表头、行选中态与三级悬浮高亮全部保留。
- Docker 五个列表页的字号与行高统一：行高 62px、名称 `fs-md`、次级信息 `fs-xs`；短 ID、状态圆点、操作图标与间距一并收归同一套令牌，均随「设置 › 外观」的界面字体大小与界面缩放联动。
- Docker 数据改为全量拉取：连接后、每 10 秒以及容器变更或执行操作后统一刷新容器 / 镜像 / Compose / 网络数据；关闭「连接 SSH 后自动探索 Docker 容器」后不预取、不轮询，仅在进入 Docker 页或切换主机时惰性加载。

### 修复 / Fixed

- Docker 容器日志窗与端口映射窗在壁纸高透明时正文不再难以辨认：改用主窗口主题并给正文区设置不透明度下限；独立窗口（设置 / 进程 / 日志 / 端口映射）统一与主窗口同心，最小化后退回屏幕中心，首次启动不再先出现在默认位置再跳回。
- Docker 容器日志窗支持左键框选复制（选中即复制，Ctrl+C 同样可用），新日志到达时自动滚到底；右上角复制按钮仍复制全文。
- Docker 容器日志窗右上角的复制 / 关闭按钮改用图标字体，不再显示为方框。
- Docker 容器表名称与短 ID 的悬浮高亮贴合文字宽度，单击选中整行；端口列最多显示两行映射（超出省略），窄窗口下仍保留该列。
- Docker 容器表在窄窗口下把容器名与短 ID 分两行显示，不再与状态列重叠。
- SFTP 连不上时不再把面板强制切回概览：文件页直接显示失败原因与「重试」，并区分「主机未开放 SFTP」与网络 / 认证等可重试失败；用户取消登录不再被当作能力缺失永久置灰，会话重连后自动恢复。
- 新建主机窗口的下拉弹层、输入框与分段按钮在壁纸高透明时不再与背后内容透叠。

## [0.8.3-beta1] - 2026-11-22

### 新增 / Added

- Docker 页按 user@host 分主机标签：容器列表支持搜索、启动 / 停止 / 重启、日志、进入容器终端与删除；设置 › Docker 可关闭「连接后自动探索」，Docker 页可见时每 10 秒刷新。
- Docker 页改为「顶部主机标签 + 左侧二级导航」：概览 / 容器 / Compose / 本地镜像 / 镜像仓库 / 网络；原容器列表迁入「容器」页。概览页提供健康统计、Docker 服务启停与 CPU / 内存 / 网络曲线；其余四页暂为空态。
- Docker 主机标签可关闭，关闭后回到固定的「欢迎」标签；欢迎页列出已保存的 SSH 主机（保留分组，不含本地 shell），点击即连接并打开其 Docker 管理。
- 设置 › Docker 新增「优先使用 sudo 运行 Docker 命令」（默认开启）：检测到登录用户已能直接访问 docker 时自动跳过 sudo；需要密码时可在 Docker 欢迎页为每台主机配置 sudo / su 提权凭据（加密落盘，不随便携导出）。
- Docker 未安装 / 无权限 / daemon 未运行时弹窗说明原因，可直接打开终端、跳到 Docker 设置或重试。

### 变更 / Changed

- 首页 / Docker / 设置三处侧边导航行间距由 2px 调到 5px，选中滑轨同步对齐。
- Docker 页顶部主机标签改用共享滑动高亮：切换主机 / 欢迎标签时高亮块平滑移动，与主机页标签一致。

### 修复 / Fixed

- Docker 欢迎标签在壁纸高透明时不再透出二级导航与内容区：欢迎态下整块管理界面停止渲染，恢复后才显示。
- 关闭主窗口后进程一定退出：打开过 SSH 或本地会话（PowerShell / CMD / WSL）也不再残留 rudder.exe，本地 shell 子进程一并收掉；三条关窗路径统一收尾后再硬终止，跳过可能卡住的析构与 DLL detach。
- 快捷命令侧栏展开 / 收起：让位宽度与面板可视宽度同轴（从折叠条宽度插值），overview 与面板同步移动；拖拽调宽改用 dock-area 为基准，消除抖动与反向跳变。
- 两侧栏最大宽度统一为内容区 45%（不低于 255）：快捷侧栏不再能拖到超过 overview 上限；两者各自以停靠区宽为基准独立计算，不再互相挤压。
- macOS：双击顶部沉浸式标题栏恢复最大化 / 还原；应用侧接管双击，按窗口系统实际状态计算目标并在系统已处理时同步状态，避免无反应或反复回弹。保留原生标题栏与红绿灯，自绘方案验证后弃用。
- macOS：快捷键面板补充「⌃C 中断当前命令」，说明 ⌘C 为复制。

## [0.8.3-fix1] - 2026-11-20

### 修复 / Fixed

- 快捷命令侧栏展开 / 收起：让位宽度与面板可视宽度同轴（从折叠条宽度插值），overview 与面板同步移动；拖拽调宽改用 dock-area 为基准，消除抖动与反向跳变。
- 两侧栏最大宽度统一为内容区 45%（不低于 255）：快捷侧栏不再能拖到超过 overview 上限；两者各自以停靠区宽为基准独立计算，不再互相挤压。

### 已知问题 / Known Issues

- macOS：双击标题栏（含应用内顶部留白条）仍无法最大化 / 还原；已在 macOS 27.2 复现，本版本未修复，后续版本继续处理。
## [0.8.3] - 2026-11-18

### 新增 / Added

- 设置 › 外观新增「曲线时间范围」：15 秒 / 1 分钟 / 5 分钟 / 30 分钟 / 1 小时 / 6 小时，默认 1 分钟；切换立即生效，15 秒档把远端采样改成 1 秒一拍，其余档保持 2 秒。
- 运行状态页签改为综合页：主机头卡（主机名，连接状态 / 系统 / 内核 / 运行时间 / 负载）、2×2 资源卡、CPU 与内存趋势、网络吞吐与磁盘分区卡片；数据全部来自远端监控通道，新增 CPU / 内存历史环形缓冲。
- 导航「Docker」页（原为占位）：用当前 SSH 会话执行 `docker ps --all`，只读展示容器名称、镜像、状态与端口；区分「无会话 / 会话已断开 / 零容器」三种空态，无 docker CLI、无权限、daemon 未运行时给出对应提示。
- 综合页资源卡新增 CPU 的 User / Sys 分项与默认网关：CPU 按 `/proc/stat` 的 user+nice、system+irq+softirq 在同一份总 jiffies 增量上差分；网关随监控循环每 5 拍（约 10 秒）执行一次 `ip route` 采集，无 `ip` 的主机显示破折号。

### 变更 / Changed

- 资源区由单卡四行改为 2×2 四张独立卡片：CPU 使用占比、内存使用占比、系统盘使用占比、网络上下行速率；每卡带图标、大号读数与左右说明，两列按面板宽度等分，窄宽度下数值省略。
- 系统盘卡改为整盘口径：总量取 `/` 所在物理盘的容量（`lsblk` 沿 `PKNAME` 上溯），已用汇总该盘上各已挂载分区的用量，同一分区的多个挂载点只计一次；无 `lsblk` 或 `/` 不在物理盘上时回退到 `/` 分区口径。
- 移除交换分区：资源卡不再显示 swap；监控事件、`TabStatus`、MCP 的 `get_tab_status` 与 `sys` 输出同步去掉 `swap` 字段，`/proc/meminfo` 不再解析 `SwapTotal` / `SwapFree`。
- 网络卡改为上行在左、下行在右，与上方网络曲线图的 ↑ / ↓ 顺序一致。
- 综合页主机头卡不再显示 IP，移除对应的点击复制交互；头卡只保留主机名与连接状态 / 系统 / 内核 / 运行时间 / 负载。
- overview 侧边栏（原 SFTP 面板）内部标识重命名：`SftpPanel` → `OverviewPanel`，面板级属性 `sftp-*` → `overview-*`，默认页签「状态」改为「概览」；配置键同步改名，旧键以 serde 别名兼容读取。
- 移除本地机器采集：overview 只展示远程主机数据；本地 shell / PowerShell / zsh / WSL / cmd 会话不采集、不显示右侧面板；MCP 的 `get_host_info` 恒为按需采样，`get_tab_status` 去掉本地分支。
- overview 面板：CPU 趋势、网络、磁盘与资源区改为统一卡片，为后续卡片拖拽排序预留结构；窄宽度下资源行收窄、超长数值省略，连接徽标圆点垂直居中；卡片间距与磁盘卡最小高度收紧，去掉多余留白。
- 综合页：删除顶部连接状态行，连接信息并入主机头卡并改为一行一项；CPU 与网络趋势改为平滑曲线（中点二次贝塞尔 + EMA α=0.25）；移除本机网络图。
- 外观页：界面缩放改为等比放大全部尺寸（含控件高度与窗口），界面字号改为 10–20px 基准并同时作用于主界面与设置窗口；移除「设置面板字号」，旧配置按 13px × 百分比自动换算。
- 内部清理：删除综合页改版后不再使用的 `StatusBlock`、旧柱状图 `Sparkline`、未使用的壁纸色卡组件，以及 `conn-host` / `host-ip` / `copy-host` / `resource-title` 等只写不读的属性链；`format_mem`、`normalize` / `graph_model` 与对应旧测试一并移除。

### 修复 / Fixed

- overview 综合页：卡片高度改为贴合内容，修复窗口最大化时标题与卡片顶部、标题与内容之间的大块空白；磁盘卡按分区行数取高（上限 140px），不再留下固定高度空白。
- overview 网络卡：侧边栏拖到最窄宽度时上下行速率不再溢出卡片，超出部分以省略号收尾（与主机头卡同一套 elide 行为）。

## [0.8.2-fix1] - 2026-11-13

### 新增 / Added

- 设置 › Beta › 激进内存回收（默认关，重启生效）：启动 3 秒后、关闭窗口或会话标签 1 秒后、最小化 20 秒后把进程工作集转入待机；系统内存压力下（Windows 低内存通知、Linux PSI、macOS memorystatus）归还堆页与可重建缓存。关闭时只做关窗后的堆合并与归还，不裁工作集。

### 修复 / Fixed

- 空闲观察器采样周期 30s → 10s：60s 门槛配 30s 采样时实际触发落在 60–90s，最小化一分钟内看不到回收。
- 最小化判定增加 `winit::Window::is_minimized()` 兜底，不再只依赖窗口事件序列。
- Beta 设置页内容置顶左对齐；设置导航把 AI 与 Beta 移到「新版本提示」上方。

### 变更 / Changed

- 清理死代码与失效注释：三个测试专用符号改 `#[cfg(test)]`，移除编辑器卡片几何死属性、未使用 import 与指向已删除符号的注释。

## [0.8.2] - 2026-11-11

### 新增 / Added

- 沉浸壁纸支持 16K 原图：解码前读图头，超过 1.5 亿像素（如 16384×16384）时回落内置壁纸并写警告日志；解码后先降采样到 2560 再转 RGBA，省掉全尺寸 RGBA 拷贝。
- 配置、导入 JSON 与私钥的读取加大小上限（64 / 64 / 2 MiB）；超限时日志写明路径、实际字节与上限，界面收到同一句错误。

### 变更 / Changed

- 终端输出改为 16 MiB 全局字节预算背压：SSH、本地 shell、串口、Telnet 的读循环在积压超预算时暂停拉取，`yes` / `cat 大文件` 满速输出不再让内存无界增长，代价是积压时显示延迟变大。
- 关闭标签页时把该会话全部在飞 SFTP 传输的取消标志置位，传输自行退出并保留半截文件；刷新目录时已展开的树目录改为 4 路并发重列。
- 终端热路径：ESC 扫描改 memchr / memmem，跨块 `CSI 3J` 检测只保留 3 字节滚动尾部；CJK 字素跳过 emoji 查表，未命中不再进 LRU；SFTP 排序预计算小写名；历史下拉的视图列与预览列合并为一次过滤。彩色档 `flood_profile` 压测 ingest p50 2640 → 2237 µs（−15.3%）。
- 左侧改为可折叠导航栏，运行状态并入 SFTP 面板、侧栏三页签，恢复隧道管理，移除拖拽停靠。
- 内嵌字体删去 Meatshell Mono，只保留 JetBrains Mono（Regular / Bold / Italic / ExtraLight）与 Material Icons；终端默认 JetBrains Mono，界面跟随系统默认字体；诊断环境变量改名 `RUDDER_UI_FONT`。
- 模块目录统一为 `mod.rs` + `impls/` + `struct/`；超大函数拆成片段，4 个巨型 Slint 组件拆出子组件。清理 32 个未用 import、47 个未用元素 id 与 26 处失效注释。

### 修复 / Fixed

- 子窗口关闭后显存不回落：改为懒创建、关闭时释放整套 wgpu 设备；MCP 刷新加可见性门控。
- 设置窗口不居中；状态栏重复刷新。
- 关闭窗口或渲染栅栏卡住时，输出预算的记账不再残留导致其它会话停止输出。

### 依赖 / Toolchain

- `russh` 升到 0.65，`ssh-key` 改由 `russh::keys` 导出。
- CI 的 MSI 步骤改按 `Cargo.toml` 版本判断预发布，预发布版不再产 MSI。

**Added**: Custom wallpapers accept 16K sources. The decoder reads image headers first, rejects anything above 150M pixels (e.g. 16384x16384) with a warning and falls back to a built-in wallpaper, then downsamples to 2560 before converting to RGBA. Config, import JSON and private-key reads are capped at 64 / 64 / 2 MiB; exceeding a cap logs the path, actual size and limit and returns the same message to the UI.

**Changed**: Terminal output uses a process-wide 16 MiB byte budget with backpressure. SSH, local shell, serial and Telnet readers stop pulling while the queue is full, so `yes` or `cat` on a large file cannot grow memory without bound; the trade-off is added display latency under backlog. Closing a tab cancels all in-flight SFTP transfers (partial files are kept), and expanded tree directories are re-listed four at a time. On the hot path, ESC scans use memchr/memmem, cross-chunk `CSI 3J` detection keeps only a 3-byte rolling tail, CJK graphemes skip the emoji lookup, SFTP sorting precomputes lowercase names, and the history dropdown filters once for both columns: `flood_profile` ingest p50 went from 2640 to 2237 us (-15.3%). The left rail is now a collapsible navigation bar, resource status moved into the SFTP panel, and dock-by-drag was removed. Meatshell Mono was dropped in favour of JetBrains Mono + Material Icons; the diagnostic variable is now `RUDDER_UI_FONT`. Module layout converged on `mod.rs` + `impls/` + `struct/`, with oversized functions and four giant Slint components split up; 32 unused imports, 47 unused element ids and 26 stale comments were removed.

**Fixed**: Sub-windows are created lazily and release their whole wgpu device on close, so GPU memory drops back; MCP refreshes are gated on visibility. The settings window is centred and the sidebar no longer refreshes twice per tick. A stuck render gate no longer leaves stale output-budget accounting that would stall other sessions.

**Toolchain**: `russh` 0.65 with `ssh-key` re-exported from `russh::keys`; the CI MSI step now reads `Cargo.toml` to decide prerelease builds.

## [0.8.1-beta2] - 2026-11-03

### 新增 / Added

- MCP 工具 19 → 26：`get_host_info`（本机 CPU / 内存 / 磁盘 / 网络）、`kill_process`、
  `get_update_status`、`sftp_mkdir` / `sftp_remove` / `sftp_rename` / `sftp_chmod`；
  `get_tab_status` 的 `sys` 补齐七节系统详情。
- 顶栏新增 AI 徽标，点开是当前接入的客户端浮层：逐项权限、展开收起、断开连接。
  客户端全部断开时徽标与浮层一起收起，授权框关闭后焦点回到终端。
- MCP 触发的 SFTP 上传 / 下载现在会出现在传输列表：150 ms 进度、可在列表里取消；
  传输期间该标签页仍可正常列目录、切目录，不再整块占住 SFTP 命令循环。

### 变更 / Changed

- 设置 → AI 按「服务 → 令牌与配置 → 已连接 → 已记住 → 网络 → 审计」重排。
- 标题栏高度收口为 `Theme.titlebar-height`（30px），主窗口与设置 / 进程 / 系统信息
  三个子窗口共用；工具条与三个弹层的垂直偏移、终端命中区都由它推导，子窗口标题栏
  由 36px 收到 30px。
- 设置 → AI 的 mcp.json 区域高度缩减 20%；服务关闭时不再显示代码框，改为一行提示，
  「复制配置」同时置灰。
- `wait_for_output` 与 PTY 通道改为按输出序号变化取快照，输出持续时不再固定间隔
  重建整屏。

### 修复 / Fixed

- 令牌显示约一秒后自动失效，输入内容被回写覆盖。
- 状态行重复显示同一个监听地址；局域网网口被误判为丢失；审计降级标记在恢复后不复位。

**Added**: MCP gained seven tools (19 → 26): `get_host_info`, `kill_process`,
`get_update_status`, and `sftp_mkdir` / `sftp_remove` / `sftp_rename` / `sftp_chmod`, plus the
full seven-section `sys` block in `get_tab_status`. The top bar now carries an AI badge that opens
a clients popup with per-permission details and disconnect; the badge and popup collapse when the
last client leaves. SFTP transfers started by MCP appear in the transfer list with 150 ms progress
and a working cancel button, and no longer block browsing on that tab.

**Changed**: Settings → AI is reordered into server, token and config, connected, remembered,
network, and audit sections. Title bar height moved into `Theme.titlebar-height` (30px), shared by
the main window and the three sub-windows; the toolbar offset, three popup offsets, and the Rust
hit-testing rect all derive from it (sub-windows went from 36px to 30px). The mcp.json box is 20%
shorter and is replaced by a one-line hint when the server is off, with the copy button disabled.
`wait_for_output` and the PTY channel now snapshot on output-sequence changes instead of rebuilding
the screen on a fixed interval.

**Fixed**: the token sometimes stopped displaying after about a second and typed input could be
overwritten; the status line repeated the same URL; LAN interfaces were reported missing; the audit
degraded flag never cleared.


## [0.8.1-beta1] - 2026-11-01

### 新增 / Added

- MCP `run_command` 可选择在交互式终端里执行：设置里打开后，命令与输出都显示在终端窗口，
  支持 POSIX / PowerShell / cmd 三套 shell；当前在 vim、htop 这类全屏程序里时会自动另开
  标签页执行，不打断现有屏幕。
- MCP 授权弹窗按权限组折叠，组内多于 1 位才出组标题（之前 12 个权限位会打出 10 个标题）；
  顶部显示「已选 n / 共 12」，鼠标悬停可看完整说明。
- 设置 → AI 新增「最近断开」，列出会话结束原因：授权超时、闲置回收、客户端主动关闭、
  服务停止等。
- 设置 → AI 的客户端卡片默认折起，展开再看 12 项权限。

### 变更 / Changed

- MCP 客户端的记忆授权改按「名称 + 版本 + 来源 IP」匹配：同一台设备的多个连接共享一条记录，
  不同设备各自独立——之前同名客户端会互相覆盖，改一个另一个跟着变。15 分钟内重连免问，
  勾了永久信任则一直免问；拒绝接入会删掉这条记录。
- MCP 服务未启用时，令牌的显示 / 复制 / 重新生成按钮置灰。

### 修复 / Fixed

- 客户端卡片折起后仍占一大片空白：Slint 的 `visible: false` 不会释放布局空间，改用条件渲染。
- 授权弹窗里权限行的开关没有右对齐：`HorizontalLayout` 的主轴 `alignment` 会关掉所有
  `horizontal-stretch`，开关位置随描述长度漂移。
- 授权弹窗的滚轮会穿透到下层终端：普通屏幕下终端跟着滚动，alt-screen 下还会把滚动编码成
  转义序列发给远端程序。
- `unix_now` 误挂 `#[cfg(target_os = "macos")]`，导致 Windows / Linux 编译失败。

**Added**: MCP `run_command` can run in a visible interactive terminal (opt-in), wrapping the
command for POSIX / PowerShell / cmd and opening a fresh tab when a full-screen program would be
disturbed. The consent dialog groups permissions into collapsible sections with an "n of 12"
summary and full descriptions on hover. Settings → AI gained a "Recently closed" list with the end
reason, and client cards now start collapsed.

**Changed**: remembered grants are keyed by name + version + source IP, so connections from one
device share a grant while different devices stay independent (previously same-named clients
overwrote each other). Reconnecting within 15 minutes skips the prompt, permanent trust skips it
for good, and denying deletes the record. Token buttons are disabled while the server is off.

**Fixed**: collapsed client cards left a large blank area (`visible: false` still occupies layout);
permission-row switches drifted instead of right-aligning (main-axis `alignment` cancelled stretch);
wheel events leaked through the dialog to the terminal underneath; `unix_now` was gated behind
`#[cfg(target_os = "macos")]`, breaking Windows / Linux builds.

## [0.8.1-fix1] - 2026-10-28

### 修复 / Fixed

- macOS 自更新把 app 更新成打不开：解压 zip 用的是 `File::create` + `io::copy`，既不还原
  Unix 权限位也不还原符号链接，`Contents/MacOS/rudder` 于是变成 `0644` —— 更新后点「重启程序」
  没有反应，手动打开提示「程序无法打开」，`xattr -dr com.apple.quarantine` 也无效（与隔离
  属性无关）。现在 macOS 优先用系统的 `ditto -x -k` 解包（与 CI 的 `ditto -c -k` 打包闭环），
  回退路径补齐权限位与符号链接还原；bundle 替换完再强制 `Contents/MacOS/*` 为 `0755` 并做
  ad-hoc 重签。
- 点「重启程序」失败时没有任何提示（当前进程还在跑，用户只看到「点了没反应」）：现在把
  失败原因写进更新对话框并自动打开。
- `copy_dir_recursive` 兜底拷贝会跟随符号链接，把 framework 的 `Versions/Current` 实体化，
  改用 `symlink_metadata` 保留链接。

**注意：受影响的用户请手动重装。** 0.8.0-beta3 与 0.8.1 的 macOS 自更新会破坏 app，且装坏
之后无法再靠自更新修复。请从发布页重新下载本版本，先 `rm -rf /Applications/rudder.app`，
再用 Finder（或 `ditto -x -k`）解压安装。0.8.0 及更早版本不受解压缺陷影响，可以正常更新。

**Fixed** (macOS): the self-update left the app unbootable — the zip extractor dropped Unix
permission bits and symlinks, so `Contents/MacOS/rudder` ended up mode 0644 (Restart did nothing
and the app refused to launch). Extraction now prefers the system `ditto -x -k` (matching the CI's
`ditto -c -k` packaging) and the fallback restores modes and symlinks; after replacing the bundle
we force `Contents/MacOS/*` to 0755 and re-apply the ad-hoc signature. Restart failures are now
surfaced in the update dialog instead of being silently logged.

## [0.8.1] - 2026-10-28

### 新增 / Added

- 安装版（MSI）支持应用内自更新：检测到当前副本由 MSI 安装时，下载 `.msi` 交给 `msiexec`
  安装（UAC 提权、`/qb` 显示进度），并显式指定原来的安装目录；便携版仍是压缩包原地替换。
- MSI 安装时预建 `config` 与 `log` 目录并授予 Users 完全控制（可继承），配置不再落到
  `%TEMP%`（重启即丢）；从旧版升级会自动把 `%TEMP%\rudder` 里的配置搬进安装目录。
- 发布流程记录每次的可执行文件与安装包体积：写入 Release 正文并与上一版对比；正式版缺
  MSI 时点名并让作业失败。

### 修复 / Fixed

- 自更新挑错发布包：macOS 没有按架构匹配（Intel 与 Apple Silicon 会互相拿到对方的二进制，
  替换后无法启动），Windows 在精确包缺失时退回 ARM64 包，Linux 则一律选中按 glibc 2.28
  编译的兼容包。现在 macOS / Windows 按架构精确匹配，Linux 按本机 glibc 选主力或兼容构建，
  AppImage 与 msi 不会被误选。
- 下载中途断开时未校验长度，截断的安装包会一路交给安装程序，报出的错误与网络无关。
- 安装版在"测试版 / 全部版本"通道上会把更旧的 msi 交给 msiexec，被系统以"已安装更新的
  版本"挡下且没有任何说明；现在直接判定为无可用更新。

## [0.8.0-beta3] - 2026-10-28

### 新增 / Added

- 设置「新版本提示」增加**更新代理**（留空跟随系统，支持 `http://用户名:密码@主机:端口`）与
  **使用系统证书链**；企业网关 / 加速器做 TLS 中间人时不再只报笼统的"网络原因"。
- 更新失败按 DNS / 代理 / 证书 / 限流 / 超时分类给出可执行提示。

### 变更 / Changed

- HTTP 栈统一：移除 ureq 2 与 ureq 3，WebDAV 与更新检查改走 reqwest（HTTP/2、连接池、
  平台根证书）；WebDAV 的证书指纹固定行为不变。
- 移除 self_update：解压（zip / tar.gz，含路径穿越防护）与重启改为自实现，依赖图不再出现
  第二份 reqwest 与 aws-lc-sys。
- 依赖升级：sysinfo 0.39、directories 6、dark-light 3、rfd 0.17、fontdb 0.24、base64 0.23、
  pollster 1，以及 aes/cbc/des/hmac/sha1/sha2/md5 与 chacha20poly1305/argon2；`rand` 换成
  `getrandom`（rand 0.10 已移除 `OsRng`）。

### 修复 / Fixed

- 设置窗口无法拉伸缩放，且拖过一次后再也拖不动（只能重启程序）：根因是窗口用
  `width:`/`height:` 钉死尺寸，Slint 因此判定"不可缩放"，系统的缩放循环不启动，winit 的
  `dragging` 标志也永远复位不了。改用 `min-*` + `preferred-*`。
- 首次启动时光标颜色不是主题色：`Theme.accent-solid` 的过渡动画尚未开始，读到的是出厂蓝；
  改为直接使用 `apply_accent` 返回的生效色。

## [0.8.0-beta2] - 2026-10-26

### 修复 / Fixed

- 启动瞬间窗口闪跳：此前先按 preferred 尺寸（1440×900）显示，首帧后才缩回配置尺寸并居中；
  现在建窗前就把尺寸与位置写进 winit 的 WindowAttributes，窗口第一次出现即最终几何。
- 首次启动时光标颜色与主题色不同步：光标色在主题色解析之前播种，读到的是出厂蓝。
- 设置窗口漏同步「自定义主题色」与「面板字号」：浅色档下自定义色偏亮一档，面板字号不生效。
- 更新检查的异步结果（检查中 / 成功 / 失败原因）不刷新设置窗口，必须重开才更新。

### 变更 / Changed

- 交互状态层统一：新增 `state-hover` / `state-press` / `state-selected` 令牌，全项目 100 余处
  悬停底色统一为主题色淡底（与上传按钮同色），层级靠透明度拉开
  （hover 16/20% < press 24/30% < selected 26/34%）。
- 设置页动效补齐：切页改为「淡出 → 换页 → 淡入」三段式并叠加 1% 收放；导航选中改为整列
  唯一的滑动指示条（弹簧缓动），选中项文字与图标改主题色并加粗。
- 自绘胶囊开关抽成独立组件；终端页「自定义规则」行改用主题色开关（此前是官方 Switch，
  强调色被 fluent 写死）。
- 悬停过渡补齐到 97 处（此前多数是瞬变），全部走统一的时长与曲线令牌。

### 依赖 / Toolchain

- Rust 1.99.1（本地与 CI 四处固定点统一），Slint 1.18.0 → 1.18.1。
- 修正锁文件：`gpu-allocator` 的 `windows` 依赖被解析到 0.58（被 pageant 的 `^0.58` 拉过去），
  与 `wgpu-hal` 的 0.62 冲突导致 dx12 编译失败；改回 0.62.2 让两份并存。
- 新增主题同步守卫测试：`theme.slint` 的每个 `in-out` 属性必须在设置窗口的同步函数里有对应
  setter，防止再漏项。

**Fixed**: the window flashing on startup (size and position are now applied before the native
window exists), the cursor colour resolving to the factory blue on first launch, the settings
window missing the custom-accent and panel-font sync, and stale update-check status. **Changed**:
unified interaction-state tokens so every hover uses the theme accent tint, a three-stage settings
page transition with a 1% scale settle, a single sliding nav indicator with spring easing, a shared
toggle-switch component, and transitions on 97 previously instant hover states. **Toolchain**:
Rust 1.99.1 (local and all four CI pins), Slint 1.18.1, plus a lockfile fix that keeps
`gpu-allocator` on `windows` 0.62 instead of 0.58.

## [0.8.0-beta1] - 2026-10-25

### 新增 / Added

- 从 0.8.0-ui-beta1 移植动效体系：时长档位（short/medium/long）、进入退出曲线、弹簧参数；
  模态对话框、共享控件、设置页各分区、侧栏折叠与淡入全部改用令牌，由界面动画开关统一门控。
- 壁纸取色重写：8192 桶直方图取主导色，按面积最大簇定底色、分裂互补生成强调色，主色真正
  消费取色结果（此前壁纸只染面板，不影响主色）。
- 换壁纸时旧图交叉淡化 400ms，淡化期间逐帧把派生色同步到主窗口与设置 / 进程 / 系统信息窗口。
- 视觉规范补齐：派生阴影、半透明描边、`accent-ring` / `accent-press` 交互态、圆角档位；
  GhostButton 接入这套交互态。
- 主题色与光标统一由当前壁纸的互补色驱动：换壁纸自动切回互补色，主题色行首格即互补色，
  自定义色并入同一行。
- 工具栏：亮暗切换按钮改为套用内置壁纸；新增快捷命令侧栏开关，与设置里的开关双向同步。
- 渲染器三平台统一：启动期用 `WGPU_BACKEND` 定死后端优先级（Windows dx12、Linux vulkan、
  macOS metal），macOS 纳入「自动」探测，设置页改为「自动 / GPU / 软件」三档。
- 无边框子窗口（设置 / 进程 / 系统信息）在 Windows 11 上也套用圆角与阴影，与主窗口一致。

### 修复 / Fixed

- 快捷命令面板在无会话时仍然挤压欢迎页：改为只在活动标签是真实会话时显示并占位，切页时
  收窄 + 淡出，工具栏图标也不再为它偏移。
- 换壁纸后设置窗口颜色慢半拍、光标颜色不跟随。
- 设置-外观的主题色首格与下方调色盘颜色不一致（回显用了未归一化的值）。
- SFTP 文件行的图标与文字配色不一致。
- 渲染失败（首帧起不来 / 运行中设备丢失）现在自动降级到软件渲染并重启，不再只剩一个空窗口。
- 设置窗口在 Windows / Linux 上没有沉浸式标题栏（一直用系统原生标题栏）：现在和其它两个子窗口
  一样自绘（标题 + 拖动 + ✕ + 右下角缩放抓手），macOS 仍保留原生红黄绿。
- 检查更新点下去没有任何反馈，且失败时只有一句「请稍后重试」：现在会显示「正在检查更新…」，
  失败时在下面多一行给出真实原因（代理 / 证书 / 限流），便于报障。

### 变更 / Changed

- 标签栏删掉「所有标签 / 目录」按钮及其菜单。
- 设置-外观-渲染的渲染器档位从两档改为三档，描述文案不再区分平台。

**Added**: ported the M3 motion token system, rewrote wallpaper palette extraction (histogram
dominant + split-complementary accent) so it actually drives the accent colour, added wallpaper
cross-fade with per-frame derived-colour sync, unified the accent and cursor to the wallpaper's
complementary colour, added a toolbar quick-command sidebar toggle, and unified the
three-platform renderer (backend priority via `WGPU_BACKEND`, macOS auto-probe, three-step
picker). **Fixed**: the quick-command panel squeezing the welcome page, settings-window colour
lag, the accent swatch mismatch, SFTP icon colours, and renderer failures now fall back to
software rendering automatically. **Changed**: removed the tab-strip "all tabs" button. The
settings window now draws its own titlebar on Windows/Linux (with Win11 rounding and shadow on all
frameless sub-windows), and the update check shows a "checking…" state plus the real failure reason.

## [0.8.0] - 2026-09-26

### 修复 / Fixed

- 窗口很窄时拖动分隔条会崩溃（算出的窗格宽高变成负数）。
- 中文 / emoji 输出之后的高亮块整体错位（按字节下标切多字节字符）。
- `socks5://[::1]:1080` 这类带方括号的 IPv6 代理填了连不上。
- 宽窗口（超过 223 列）里鼠标点击落在错误的单元格上。
- 「还原本页默认」之后动画设置重启又变回关闭。
- `Ctrl+L` 清屏后字段状态错乱。
- WebDAV 证书指纹写成 `AB:CD:...` 形态时校验不过。
- 导出会话文件不是原子写、权限过宽（现在先写临时文件再原子替换，权限 600）。
- 切换界面语言后，各分屏标签条上的标题不跟着变。
- 设置页里的终端字体预览不跟随（那个窗口有自己的主题实例）。
- 半截转义序列的缓存不再无界增长，超过 64 字节直接丢弃。An unterminated CSI in a
  corrupt stream can no longer grow the carry buffer without bound (capped at 64 bytes).

### 变更 / Changed

- 终端转义处理合并去重：OSC 7 与 OSC 697 的扫描、SGR 探测与 CSI 区间扫描、扩展色
  （38/48/58）跳过规则，各自从 2~3 份合并成一份 —— 之前两边规则不一致，导致下划线
  区间闭合不了。
- 设置窗口的 50 个回调改用宏，文件从 879 行降到 359 行。
- 日志降噪：窗口尺寸、按键诊断、重命名诊断不再以 info 级别写盘。
- 删掉 `layout/panes.rs` 的模块级 `allow(dead_code)`，删掉两处「伪造引用保住 import」。
- 加密、文件权限、字体与壁纸的扫描导入，各自合并成一份实现。
- `version` 相关函数从 `app.rs` 移到 `app/version.rs`。
- 补测试：OSC 52 剪贴板、终端查询回复（DSR / CPR / DA1）、CSI 扫描、文件导入。

**Fixed**: narrow-window splitter crash, CJK highlight misalignment, IPv6 `socks5` proxies,
wide-window mouse misalignment, "restore page defaults" not sticking, `Ctrl+L`, WebDAV
certificate fingerprints, non-atomic session export. **Changed**: deduplicated the terminal
escape scanners, macro-ized the settings-window callbacks (879 → 359 lines), quieter logging,
new tests. 495 tests passing.

## [0.7.9-beta6] - 2026-09-26

### 新增 / Added

- **SFTP 文件列表新增「类型 / 权限」两列**（上游 `ed7f231` 的第一步）。两列都由列表项**已有的**
  mode 位在本地算出（`file_type_label` / `format_permissions`），**不需要任何额外的服务器往返**：
  类型列给出 `dir` / `file` / `link` / `socket` / `fifo` / `char` / `block`，权限列给出 `ls -l` 风格的
  9 位（含 setuid/setgid/sticky 的 `s`/`S`/`t`/`T`），服务器没报权限时显示 `?` 而不是瞎猜。两列只在
  **真的有余量**时出现 —— 左右停靠本来就窄，宁可不显示也不挤掉文件名。**没有**按类型/权限排序、
  也没有列显隐菜单与列配置持久化（上游那条提交里我们不需要的部分）。**The SFTP list gained Type
  and Permissions columns**, both computed locally from the mode bits the listing already carries
  (no extra round-trips); they only appear when there is room.

### 修复 / Fixed

- **关标签页时释放回滚历史；意外断线则保留。** 回滚历史是每个标签页的内存大头（默认 5 000 行
  ≈ 14 MB，开了大回滚可达 GB 级）。用户**主动关闭标签页**时显式释放一次 —— 只把句柄从表里摘掉
  并不保证内存立刻回来，卡住的会话线程还握着它。**网络 / 远端导致的断线保留**历史，因为那时
  用户正要看断线前发生了什么。释放走 alacritty 的 `Grid::clear_history()`（丢历史、保留屏幕）
  + 清我们自己的行级缓存 + 视图偏移归零，**没有开关，就是默认行为**。**The scrollback history
  is released when you close a tab, but kept after an unexpected disconnect** so the output
  leading up to it stays readable.
- **编辑器保存 / 关闭会写到错误的会话。** 开着文件编辑器切到别的标签再按 `Ctrl+S`，以前用的是
  "当前活动标签页" → 内容被写到另一个会话的远端目录。现在编辑器**打开时**记下自己所属的标签页，
  保存与关闭都写到它（旧状态为空时退回活动标签页）。**The editor now remembers which tab opened
  the file**, so saving after switching tabs no longer writes into the wrong session.
- **文件编辑器卡片能被拖出窗口、之后再也点不到。** 标题栏拖动以前不做夹取，卡片拖出去就只能重启
  应用才能回来；现在无论怎么拖，40px 标题栏始终留在窗口内。**The editor card can no longer be
  dragged out of the window.**
- **停靠面板在指针只是经过时就会跟着鼠标跑。** 各面板的拖拽上报以前没有按下判定，Slint 在指针
  经过时也会派发 `moved`；现在只在真正按住手柄时上报。另外补上 `PointerEventKind.cancel` 分支 ——
  拖拽被系统取消（例如中途弹出窗口）时面板不会卡在"拖拽中"状态。**Dock panels only follow the
  pointer while the handle is actually pressed**, and a cancelled drag now ends cleanly.

- **超长文本粘贴会让软件渲染器闪退（#434 上游同源）。** Slint 的软件渲染器用 i16 存字形几何，
  以前把整段剪贴板内容写进 `paste-confirm-text` 再交给确认框的 `Text` 排版：几千行的粘贴会让坐标
  越过 ±32767 直接 panic。现在**只有一段有上限的预览进 UI 树**（48 行 / 每行 240 字符 / 共 6 KB，
  超出部分附"已截断"提示），完整内容留在 Rust 侧按 tab 暂存，确认时校验 tab 后取走 —— 顺带避免了
  "一个会话确认到另一个会话的剪贴板"。同一处还放宽了判定：单行超长文本以前走的是**不可滚动**的排版
  路径。**Huge pastes no longer crash the software renderer**: only a bounded preview enters the UI
  tree, the full payload stays in Rust until the user confirms.
- **粘贴确认框关掉之后键盘"失联"，要再点一下终端才恢复。** 确认框里的 FocusScope 会抢走焦点，而
  确认 / 取消两条路径都没有把焦点还回去。现在主窗口加了一个自增的 `terminal-focus-sequence`，
  终端监听它走自己那套延迟取焦（0ms Timer）。**The terminal regains keyboard focus after the paste
  review dialog closes** (both confirming and cancelling).
- **`Ctrl+V` 在 vim / tmux 这类全屏程序里被本地粘贴吞掉。** 现在 `Ctrl+Shift+V`（以及 macOS 的 `⌘V`）
  永远本地粘贴，裸 `Ctrl+V` 在备用屏里放行给远端 —— 那里 `^V` 是程序自己的键。**A bare `Ctrl+V` in
  the alternate screen now reaches the remote app** (vim/tmux own `^V`); `⌘V` / `Ctrl+Shift+V` still
  paste locally.
- **`Shift+Tab` 完全失效。** Slint 报的是 `Key.Backtab`（U+0019），正好落进百度拼音那套 IME C0 标记
  过滤里被丢掉；如果报成带 shift 的 `"\t"`，又会丢掉 Shift 变成普通 Tab。现在两者都按 xterm 惯例送出
  CBT（`ESC [ Z`），而 `Ctrl+Y`（同样是 U+0019）不受影响。**`Shift+Tab` now sends CBT (`ESC [ Z`)
  instead of being dropped**, which is what vim / fzf / readline menus expect.
- **滚回历史后键盘翻不动，还会被"拽"回底部。** 以前 `PageUp` / `PageDown` / `Home` / `End` 一律走
  按键转发路径，而那条路径会把 `view_offset` 归零。现在**已经滚离底部的普通屏**由本地消费这四个键
  （一屏 = 当前屏幕行数），备用屏程序与实时终端照旧透传 —— 后者仍然拥有它们。**`PageUp`/`PageDown`/
  `Home`/`End` now navigate the local scrollback** when the view is already scrolled back on a normal
  screen; live terminals and TUI apps keep receiving them.
- **拖完滚动条之后键盘也"失联"。** 滚动条不可聚焦，按它会让 Slint 清掉离屏 IME 锚点的焦点；现在按下
  时一并请求归还焦点。**Dragging the scrollbar no longer steals the keyboard focus.**
- **开启鼠标跟踪的 TUI（vim / btop / mc）收不到点击，而本地拖选又被抢走。** 按下不再立刻把点击发给
  远端：先挂着，抬起时若没拖动才当成一次点击发送（press + release）；中途拖出 4px 就转成本地拖选。
  另外我们有两个重叠的触摸层，**最上层那个此前完全没有远端转发**，TUI 点击在它命中的区域里根本到不了
  远端 —— 现在两层走同一套判定。**Mouse presses in mouse-tracking TUIs are held until release**, so a
  click reaches vim/btop while a drag still starts a local selection; the topmost touch layer forwards
  to the remote app as well.
- **macOS / Linux 下把文件拖进 SFTP 列表完全没反应。** 非 Windows 分支一直是个空实现；现在 Windows 之外
  的平台用最近一次指针位置判定落点（Windows 仍问系统拿，因为 OLE 拖放会抑制 `WM_MOUSEMOVE`）。
  **File drag-and-drop onto the SFTP list now works on macOS and Linux** (previously a no-op).
- **`refresh_panes` 期间持着 `RefCell` 守卫重入会 `panic=abort` 直接退出。** 15 个调用点都是
  `&layout.borrow()` 直接把守卫传进去，而 `refresh_panes` 内部会写 Slint 模型，从而同步触发绑定 /
  回调（例如 pane 尺寸变化 → `content-resized`）再回头 `layout.borrow()`。改成先克隆一份布局快照
  再动模型（具名局部变量 —— 写成 `&(*x.borrow()).clone()` 是没用的，临时守卫活到整条语句结束）。
  **`refresh_panes` now works on a cloned layout snapshot**, so re-entrant `layout.borrow()` from model
  callbacks can no longer abort the process.
- **终端列数算得偏大 → 换行错位 / TUI 花屏。** `cell-w` 是 50 字符探针的平均值，逐字符推进误差会随列数
  累积，所以 `term-cols` 留一列安全边距（每行少一列）。**The terminal now reserves one column** to
  absorb per-character advance error in the measured cell width.
- **窗口最后一次调整尺寸可能没被记住。** 以前只在缓存尺寸无效时才落盘，最后一次 resize 还没来得及
  写进 store 就退出的话，下次启动会回到旧的（更小的）尺寸；现在关闭时总是用最终几何落盘（最大化尺寸
  仍排除）。**The final window geometry is always persisted on close.**
- **内置编辑器：大文件拒绝得晚、行数上限偏松。** 改为 8 KB 分块边读边判，行数 / 单行长度 / 控制字符
  一旦越界立刻返回，不再先把 512 KB 整个读进内存；行数上限从 20 000 收到 10 000（我们的行号栏是
  一整个 O(N) 字符串 + 一次全量排版，比原生行号更怕大文件）。**The built-in editor rejects oversized
  remote files earlier** (8 KB chunked scan, 10 000-line limit).

### 变更 / Changed

- **历史 / 快捷命令列表改成单行预览。** 一条历史可能是多行（heredoc、连续命令），而列表行是固定
  28px 高 —— 多行文本以前会溢出到相邻行。现在显示的是压缩后的单行版本（行内空白折叠、行间插
  ` ⏎ `、240 字符截断加省略号）；**回填 / ▶ 运行 / 复制仍然用原始字符串**，换行不会被显示逻辑改坏。
  快捷命令的停靠面板、弹出面板与管理列表同样改用预览。**History and quick-command rows are now
  shown as a single-line preview** (` ⏎ ` between lines, truncated at 240 chars); recall / run / copy
  still use the original multi-line command.
- **编辑器右下角的缩放把手不再用 `"◢"` 字形。** 那个字符在部分系统 / 字体下会画成豆腐块，改成三条
  阶梯矩形，任何字体下都成立。**The editor's resize grip is drawn as rectangles instead of a glyph**
  that rendered as tofu on some systems.

## [0.7.9-beta5] - 2026-09-24

### 变更 / Changed

- **设置页从"叠在主窗口上的覆盖层"改成真正的独立窗口（原生标题栏）。** 这是本轮性能优化的主项，
  也是外观上唯一明显的改动。三条实测驱动的决策：① Slint 1.18 里**嵌套 `Window` 并不创建独立
  窗口**（编译器原话 `Window elements as children do not create separate windows`）—— 只是同一张
  表面的另一个根，主窗口照样被带着重绘，等于白改；② `PopupWindow` 确实是独立 surface，但**无边框**，
  拿不到原生关闭 / 拖动 / 缩放；③ 所以走**独立 root 窗口**（`SettingsWindow::new()`，与 `ProcWindow`
  / `SystemInfoWindow` 同一条路），`no-frame` 留默认 → 三平台都是原生装饰。macOS 上额外用一小段
  AppKit 调用（`standardWindowButton:` + `setHidden:`）隐藏「最小化(黄)」「缩放(绿)」，只留「关闭(红)」
  —— Slint 与 winit 0.30 都没有这个开关（`maximizable` 在 winit 里只是 X11 内部按 `resizable` 派生），
  Windows / Linux 维持平台惯例。顺带把自写的 44px 标题栏、拖动把手、右下角缩放把手、12 个 `ifd-*`
  状态**全部删掉**：旧文件 `ui/interface_settings_overlay.slint`（434 行）整体退休，`app.slint` 净减约
  180 行。面板那圈 **24px `drop-shadow` 也整根消失** —— 原生窗口的边框与阴影由系统合成器画，而高斯
  模糊成本按半径平方涨，它原本是滚动时 GPU 占用最粗的一根。
  **The settings page is now a real top-level window** with native decorations instead of an overlay;
  the 24px dialog drop-shadow and the custom titlebar / drag / resize machinery are gone.
- **设置窗口的观感与主界面同源（内置壁纸、自定义壁纸、遮罩透明度都跟着走）。** 之前它只画一层
  `bg-panel-strong`，而这个 token 的 alpha 是 `min(1.0, panel-alpha + 0.20)` = **1.0 全不透明**，把
  `frost()` 已经做好的"朝壁纸平均色 `wp-tint` 靠拢"整个挡掉了，底下也没有壁纸层 —— 于是只剩生灰。
  现在照 `proc_window.slint` 的合成方式补齐：`window-base` 不透明底 + `if Theme.wallpaper-active :
  Image` 壁纸层 + `bg-panel` 磨砂面板，所以内置的"深灰带蓝 / 浅灰白带蓝"、用户上传的自定义图片、
  以及「壁纸遮罩透明度」滑杆都会同步体现。**The settings window now uses the same background
  composition as the main window** (window base + wallpaper layer + frosted panel).
- **独立窗口带来的"每窗口一份"的坑，以及跨窗口联动。** Slint 的 `Theme` 与 std-widgets 的 `Palette`
  都是**按窗口各自实例化**（不是共享）的，所以：① 设置窗口新增 11 个 `<=> Theme.*` + Rust 侧
  `sync_settings_theme` 逐项同步（含 `is-mac` —— 仓库 `proc_window.slint:169` 早有注释：子窗口里
  `Theme.is-mac` 恒为 false，而设置页的更新频道文案与圆角尺寸都依赖它；以及主题色与 `panel-alpha`）；
  ② 48 个回调转发之后一律**回灌一次**，所以在设置页里切深浅 / 配色时窗口当场跟着变；③ 在**窗口之外**
  改主题的 7 条路径（工具栏深浅开关、外观页各回调、「跟随系统」每 5 秒的自动跟随与随之切换的内置壁纸）
  也顺手回灌；④ macOS 上新映射的第二个窗口**不会自动产生首帧**（表现是"只有标题栏、没有内容，拉伸
  一下才出来"），按 `app.rs` 既有做法在 0 / 50 / 200ms 各请求一次重绘。**Three per-window copies are
  now kept in sync** (Theme, Palette, plus the macOS first-frame redraw workaround).
- **顺带修掉三处连带问题。** ① 「壁纸遮罩透明度」原先只写盘、没应用到主窗口，所以只有设置窗口自己会
  变；现在拖动即实时预览主界面（新增一条**只预览不写盘**的 `preview-wallpaper-overlay` 回调 ——
  因为 `Slider.released` 在拖动时不触发、点按才触发，而写盘又不能每帧做），松手才落盘。② 主窗口关闭
  时设置窗口不会跟着关：未拦截（无活动会话）那条路径直接落到 `EventResult::Propagate`，**根本没有
  `quit_event_loop`**，而独立窗口自己就足以让事件循环继续活着；现在两条关闭路径都会显式收掉设置窗口。
  ③ 删掉了 macOS 的 `macos_terminal_wheel_can_target_terminal` 守卫及其单测 —— 它存在的前提是
  "设置页叠在同一个窗口里"，独立之后反而会让设置开着时主窗口滚不动。**Three knock-on fixes**: the
  overlay slider now previews live, closing the main window also closes the settings window, and the
  obsolete macOS wheel guard is gone.
- 依赖：为 macOS 的按钮隐藏加了 `objc2` + `raw-window-handle`（都已在依赖树里 —— `Cargo.lock` 只多
  一行，所以不增加编译量、二进制也不变大）。

### 修复 / Fixed

- **设置窗口里的"选中态 / 回显"不再滞后。** 独立窗口的属性只是**开窗时从主窗口拷来的一份副本**
  （不像旧的覆盖层那样与主窗口 `<=>` 双向直连），于是"点了推荐色 → 主窗口确实改了
  `term-cursor-choice` → 设置窗口那份没变"→ 色块的 `selected` 永远不高亮，看起来就是"点不中"。
  现在每个转发回调之后都会回灌一批**回显型**属性（光标色与主题色的选中态 / 当前方案名、字体
  索引、壁纸、渲染器、上传与更新状态等 22 项）；刻意**不**包含 `webdav-url` / `username` /
  `password` 这类输入框，免得冲掉用户正在输入、还没提交的内容。
  **The settings window now mirrors reflected state back** from the main window after every
  forwarded callback, so selection highlights and echoed values no longer go stale.
- **调色盘"点一下就关"** —— Slint 的默认关闭策略 `CloseOnClick` 意思是"点任何地方都关"
  （`CloseOnClickOutside` 才是"点外面才关"，见 `i-slint-core/window.rs:990-997`），于是调色盘里
  点一下就被关掉、颜色根本选不中。给 `CursorColorInput` 的 `color-picker` 显式加了
  `close-policy: close-on-click-outside` —— 它是共用控件，所以「光标颜色 / 主题色 / 自定义颜色」
  三个调色盘一起修好。**Colour pickers now close only when clicking outside** (Slint's default
  `CloseOnClick` closed them on any click, so no colour could be picked).
- **光标颜色的推荐色块点不动** —— 三个色块各有各的原因：`#D4D4D4` 在深色档下**正好等于"跟随主题"
  的解析结果**，被"回声"判定（防止程序化回填把跟随主题写死）当成回填而忽略；`#FFFFFF` 是历史
  默认值，存取器会把它归一化成"跟随主题"，点它高亮的是第一项；「跟随主题」本身就是选中状态。
  现在推荐色块走一条**专用回调**（用户点击 = 明确选择，不做回声判定），并把 `#FFFFFF` 从推荐
  色里去掉（它在浅色档下就是"看不见的光标"，本就不该推荐）。
  **The terminal cursor-colour presets now stick**: they go through a dedicated callback that
  skips the "echo" guard, and the misleading `#FFFFFF` preset is gone.

### 门禁 / Gates

- `cargo test` 473 passed；`cargo clippy --all-targets -- -D warnings` 0 告警；debug / release 构建
  启动无异常。性能前后对比见后续提交。


## [0.7.9-beta4] - 2026-09-23

### 新增 / Added

- **彩色输出的解析再快一截：SGR 路径改成单遍 —— 不再"每个 SGR 都把字节流切开"。** 原先 ingest
  在每个 SGR 处切段、逐段重入 `advance`：彩色输出每 64 KiB 有两万多个 SGR，等于每块重入两万
  多次；而切段的唯一目的是两件罕见的事（记录 SGR 53 的 overline 区间、把 SGR 21 改写成 `4:2`）。
  现在按"这一块需不需要停顿"路由：含 53 / 含 21 / 有未闭合的 overline 区间 → 仍走旧的切段路径
  （罕见）；块尾是半截 CSI（含**孤立 `ESC`**）→ 尾部留给下一块、前面单遍喂掉；其余（普通输出、
  彩色日志、`ls --color`）→ **整块一次 `advance`**。判据是新的 `sgr_probe`：`memchr` 驱动、不分配，
  分类规则与 `apply_sgr` 同源（有对照测试，覆盖"颜色分量恰好是 53 / 21"这类陷阱）。顺带修掉一个
  **潜伏的分块 bug**：两个扫描器对"块尾孤立 ESC"的看法不一致时，1 字节分块会把半截 SGR 裸喂进
  解析器、overline 永远闭合不了。实测彩色语料 ingest **1521 → 1310 µs**（相对最初的 2848 µs
  **累计 2.17×**）。**The SGR path is now single-pass** — chunks are no longer split at every SGR
  (that split only existed to track SGR 53 and rewrite SGR 21, both rare), so coloured output goes
  through one `advance` per chunk. Coloured ingest: 1521 → 1310 µs (2.17x vs. the original).
- **终端设置的三处改进。** ① 选**自定义壁纸**（上传的图片）时，光标色默认落到"浅色档的暗色"
  （照片的明暗不可预知，"跟随主题"那套在照片上不成立）—— 只在用户还没自己挑过光标色（配置为空）
  时才动，不覆盖他的选择；② 光标颜色那一行改成与「主题色」同规格：左边一排预设色块（第一项是
  「跟随主题」），下面是自定义取色盘。输入框显示**实际生效**的色号，色块选中态看配置里存的值 ——
  两者本就不同，故新增 `term-cursor-choice`；③ 终端页的字体下拉也加了上传字体按钮（与界面字体
  同一个回调：复制进 `config/fonts`、注册后立即可选、两个列表一起刷新）。
  **Three terminal-settings improvements**: a custom wallpaper now defaults the cursor colour to the
  dark tone, the cursor colour row mirrors the accent row (preset swatches + picker), and the terminal
  font dropdown gained the same upload button as the interface font row.

- **「配色」分区的主题行改名「壁纸」：一个下拉同时管主题与背景图。** 选项 = 跟随系统 / 深色 /
  浅色 + `config/wallpapers` 里上传的图片，右侧一个上传按钮（图片被**复制**进那个目录，重名不
  覆盖）。**深色 / 浅色就是原来的「简约·暗 / 简约·浅」** —— 深浅档与配套的那张内置底图是**同一个
  选择**，不再分两处设置；选「跟随系统」时底图也跟着系统外观走（系统外观变了两者一起变）。上传
  的图片只换图，深浅档保持用户当前的选择。原来的色块版壁纸段与「自定义」上传段（共 153 行）由
  这一行取代；主题色与自定义颜色两行不变。
  **The theme row is now "Wallpaper"**: one dropdown covering both the light/dark choice and the
  backdrop image (the built-ins *are* the old "Meat Light / Meat Dark"), plus an upload button that
  copies images into `config/wallpapers`.

- **「配色」分区改名「壁纸」，并把主题与壁纸合并到一起。** 原来的**色块版**壁纸与「自定义」上传段
  被一个选择器取代：下拉里是「无 / 简约·浅 / 简约·暗 + `config/wallpapers` 里的图片」，右边一个
  上传按钮 —— 与界面字体选择器同一套形状（界面拿显示名、配置存稳定 id，由 Rust 侧纯函数互查）。
  上传是把图片**复制**进 `config/wallpapers`：旧行为是记住原路径，原文件一移走 / 删掉壁纸就失效，
  重名也不覆盖（改成 `<名字> 2.png`）。「主题 / 主题色 / 自定义颜色」三行原样保留，「遮罩」仍是
  下面独立的一段；壁纸功能随之重新开放（两个成对开关置回 true）。
  **界面字体一行也加了同样的上传按钮**：字体文件复制进 `config/fonts`，注册后**不必重启**即可
  选中，终端与界面两个字体列表（以及各自的下标）会一起刷新。
  **The Colours section is now "Wallpaper" and merges the theme controls with the wallpaper feature**:
  a picker listing the built-ins plus everything in `config/wallpapers`, with an upload button that
  *copies* the image into that folder (the old behaviour remembered the original path). The interface
  font row gets the same upload button (fonts are copied into `config/fonts` and registered at once,
  no restart needed).

- **自定义颜色改成完整的 HSV 调色盘**（原来是三行预设色块）：饱和度/明度方块 + 色相条 +
  圆形预览 + HEX 输入 + 预设色块。换算全在 Slint 侧完成（`color.to-hsv()` 给色相 0-360°/饱和度与
  明度 0-1，反向用内建的 `hsv(h, s, v)`）；拖动只改本地状态，**松手时才提交一次** —— Slint 没有
  hex 格式化能力，所以提交走新回调把三个分量交给 Rust 转成 `#RRGGBB`。顺带修掉一个隐患：自定义色
  的"浅色档压深"从 Rust 挪到 `theme.slint`（`accent-custom` + `.darker(0.25)` 现算），否则取色盘
  每提交一次都会在**已经压深过的值**上再压一次，连改几次就越改越暗。
  **The custom colour is now a full HSV picker** (saturation/value square + hue bar + round preview +
  HEX field + preset swatches): conversion happens in Slint via `to-hsv()` / the built-in `hsv()`, and a
  drag only commits once — on release — through a new callback that hands the RGB components to Rust.
  Light-mode darkening of custom colours moved from Rust into `theme.slint` so repeated edits no longer
  compound it.

- **「配色」覆盖到设置页里的各个控件。** 左侧导航选中项、光标形状按钮的选中态改用主题色淡底
  （新增 `Theme.accent-tint`）；**开关改成自绘** —— 原来用的官方 `Switch` 取色走 std-widgets 的
  `Palette.accent-background`，而 fluent 风格里它是**派生属性**（`accentify(#0078D4)`，跟随系统
  强调色），换配色时它是设置页里唯一纹丝不动的一处。自绘版对外语义不变（`checked` 双向绑定 +
  `toggled(v)`），代价是外观/无障碍不再由官方维护；官方若开放强调色可以换回去。
  **The colour scheme now reaches the settings widgets**: selected nav rows and cursor-style buttons
  use an accent tint, and the switch is drawn in-app because std-widgets' accent is a derived
  (unwritable) palette property that always follows the OS accent.

- **终端光标色跟随深浅档：深色档用亮色、浅色档用暗色，切换主题时同步更新（设置页显示也同步）。**
  此前配置里存的是写死的 `#FFFFFF` —— "空串 = 跟随主题"只写在注释里、从未实现，于是浅色主题下
  光标几乎看不见。现在 `terminal_cursor_color` **留空 = 跟随主题**（与界面字体、主题色同一套约定）：
  深色档 `#D4D4D4`（亮）/ 浅色档 `#2D2D2F`（暗）；换主题（手动切、跟随系统变化、还原默认）都会
  重新解析，并同步到设置页的输入框与预览色块。自己填了颜色则以那个值为准、不随主题变；清空即
  回到跟随。旧的 `#FFFFFF` 按"跟随主题"处理 —— 它是默认值，不是"用户显式挑了白"，且不会再被
  程序化回填写进配置。
  **The terminal cursor colour now follows light/dark**: leave the setting empty and it resolves to a
  bright colour in dark mode and a dark one in light mode, re-resolving on every theme change (manual,
  system-follow, or restore-defaults) and syncing the settings page. An explicit colour still wins.

- **新增「配色」分区：主题（跟随系统 / 深色 / 浅色）+ 主题色可以自己挑。** 位于设置 › 外观页
  最上方，三行：① 主题下拉 —— **「跟随系统」现在是实时的**（每 5 秒问一次系统，改了系统外观
  界面几秒内跟着变；仅在偏好为"跟随系统"时才真的去问，`dark_light` 实测 4.8 ms/次 ≈ 0.1%
  单核）；② 一排预设主题色（极光蓝 / 天青 / 松绿 / 靛蓝 / 紫晶 / 品红 / 石墨）；③ 自定义
  颜色（任意 `#RRGGBB`，`#RGB` 简写自动展开，非法值标红且**既不应用也不持久化**）。
  **预设色是照着终端客户端挑的，不是照抄别家**：绕开红 / 橙 / 琥珀（与 `danger` / `warning`
  撞车 —— 主色一红，按钮就和"删除 / 警告"分不清），绿色只留深松绿（与 `success` 的亮薄荷拉开
  明度），石墨是低饱和档（终端里花花绿绿的 ANSI 输出才是主角，主色不该抢戏）；每个预设在深浅
  两档**各有一个取值** —— 同一个 hex 两档通用，必然有一档发灰或对比度不够。换深浅档时主题色
  会按新档位重新解析（自定义色在浅色档自动压深 25%，浅底上才读得清）。
  配置新增 `appearance.accent`："" = 出厂默认 / 预设 id / `#RRGGBB`，老配置不受影响。
  **壁纸相关分区（壁纸 / 自定义上传 / 遮罩）暂时隐藏** —— 主题色完全由「配色」决定，不再由
  壁纸派生；代码一行不删，把 `appearance.slint` 里的 `wallpaper-enabled` 置回 `true` 即可恢复。
  **New "Colours" section** in Settings › Appearance: theme (system / dark / light, with live
  "follow system" polled every 5 s) plus the accent colour (7 presets or any `#RRGGBB`). The
  wallpaper sections are hidden behind a single `wallpaper-enabled` switch. Each preset ships a
  dark and a light variant, and the set avoids hues that clash with the danger/warning colours.

- **压测脚本收进仓库**（`scripts/flood-test.sh`）：9 种压力逐段跑，每段打印「纯产生 / 终端内 /
  终端额外」三个数 —— 用来量化 `seq` 刷屏 / `cat` 大文件这类场景，与 `RUDDER_FLOOD_COLOR=1`
  的 `flood_profile` 配套。**Added the flood-test script to the repo** (`scripts/flood-test.sh`).

### 修复 / Fixed

- **设置页里现在直接显示"实际生效的颜色"，并修好回填把选择写死的问题。** 光标颜色与自定义颜色
  两个输入框回填的都是**当前真正生效的色号**（预设主题色也给具体 `#RRGGBB`，跟随主题时给解析
  结果），切深色 / 浅色 / 跟随系统时输入框与预览色块都会同步更新。为此加了「回声」判定：输入框
  显示的就是我们回填的值，Slint 的 `changed` 会把这次回填也报上来 —— 若不区分，预设主题色会被
  固化成自定义色、光标色的"跟随主题"会被写死成一个具体颜色。判定**两档都认**（设置页是打开面板
  时才创建的，`changed` 可能晚于回填、期间深浅档已翻过一轮）。另外外观页「还原本页默认」也会按
  还原后的深浅档重新解析光标色。
  **The settings pages now show the colour that is actually in effect** (presets display their concrete
  `#RRGGBB`, "follow theme" shows the resolved value), updating live when the theme changes. An "echo"
  check keeps that programmatic feed-back from being mistaken for a user edit — otherwise a preset
  would be frozen into a custom colour and "follow theme" into a hard-coded one.

- **修掉三处配色问题：浅色主题下窗口底色仍是深的、主题色只作用于一部分界面、「默认蓝」找不回来。**
  ① **壁纸分区隐藏后，壁纸现在被真正停用** —— 此前只藏了界面，配置里默认的 `builtin:dark` 仍在给
  窗口压一层深色底（壁纸盖住 `window-base`、面板再磨砂叠上去），于是"选了浅色，面板是浅的、窗口
  底色还是深的"，浅色主题永远调不亮；`apply_wallpaper` 现在整体按"没有壁纸"处理，开关与 Rust 常量
  由 `wallpaper_switch_matches_ui` 测试钉住。② **换配色时标签页 / 工具栏也跟着变**：活动标签底色
  原先取的是壁纸派生色、工具栏"面板正开着"的常亮态原先是中性灰，现在都走主题色（新增
  `Theme.accent-tint`）；SFTP 选中行等原先写死的蓝也一并换掉。③ **色表第一条就是「默认蓝」**
  （Rudder 一直以来的出厂色），并在色块右侧显示当前方案名；老配置里的 `aurora` 自动归到它 ——
  与出厂色本来就是同一个颜色。新增一致性测试：色表 ↔ `theme.slint` 的 `accent-default`、壁纸开关
  ↔ Rust 常量，防止"色块是蓝的、界面不是"这类无人会查的分叉。
  **Three colour fixes**: the wallpaper is now actually disabled (hiding its section left the default
  `builtin:dark` still darkening the window, so light mode only turned the panels light), the active
  tab and toolbar "panel is open" states follow the accent instead of wallpaper-derived / neutral
  grey, and the scheme list now starts with **Original** (the factory blue, with the current scheme
  name shown next to the swatches).


## [0.7.9-beta3] - 2026-09-22

### 修复 / Fixed

- **彩色刷屏时客户端会崩溃（`0.7.9-beta2` 引入）。** `scan_csi_sequences` 从"逐字节扫描"
  改成 `memchr` 跳转时**丢了循环上界** ✗：`ESC` 后面不是 `[`（OSC 引子 `ESC ]`、`ESC 7`
  这类）会 `i += 2` **一步跨过块尾**，下一轮 `&bytes[i..]` 直接越界 panic
  （`range start index 32769 out of range for slice of length 32768` —— 32768 就是读缓冲大小）。
  正式构建 `panic = "abort"`，所以表现为**直接闪退** ✗。已恢复 `i < bytes.len()` 上界，
  并补两条回归测试（块尾是 `ESC` / `ESC ]` / 32 KiB 块尾截断 + 未结束 CSI 仍交给调用方缓存）。
  **Fixed a crash on coloured output in `0.7.9-beta2`**: the memchr rewrite of
  `scan_csi_sequences` lost its loop bound, so an `ESC` not followed by `[` at the end of a
  read chunk advanced past the slice and panicked (abort → instant quit).

## [0.7.9-beta2] - 2026-09-22

### 变化 / Changed

- **彩色输出（彩色日志 / `ls --color` / diff）的解析快了约 1.9 倍。** 每个 SGR 序列原先都要
  重走一遍"重建参数表"（4 次堆分配 + 一次整串重拷）—— 彩色输出每 64 KiB 有两万多个 SGR，
  这里成了热点（实测 ingest 2848µs/块，无色只要 303µs）。现在参数里**既没有 53 也没有 21**
  时直接原样喂给解析器（此时重建结果与原文逐字节相同，等价），并把 CSI 扫描从逐字节改成
  `memchr` 跳 ESC。实测 ingest 1521µs/块，30 万行总耗时 645ms → 351ms。
  **Parsing coloured output is ~1.9x faster**: the SGR path skipped the parameter rebuild whenever
  the sequence contains neither 53 nor 21 (the rebuilt bytes are identical then), and CSI scanning
  now jumps ESC-to-ESC with `memchr`.

- **系统状态侧边栏：空闲 CPU 降到 1/12.7**（实测 debug 构建静置 20 s：单核 **24.15% → 1.90%**；
  空闲帧率 **15 fps → 1 fps**；release 构建 + 真实配置另测 **0.06%**）。根因是三条 CPU/内存/交换进度条：`animate width spring` 的输入是
  1 Hz 采样，动画**每秒被重新触发**，而 Slint 一次重绘 = **重画整个窗口**（不做局部重绘；侧栏也
  不走终端那套 30 Hz 节流）—— 于是"空闲"时整窗每秒被重画十几次。现在条宽**不做动画**（仪表不是
  交互元素，跳变只 1 个百分点），并跟**取整后的百分比**走。
  另外三处"每秒全量重建模型"（上下网络曲线、磁盘列表、网卡下拉）改成就地写 —— 磁盘那 9 个不
  刷新的 tick 现在**一次通知都不发**；`SystemSnapshot.disks` 改 `Arc<[_]>`，挂载点字符串只在真
  刷新那一轮生成。侧栏每趟多了一行观测日志（`RUST_LOG=rudder::perf=debug`）。
  动画并未完全取消：**变化 ≥10 个百分点**时才出弹簧（空闲时 1% 级别的抖动直接跳到位）。
  **The system-status sidebar now idles at ~1/12 of its former CPU** (debug build, 20 s idle:
  **24.15% → 1.90%** of one core; idle frame rate **15 fps → 1 fps**): the three CPU/memory/swap
  gauges used to restart a spring animation every second, and every animation frame repaints the
  *whole* window. They no longer animate. Three per-tick model rebuilds (network curves, disk
  list, NIC list) were also switched to in-place writes.

- **文档里的旧名 `meatshell` 全部改为 `rudder`**（英文 README / CONTRIBUTING / 两份发版文档 / 图标
  脚本）：下载与运行说明（`rudder-*` 包、`rudder.exe`、`rudder.app`）、配置路径、`rudder --version`
  校验、Issues 与 Releases 链接。
  **Old `meatshell` name replaced with `rudder` throughout the docs.** 上游致谢（"fork of
  yituorou/meatshell"）、内嵌字体名 `Meatshell Mono`、以及 CHANGELOG 里的历史记录按原样保留。

- **新增性能观测点与压测工具**（只在调试/测试构建里生效，正式运行不打印）：
  终端每帧记「重建/复用」行数、侧栏每趟记采样耗时与模型写次数，都用
  `RUST_LOG=rudder::perf=debug`；另有 `flood_profile` 压测
  （`cargo test --release -- --ignored --nocapture flood_profile`，`RUDDER_FLOOD_COLOR=1`
  可切彩色语料），用来量化 `seq` 刷屏 / `cat` 大文件这类场景。
  **Added perf observation points and a flood benchmark** (debug/test builds only).

### 修复 / Fixed

- **README 里 Windows / macOS 的配置路径写错了。** 实际是 `ProjectDirs::from("dev", "rudder",
  "rudder").config_dir()`：Windows 为 `%APPDATA%\rudder\rudder\config\`、macOS 为
  `~/Library/Application Support/dev.rudder.rudder/`（Linux 的 `~/.config/rudder/` 原本就对）。
  此前两处分别写成了 `%APPDATA%/rudder/` 与 `Application Support/rudder/`。
  **Fixed the Windows / macOS config paths in the README** (they are `%APPDATA%\rudder\rudder\
  config\` and `~/Library/Application Support/dev.rudder.rudder/`).

## [0.7.9-beta1] - 2026-09-21

### 新增 / Added

- **切回「正式版」时会提示"可切换到旧版本"。** 本机跑 `0.7.9-beta1` 这类测试版、而正式版最新是
  `0.7.9` 时，按「带 beta 的比同号正式版新」的约定，两者一比只会得出"已是最新版本" —— 于是
  切回正式版的用户永远回不去。现在：「正式版」通道上发现目标版本**低于**本机时，弹的是
  **「可切换到旧版本」**（警示色图标、按钮写「下载并切换」、说明区照旧是中英对照 CHANGELOG）；
  而且**切换更新通道本身**也会立刻按新通道查一次（复用设置里「立即检查」那条链路，结果就地
  显示 + 弹对话框）。`beta` / `all` 通道不给降级提示 —— 它们的语义就是"要更新的"，本机跑着比
  线上一切都新的自编译版本时，在那两个通道上弹降级只会莫名其妙。启动时的自动检查也不弹降级
  （否则每次启动都来一次），它只在用户**主动**切通道或点「立即检查」时出现。
  **Switching back to the stable channel now offers an explicit downgrade prompt** — when the
  newest stable release is *older* than the running build (e.g. `0.7.9-beta1` → `0.7.9`), the
  update dialog says "Older version available" with a "Download & switch" button. Switching the
  channel itself re-runs the check immediately; only the `stable` channel offers a downgrade, and
  never during the silent startup check.

- **「自动更新」对话框**（取代原来的顶部横幅）：发现新版本时弹出，展示 **当前版本 → 新版本**、
  通道徽章（正式版 / 测试版），以及**中英对照的发布说明** —— 取自该版本在 `CHANGELOG.md` 里的
  那一段（取不到才退回 release 正文），清洗 Markdown 后放进一块**常驻、可上下滚动**的区域，
  取不到就显示一行灰字提示。承载「立即更新 → 重启」全过程（进度条 + 状态行）；失败给一句本地化
  的话，并保留「打开发布页」兜底。自动检查（启动时）与设置里的「立即检查」两条路径都会弹它。
  **The in-app update prompt is now a modal dialog** (replacing the top banner): current → new
  version, the channel badge, and the **bilingual release notes pulled from that version's section
  of `CHANGELOG.md`** (falling back to the release body) in a scrollable box — plus the full
  download / install / restart flow.

- **「新版本提示」页补齐四项**：自动检查更新 / **检查频率**（下拉：每次启动 / 每天 / 每周 /
  每月 / 每半年 / 每年）/ **更新通道**（正式版 / 测试版 / 全通道）/ **上次检查时间**。
  通道语义：正式版只提示正式版；测试版只提示测试版（`-betaN` 等）；全通道两者都收，按版本取最新 ——
  **同号的 `-betaN` 比正式版新**（测试版是正式版发布之后、在其上继续做出来的构建，与旧的 `-fixN` 同源）。
  频率按"距上次检查"节流（每次启动 = 不节流）。页面刻意不写行内说明，只有「上次检查时间」
  一行把**实时状态**放在说明位（为空时自动收起）；开关标签写明「启动时」（检查只发生在启动时，
  改动下次启动生效）。「立即检查」失败时给一句本地化提示（完整错误链进 `error.log`），
  发现新版本时带上版本号。
  **The update page now has a check-frequency picker, an update-channel selector
  (stable / beta / all) and a “last checked” timestamp.**

### 修复 / Fixed

- **设置面板打开时点不到更新提示。** 原横幅挂在主窗口的内容层里，而设置面板是**最后挂载**的全窗
  模态遮罩 —— 层序上谁在后面谁盖住谁，横幅于是被整块吞掉。改成对话框并挂在遮罩之后（`app.slint`
  的最后一个子元素），这个层序问题从根上没有；对话框自身常驻 + `opacity` 过渡（不用 `if` 包着，
  避免 `#323/#343` 那类闪退），关闭态不吞点击。
  **The update prompt was unclickable while Settings was open** — the settings overlay is mounted
  last and covered it; it is now a dialog mounted *after* that overlay.

- **macOS：双击标题栏还原时的"回弹"修好了（0.7.9 起就存在）。** 给交通灯让位的那块留白区里，
  双击本来就由 **AppKit 自己**处理 —— 它把窗口 zoom 到屏幕大小、还原时回到缩放前的尺寸
  （`standard_frame`），两个方向都对。我们额外挂的那处"只处理双击"的 TouchArea 会在系统做完
  之后再 toggle 一次，于是表现为"第一次能最大化、第二次回弹一下又重新最大化"。
  现在把那处自绘双击整个去掉，手势完全交给系统（顺带也不再和系统抢指针，拖拽依旧原生）。
  **Fixed: macOS double-click restore bouncing back** — the traffic-light inset strip added its own
  double-click toggle on top of AppKit's, so restoring immediately re-maximised. The strip now
  leaves that gesture entirely to the system.

### 变化 / Changed

- **中间版本改名：`-fixN` → `-betaN`。** 还没到正式版的构建以后一律用 `0.7.9-beta1` /
  `-beta2` 这类 tag，排序上**晚于（新于）同号正式版**（`0.7.9-beta1 > 0.7.9`）—— 与旧写法
  `-fixN` 一致（`0.7.7-fix1 > 0.7.7`）：两者都是"正式版发出去之后、在其上继续做出来的构建"。
  老 `-fixN` tag 仍认得、不影响老用户，只是不再产生新的。更新检查按这个顺序比较，所以选
  「测试版」/「全通道最新版」的用户能收到 beta，而用测试版的人切回「正式版」时会被提示
  "可切换到旧版本"。
  **Intermediate builds are tagged `-betaN` instead of `-fixN`** — like the old `-fixN`, a beta
  sorts *after* its base version (`0.7.9-beta1 > 0.7.9`), so testers actually receive it.
- **Linux 构建改在 Ubuntu 24.04 上做**（主矩阵 + 质检门一起上移）：主力产物的 glibc 底线随之
  抬到 **2.39**，更老的发行版请下载 `-glibc228` 变体（Debian 10 容器构建，glibc ≥ 2.28）。
  **Linux builds now run on Ubuntu 24.04**, raising the main artifacts' glibc floor to 2.39.
- **macOS 发布作业改用 macOS 26 镜像 + Xcode 26.6，Rust 提到 1.98.1**（`af31259`）。显式钉住 Xcode
  版本，免得将来镜像换默认版本时构建悄悄变味；**不要切到 macOS 27** —— 它的 dyld 校验更严，会
  拒收 release 档 proc-macro 的 `.dylib`（`mis-aligned LINKEDIT string pool`），构建会死在
  `slint` 上（Rust 1.98.1 起缓解，但镜像本身还没 GA，等它 GA 且实测通过再切）。
  **macOS release jobs now run on the macOS 26 image with Xcode 26.6 pinned and Rust 1.98.1**
  (`af31259`). Do **not** move to macOS 27 yet — its stricter dyld rejects release-profile
  proc-macro `.dylib`s and the build dies inside `slint`.

## [0.7.9] - 2026-09-19

### 新增 / Added

- **渲染器简化为「GPU / 软件」两档，三平台一致。** 设置 → 界面 → 渲染 只剩两项：`GPU`
  （FemtoVG 走 wgpu —— macOS=Metal、Windows=D3D12、Linux=Vulkan）与 `软件`。**OpenGL 渲染器
  整套退役**（Skia 渲染器一并下架），GPU 路径统一走 wgpu；Windows / Linux 首次启动会**自动探测**
  （这台机器有没有真 GPU、femtovg 能不能真渲染出一帧），结论写进配置，之后按配置启动。
  **Renderer choice is now just GPU / software on all platforms** — the OpenGL and Skia
  renderers were removed, and Windows / Linux probe once on first launch.

### 变化 / Changed

- **静置常驻内存 198MB → 100MB。** 用户字体目录里是 20MB 级的 CJK 字体（5 个 ≈ 99MB），以前整份
  读进内存常驻；现在改用 mmap 注册，只有真正用到的页才驻留，系统也能随时回收。
  **Idle memory dropped from ~198MB to ~100MB** — user fonts are memory-mapped instead of read
  into the heap.

- **终端刷屏吞吐大幅提升。** 相邻同属性单元格合并成一个绘制片段（绘制项数降一到两个数量级）、
  每帧改为增量写模型、行与回滚缓存修正（高亮行不再每帧重跑全部规则）、不含 ESC 的输出块走快速
  路径、查找导航改为按方向扫描、单元格文本零堆分配；刷新节奏改为**跟随显示器刷新率**（60 / 120 /
  144Hz 各自对齐，不再固定 30Hz）。
  **Much faster terminal output** — merged draw runs, incremental model writes, cache fixes, a
  fast path for escape-free output, and the frame interval now follows the display refresh rate.

- **诊断日志不再默认刷屏。** 逐键打印的 `[KEY_DIAG]`（Shift / Backspace / IME 标记）从 `info`
  降到 `debug` —— 正式版不再每按一次键就往 stderr 写两行；需要时用 `RUST_LOG=debug` 打开
  （`error.log` 那条 `warn` 通道不受影响）。顺带清掉未使用的 `system-tray` 特性（依赖里少掉
  `ksni` / `async-channel` 两个包）与几处确认无用的死代码。
  **[KEY_DIAG] per-key diagnostics moved from info to debug** — release builds no longer log on every
  keystroke; use `RUST_LOG=debug` when diagnosing. The unused `system-tray` feature and some dead
  code were removed as well.

### 修复 / Fixed

- 回看时"文本相同、样式不同"的行不再显示旧样式；退出全屏程序（vim / btop 等）后高亮不再丢失；
  改变窗口大小后不再复用按旧列宽算出的缓存；渲染闸门卡住时会自愈（不再出现"某个标签页再也不刷新"）。

### 注意 / Notes

- **内存画像**（macOS 实测）：静置 ≈100MB；打开一个会话后 ≈210–235MB —— 差量几乎全在 GPU 侧
  （交换链纹理、管线对象、字形图集），窗口失焦空闲后系统会回收其中一部分。切「软件」档可让这部分
  接近 0，代价是滚动与动画的 CPU 占用。
  **Memory profile** (measured on macOS): ~100MB idle, ~210–235MB with one session open — the
  difference lives on the GPU side; the software renderer trades it for CPU.
- **只有 OpenGL、没有 D3D12 / Vulkan 的老 Linux 机器**会落到软件渲染（设置里可直接选）。
- **逃生口**：GPU 档在某台机器上表现异常时，可用 `SLINT_BACKEND=winit-software ./rudder` 启动，
  或把配置里的 `appearance.renderer_mode` 设为 `"software"`。
- `--probe-renderer=<mode>` 的取值随矩阵变化：Windows / Linux 用 `wgpu` / `software`，
  macOS 用 `femtovg-wgpu` / `software`。


## [0.7.8-fix5] - 2026-09-18

### 修复 / Fixed

- **修复：双击标题栏最大化又回来了，拖动同时保留。** 上一版把 `WindowMoveArea` 摆到双击区
  **上面**才修好拖动，但它会把指针**抓走**（ForwardAndInterceptGrab），双击的第二下到不了
  双击区 —— 拖动好了、双击没了。两种先后顺序各丢一个功能，说明 `WindowMoveArea` 在这套
  自绘标题栏上替代不了手写实现。现在恢复原来那套"上膛 + 6px 阈值"的 TouchArea：按住不动仍
  满足 `double-clicked`，拖过 6px 才交给系统移动（并照旧补一次合成的指针释放给 Linux 的
  WM / 合成器）。**Fixed: double-click to maximize works again while dragging is kept** —
  `WindowMoveArea` takes the pointer grab, so the second click never reached the double-click
  area.

### 改进 / Improved

- **渲染档位的说明压成一句**：*默认使用软件渲染；自动模式在有 GPU 的情况下会使用 GPU。*
  （英文同义一句。）不再罗列虚拟机与回退细节。**The rendering hint is now a single sentence.**

### 内部 / Internal

- 恢复 `WindowTitleBar` 的 `armed-drag` / `drag()`，以及三个窗口（主窗口 / 进程 / 系统信息）
  的 `win-drag` 接线；`WindowMoveArea` 从标题栏移除。
- 守卫测试改为盯住真正的不变量：标题栏必须保留 `armed-drag` 与 `> 6px` 阈值，且不得再出现
  `WindowMoveArea {`（这条教训是四次发版换来的：fix1/fix2 丢拖动，fix3/fix4 丢双击）。
- 测试 **431 passed**；`cargo clippy -D warnings` 与 `cargo check --all-targets` 均 0 警告。


### 修复 / Fixed

- **"自动"渲染模式现在真的会回退**（Windows）。以前"自动"等于 Slint 的自动选择 = femtovg
  (OpenGL)，而 Slint 自己的回退只覆盖"渲染器工厂返回 `Err`"这一种情况 —— femtovg 的 GL
  上下文是**延迟**创建的，虚拟机里工厂照样成功、失败发生在**首帧**，回退链根本跑不到，
  表现就是**选了"自动"就再也打不开窗口**。现在"自动"在启动时用一个**子进程真渲染一帧**来
  探测 GPU：通过就用 GPU，不通过（退出码非 0，含 panic / abort）就用软件渲染，并把结论写进
  日志。**Automatic renderer mode now really falls back**: a child process renders one
  off-screen frame to probe the GPU before deciding.

### 改进 / Improved

- 设置页重新列出**"自动"**（上一版误把它删掉了）。Windows 的**默认仍是软件渲染**，"自动"
  作为可选项保留，语义即下面这条。**The Automatic entry is back;** the Windows default
  stays software.
- **"自动"只探测一次，并把结论写进配置。** 选"自动"之后的**第一次启动**会探测 GPU：
  **有 GPU 就写 `gpu`，没有就写 `software`**；之后每次启动直接读配置、**不再探测**
  （省掉约一秒的等待）。设置页会如实显示落到的那一档；想重新探测（换了机器、装了显卡驱动）
  就再选一次"自动"。**Automatic now probes once and stores the result in the config** —
  later launches read it directly and skip the probe.

### 内部 / Internal

- 新增 `--probe-renderer=<mode>`：用指定渲染器起一个**屏幕外**的 16×16 窗口，渲染一帧后退出，
  退出码即结论（`src/app/window.rs::run_renderer_probe`；探测窗口 `RendererProbe` 在
  `ui/app.slint`）。探测子进程显式指定 `SLINT_BACKEND`，以免受外部环境影响。
- 新增 `window::resolve_auto_renderer_mode`（启动时调用，位于 `ConfigStore::load()` 之后、
  建窗口之前）与纯函数 `auto_renderer_for(probe_ok)` —— 后者把"探测结果 → 配置取值"这条契约
  钉进测试（通过写 `gpu`、不通过写 `software`），免得只靠人肉观察。
- 探测只改 `appearance.renderer_mode` 一个字段；显式设置 `SLINT_BACKEND` 时不动配置。
- 测试 **432 passed**；`cargo clippy -D warnings` 与 `cargo check --all-targets` 均 0 警告。

## [0.7.8-fix3] - 2026-09-18

### 修复 / Fixed

- **修复：Windows 与 Linux 上拖动标题栏无法移动窗口**（`fix1` / `fix2` 都有，双击最大化却是
  正常的）。根因是**声明顺序**：双击用的 `TouchArea` 排在拖动区 `WindowMoveArea` 之后，而
  Slint 里后声明的兄弟在更上层、命中测试也先到它 —— 拖动区于是**永远收不到按下**。现在把拖动区
  移到双击区之后：它的过滤器会把按下转发给下层，双击照旧生效，位移超过阈值才接管并交给系统。
  macOS 不受影响（那边是原生标题栏，拖动一直由系统完成）。**Fixed: dragging the title bar did
  nothing on Windows and Linux.** The double-click `TouchArea` was declared after the
  `WindowMoveArea`, and later siblings sit on top, so the drag area never saw the press.
- 顺带加了一条**源码顺序测试**盯着这个坑（编译器看不出顺序错误），并附该判据的反向自证。

### 改进 / Improved

- **Windows 默认改用软件渲染。** 旧默认值 `auto` 会先尝试 GPU，在虚拟机里常常**直接打不开
  窗口**；现在 Windows 以软件渲染为默认，且老配置里存的 `auto` 也一并按软件渲染处理 —— 不用
  手动改配置，设置页相应地不再列出"自动"那一档，下拉框如实显示"软件"。需要 GPU 时仍可手动选。
  **Software rendering is now the default on Windows**, including for configs that still
  store the old `auto` value.

### 内部 / Internal

- 测试 429 → **431 passed**（新增顺序守卫与其反向自证各一条）；`cargo clippy --all-targets
  -D warnings` 与 `cargo check --all-targets` 均 0 警告。


## [0.7.8-fix2] - 2026-09-18

### 新增 / Added

- **动画改用物理弹簧曲线（Slint 1.18 的 `spring`）。** 位移与尺寸类动画 —— 侧栏折叠、
  欢迎页尺寸、占用率条、对话框出现、更新横幅、SFTP 面板 —— 在**目标值中途被改变**时会
  保留当前速度继续走，不再从头重启：连点折叠按钮、拖动窗口改变面板宽度时手感明显更连贯。
  回弹量集中在一处（`AnimationSettings.spring-settle()`），觉得太弹可一行调小。
  **Physics-based spring easing for movement and size animations** — they keep their
  velocity when the target changes mid-flight instead of restarting from zero.

### 改进 / Improved

- **系统信息面板改为增量更新。** 进程列表与 CPU / 内存 / 网络 / 磁盘等表格每轮刷新只写
  真正变化的行，不再整表重建（以前每一行都被当成新行重建，行内状态与悬停全部重来）。
  **Incremental model updates for the sidebar system panels.**
- **输入框不再被系统输入法自动大写 / 纠错 / 补全。** 全部 26 个输入框（命令栏、搜索、
  路径、主机名、端口、口令…）都显式告诉平台输入法"别改我写的内容" —— 中文输入法与
  命令输入受益最明显。**No more auto-capitalization, auto-correction or auto-completion
  in any text field.**
- **多行说明与提示的行距按字体自然行高缩放**（19 处），长提示最多 3 行、设置页描述 2 行、
  快捷命令名 2 行；错误消息与状态文本**不限制行数**，避免截断你需要读的内容。
  **Comfortable line spacing for multi-line text, with sensible line caps.**

### 内部 / Internal

- 采纳 Slint 1.18 的新语法：`VecModel` 的 `push` / `remove` / `insert`、`max-lines` /
  `line-height-factor` / `input-method-hints`。
- 测试 427 → **429 passed**（新增两条「只写变化的行」与「尾部增删」的回归测试）；
  `cargo clippy --all-targets -D warnings` 与 `cargo check --all-targets` 均 0 警告。
- **本次特别适合 Windows 实测**：无边框窗口的标题栏拖动 / 双击最大化 / 窗口按钮改由
  `WindowMoveArea` 接管是 `0.7.8-fix1` 的改动，与本次的弹簧动画一并复验最省事。


## [0.7.8-fix1] - 2026-09-18

### 修复 / Fixed

- **升级到 Slint 1.18，顺带拿到一批上游修复。** 长文本的布局与渲染更快；深层嵌套控件的
  可见性检查从指数级耗时恢复正常；带 `drop-shadow` 的元素不再每帧重绘。交互上：命令栏、
  设置里那些**文本会被程序改写**的输入框不再出现光标错位与撤销崩溃，跨换行上下移动光标
  不再卡住；弹窗修正了尺寸变化时的偏移、从重复元素里重启定时器、以及基类与派生类弹窗
  共享开关状态；下拉框写入当前值现在会选中匹配项；滑块停在两端时不再重复触发 `changed`；
  滚动区没有可平移内容时会把按下事件立刻交给下层。平台相关：Windows 死键（重音符号）恢复
  正确的组合输入、按住键的重复事件带上 `repeat` 标志、macOS 原生标题栏不再空白、旧版 macOS
  启动崩溃修复。**Upgraded to Slint 1.18** — faster text layout and a batch of upstream fixes
  for text inputs, popups, combo boxes, sliders and window input.
- **无边框平台（Windows / Linux）的标题栏拖动改由 Slint 接管。** 原先是自己实现的一套状态机：
  按下后位移超过 6px 才交给系统移动窗口，之后还得补一次指针 ungrab（不这么做双击最大化就
  永远派发不到）。现在用 1.18 的 `WindowMoveArea` —— 拖过阈值才开始移动、单击不接管指针、
  子元素照常收到事件。窗口缩放保持原样（1.18 没有对应的原生元素）。
  **Custom title bar dragging now uses Slint's `WindowMoveArea`.**

### 内部 / Internal

- Slint 1.17.1 → **1.18.0** 的适配：`unstable-fontique-010` → `-011`（fontique 0.10 → 0.11）、
  62 处 `Flickable.viewport-*` → `content-*`（旧名在 1.18 里是弃用别名）。
- 1.18 的"绑定环编译期报错"与"回调被多次双向别名"两条新检查没有触发（294 处 `<=>` 全过）。
- macOS 构建会把 `wgpu` 一并编进来（`renderer-skia` 的默认 features 含 `wgpu-30`）：
  **编译时间略涨，但发布二进制体积不变（38 MB）**。
- 测试 **427 passed**；`cargo clippy -D warnings` 与 `cargo check --all-targets` 均 0 警告。


## [0.7.8] - 2026-09-17

### 修复 / Fixed

- **修复：反复收起、展开状态信息侧边栏后，SSH 连接会断开。** 收起侧栏原本会关掉两条远端监控
  通道、展开时再重新打开，于是每次收展都要在会话里开关一次通道；反复多次之后，服务端会把主
  终端通道一并断开。现在监控通道随会话只开一次、之后不再关闭：收起只是停止解析，数据照常读走
  （免得服务端发送窗口被填满），展开时把暂停期间最新的一份数据直接显示出来，不必等下一拍。
  **Fixed: SSH dropped after repeatedly collapsing and expanding the resource sidebar** —
  the monitor channels are opened once per session now; collapsing only pauses parsing.

- **修复：设置 → 终端里自定义高亮规则行的排版。** 行里只写了高度、没写内容的位置，内容于是按
  自己的高度排版并撑出行高：分隔线看着像穿过行中间，右侧的开关和删除按钮也被挤到行外。现在行内
  每个元素的尺寸和位置都写清楚了，分隔线固定画在行尾。设置 → 布局里 WSL 列表的同类写法也一并
  改了。**Fixed the layout of a custom highlight rule row** — the divider crossed the row and
  pushed the switch and delete button outside it.

- **修复：WebDAV 上传 / 下载会把界面冻住。** 请求原来在界面线程里直接发：NAS 掉线时超时
  20 秒、失败还要逐级重试，这期间点什么都没反应。现在请求在后台线程跑，界面全程可用，点下去
  先显示「正在上传…/正在下载…」。**Fixed: WebDAV upload / download froze the UI** —
  the request runs off the UI thread now.
- **修复：WebDAV 口令不再回填到界面。** 设置 → 同步里以前会把已存口令显示在口令框里（等于把
  明文复制进界面层）。现在口令框留空即沿用已存口令，保存 / 上传 / 下载后自动清空，占位文案也
  写明「留空表示不修改」。**The stored WebDAV password is no longer echoed into the UI** —
  leave the field blank to keep it.
- **修复：跳板机 id 前后带空格会让它被静默跳过。** 以前判空用 `trim()`、查表却用原始串，配置里
  写成 `" b "` 的跳板机会匹配不到任何会话，于是**直连目标机**（本该经跳板机的连接绕开了跳板机，
  界面也没有任何提示）。现在 id 统一归一后再用。**Fixed: a padded jump-host id silently
  bypassed the jump host.**
- **修复：分组名前后带空格会连空白一起存进配置。** `" Prod "` 现在会存成 `"Prod"`，
  `" default "` 也按「移出分组」正确处理（以前会变成一个名叫 `" default "` 的新分组）。
  会话编辑弹窗里手打的组名同样归一。**Group names are trimmed before saving.**
- **加固：密钥与配置文件的权限、落盘。** `secret.key`、配置临时文件改为**创建时即 0600**
  （以前是先按 umask 建、之后再 chmod —— 中间那段时间别的本地账户可读），主文件写入补
  `fsync`，掉电不再可能留下一个 0 字节的 `sessions.json`。临时目录（配置回落、自更新暂存、
  SFTP 外部编辑）改用随机名 + 0700 + 创建即独占，避免在共享机器上被别人预占。
  **Hardened file permissions and durability** (owner-only from creation, fsynced writes,
  private temp dirs).
- **加固：命令历史不再明文落盘。** 历史里常有 `mysql -p…` 这类自带口令的命令，现在与凭据一样
  加密存储；旧文件照常读入，下次保存时自动加密。**Command history is encrypted at rest.**
- **修复：监控通道失效后会话不再假死。** 资源 / 进程两条辅助通道若中途没了数据，以前那个会话
  会一直卡着（点什么都没反应）；现在 10 秒没有数据就自动重开。**Fixed: a stalled monitor
  channel no longer leaves the session wedged.**
- **修复：写盘失败不再静默丢弃。** 设置写盘失败以前被直接吞掉（用户以为改动保住了，重启才发现
  没存上，日志里也没有线索），现在会记进日志。**Write failures are logged instead of being
  silently dropped.**

### 内部 / Internal

- **UI 拆分收尾。** `ui/app.slint` 从 3969 行降到 2334 行：又拆出快捷键弹窗、设置覆盖层、两个
  标题栏块、侧栏正文、重命名会话等组件。重型界面块现在都在各自文件里，并显式声明自己需要的状态
  与动作；窗口主体里按几何算坐标的几块（侧栏、快捷面板）保持原样 —— 改成布局需要在四个方向各
  实例化一次，代价大于收益。
- 删掉一个没有引用的重复实现 `ui/quick_panel_frame.slint`。
- **覆盖层不再销毁重建。** 各弹窗 / 覆盖层原来用 `if 条件 : 元素` 包着（关闭即销毁、打开即重建），
  Slint 在事件处理途中释放元素会让后续的点击 / 拖动落空。现在改为常驻 + `visible` / `opacity`
  控制，折叠面板的淡入淡出动画也回来了。
- **清理拆分残留。** 扫掉 8 处零引用声明（快速命令弹窗的尺寸拖动状态等 —— 它们在拆分前就只有
  声明没有实现）。
- **补测试**：权限、私有目录判定、命令历史加解密与旧格式兼容、口令留空语义、写盘失败不 panic
  等 8 条，门禁 **419 → 427 passed**。

## [0.7.7-fix6] - 2026-09-16

### 修复 / Fixed

- **修复：清除回滚缓冲（`CSI 3 J`、`clear` 等）之后可能出现的颜色错乱。** 渲染缓存按**行号**索引，
  而清空回滚会让所有行号整体前移 —— 行号与文本恰好相同的行因此命中旧条目，把**上一次的着色贴到
  新行**上，直到下次全量重排才自愈。现在清除回滚与换宽重排一样，一并失效整张缓存。**Fixed: stray
  colours after clearing the scrollback** (`CSI 3 J`, `clear`, …). The render cache is indexed by
  line number, and clearing the scrollback shifts every line — so a row whose number and text
  happened to match reused a stale entry and got the *old* styling painted on it. Clearing the
  scrollback now invalidates the cache exactly like a reflow does.

- **修复：状态侧边栏停靠在右侧并展开时，工具栏图标溢出到侧边栏里**（`fix5` 起存在）。根因是 P2-2
  把工具栏从"逐个手算 `x`"改成右对齐布局时，盒子写成
  `x: root.toolbar-x-off; width: root.width - root.toolbar-x-off` —— 右边界于是落在
  `x + width == root.width`（**少了**那次减法），`alignment: end` 把图标贴到窗口右缘，
  正好落进右侧面板。现在左边界取 0、宽度减 `toolbar-x-off`，图标右边缘回到
  `root.width - toolbar-x-off - 8px`，与 P2-2 之前**逐字一致**。
  **Fixed: with the resource sidebar docked on the right and expanded, the toolbar icons spilled
  into it** (present since `fix5`). When P2-2 replaced the hand-computed per-icon `x` with a
  right-aligned layout, the box became `x: root.toolbar-x-off; width: root.width - root.toolbar-x-off`,
  so its right edge landed at `x + width == root.width` — the offset was lost — and `alignment: end`
  pushed the icons to the window edge, i.e. into the right-hand panel. The box now starts at 0 with
  `width: root.width - root.toolbar-x-off`, putting the icons' right edge back at
  `root.width - toolbar-x-off - 8px`, byte-for-byte the pre-P2-2 geometry.

### 内部 / Internal

- **内存：丢弃回滚渲染缓存时一并交还哈希表容量。** `HashMap::clear()` 只释放条目（条目里的字符串 /
  向量堆随之回收），但**桶数组按峰值常驻** —— 4 096 条目的表约 **0.5 MB / 标签页**，此后永不回收
  （此前全项目 0 处 `shrink_to_fit`）。新增 `drop_scroll_cache()`（`clear()` + `shrink_to_fit()`），
  4 处「确实要废弃缓存」的站点改走它；哈希溢出那条**刻意不改**（紧接着就要重新填满，纯属多余重分配）。
  **Memory: also return the hash table\'s capacity when discarding the scrollback render cache**
  (~0.5 MB per tab).
- **测试：`app/` 的零测试文件从 19 个清到 0 个。** 八批补齐（其中若干处先按「三档接口」抽出纯函数缝，
  例如 `compute_tab_display`、`TermBuffer::new()`），门禁 **318 → 419 passed**。这是后续动渲染路径
  （M5 / C1.1′）的前置。**Tests: `app/` went from 19 untested files to 0**, gate 318 → 419 passed.
- **重构：UI 组件拆分，`ui/app.slint` 从 4 601 行降到 2 917 行。** 更新横幅、内置文件编辑器、快捷命令
  管理弹窗、六个小弹窗、下载管理器、设置菜单、关于弹窗等陆续拆成独立 `.slint` 文件，每个都显式声明
  自己的状态与动作接口（不再隐式依赖窗口）；纯搬家，**行为不变**。**Refactor: the 4 601-line
  `ui/app.slint` is down to 2 917 lines**, with large UI blocks moved into dedicated component files.
- **重构：删掉 14 条 `<=> Theme/AnimationSettings` 公共镜像属性，内部状态 `private` 化。**
  `AppWindow` 成员 425 → 411，`<=>` 只剩 2 条窗口语义；Rust 侧直连全局。**Refactor: dropped 14
  mirrored public properties** and privatised internal state.

## [0.7.7-fix5] - 2026-09-15

### 新增 / Added

- **「大回滚缓冲区」开关（最多 100 万行）。** 回滚行数的**常规上限从 100 万降到 10 万**（默认值仍是 5 000 行，所以对绝大多数使用零影响，只约束手动填大数的场景）。需要检索超长输出时，可在 **设置 → 终端 → 回滚行数** 下方打开「大回滚缓冲区（最多 100 万行）」——开关旁写明内存代价：内存随终端使用**持续增长**直到上限，**每个标签页独立计算**；参考（200 列）10 万行满载约 458 MB、100 万行约 4.8 GB。**老配置已自动迁移**：若你此前设置过 10 万以上的行数，升级后开关会自动打开，回滚不会被截断。**Added a "large scrollback buffer" switch (up to 1,000,000 lines).** The regular cap drops from 1M to 100k lines — the default stays at 5,000, so this only affects hand-entered large values. Existing configs that already stored more than the new cap get the switch turned on automatically, so nothing is truncated.

### 修复 / Fixed

- **修复：清屏（`Ctrl+L`、切换回滚上限等）之后可能出现颜色错乱。** `TermBuffer::reset()` 换了新的终端实例，却漏清按行索引的渲染缓存 —— 行号相同、文本相同的行会命中旧缓存，于是**旧的着色被贴到新内容上**（`reflow()` 里一直有这一步，`reset()` 漏了）。现在 `reset()` 一并清掉行缓存与半截 SGR 缓冲，并自增渲染代号。**Fixed: garbled colours after clearing the screen.** The row cache is now invalidated when the terminal instance is replaced, so stale colour runs can no longer be reused for identical-looking new content.

- **修复：测试连接时的事件循环空转。** 事件发送端被丢弃后，`recv()` 会立刻反复返回 `None`，而那里写的是 `continue` —— 该任务变成忙循环持续烧 CPU。现在改为停用该分支。**Fixed a busy-loop that burned CPU while a connection test was running** after its event sender was dropped.

- **性能：OSC 密集输出不再变成平方级。** 捕获终端命令（OSC 697）时，每命中一条就重写整段字符串（`cat` 带 OSC 标记的输出会明显变慢）。现在单次扫描、一次构建。**Performance: OSC-dense output is no longer quadratic** when stripping the terminal-command sequences.

- **性能：每个 span 每帧的字体名拼接被消掉。** `font-family` 原来对每个 span、每帧求值一条含运行时字符串拼接的三目（约 9 000 次/秒的堆分配）；现已提为组件级属性，只在字体设置变化时重算一次。**Performance: the per-span, per-frame font-name concatenation is gone** (~9,000 heap allocations/second), replaced by component-level properties.

- **内存：若干处不再无界增长或长期驻留。** ①监控回滚的 `sys_buf` 补上 1 MiB 上限（同文件另一处早有，这是漏网副本）；②SFTP 句柄实现 `Drop`，关闭标签页/会话时专用连接不再变成孤儿；③超大目录的列表截断到 5 000 条；④回到实时视图后释放回滚行缓存（一个 20 万行的会话约 1.6–3.1 MB/标签页）；⑤emoji 解码缓存上限从 512 降到 128（约 10 MiB → 2.5 MiB，而全部内嵌 emoji 素材才 4 MB）。**Memory: several unbounded or long-lived allocations are bounded** — a missing 1 MiB cap on the monitor buffer, a `Drop` for the SFTP handle (no more orphaned connections), a 5,000-entry cap for huge directory listings, releasing the scrollback row cache after returning to the live view, and a smaller emoji decode cache.

## [0.7.7-fix4] - 2026-09-15

### 修复 / Fixed

- **修复：打开「进程」或「系统信息」窗口只显示 macOS 交通灯、内容不出现（拖动窗口边缘拉伸一下才出来）。** 根因：**macOS 上新映射的第二个窗口不会自动产生首次渲染事件**，而 Slint 的布局是"渲染时惰性计算"的 —— 没渲染过就等于没算过布局，于是那个窗口一直是空的，直到外部原因（手动拖动边缘）送来一次 `Resized` 才补上首帧。现在在 `show()` 之后按 0 / 50 / 200ms 各**显式请求一次重绘**（`Window::request_redraw()`，Slint 为此提供的 API）；首次请求可能早于窗口映射完成而被 winit 丢弃，所以补两次。**不改尺寸** —— 那只是把"拖一下边缘"自动化。顺带把系统信息窗口的尺寸改用 Slint 自己的 `set_size`（原先用 winit 的 `request_inner_size` 在 Slint 背后动 OS 窗口），**Fixed: the Processes / System information window showed only the macOS traffic lights with no content** (until the window was manually resized). Root cause: macOS never delivers a first-render event for a newly mapped second window, and Slint computes layout lazily at render time — so the window was never laid out or painted until an external `Resized` (the manual drag) arrived. The app now explicitly requests a redraw via `Window::request_redraw()` at 0 / 50 / 200 ms after `show()` (the first request can be dropped by winit before the window is mapped, hence the two follow-ups). No size change is involved. Also: the system-info window now sizes itself through Slint's own `set_size` instead of winit's `request_inner_size` behind Slint's back,

- **修复：进程 / 系统信息窗口的第一行被 macOS 交通灯按钮压住。** macOS 上这两个窗口是「透明标题栏 + 全尺寸内容视图」，交通灯浮在内容之上，而它们此前没有像主窗口那样在顶部留出那条带。现在按主窗口同样的做法留出 25px（进程窗口用 `bg-panel`、系统信息用 `bg-root`，与各自底板一致）。**Fixed: the first row was covered by the macOS traffic-light buttons** in both windows; they now reserve the same 25 px band the main window does.

### 内部 / Internal

- **设置面板 / 对话框继续收敛重复实现（P1 收尾）。** 三个窗口各自手写的标题栏合并为 `WindowTitleBar`（参数只保留真实差异：高度 / 背景 / 图标尺寸 / 是否带最小化最大化 / 拖拽触发方式）；9 处对话框里 7 处改用统一的 `ModalCard`；`CloseButton` 增加 `tone` 枚举，收掉最后 3 处彩色 ✕。**The window title bars are unified behind `WindowTitleBar`**, 7 of 9 dialogs now use a shared `ModalCard`, and `CloseButton` gained a `tone` enum.

- **版式正名（P2 全阶段）。** 工具栏 5 个按钮从 `root.width - <34|64|94|124|154>px` 的手算偏移改为 `HorizontalLayout { alignment: end }`；系统信息窗口三处表行的 30 处手算列坐标改为布局 + 列宽权重；标签宽度从"每字符 7px"的估算改为内容驱动（`preferred-width` + `min/max-width`），并删掉 `94px`/`59px` 两个魔数；**空 `Rectangle` 当间距从 24 处清零**（边距类折进 `padding`、设置分区新增 `GroupGap` 走 `gap-*` 档位）；更新横幅的居中、传输面板的右边距不再手算；`settings/pages/terminal.slint` 与 `interface_panel.slint` 的结构缩进归一（`git diff -w` 可证是纯缩进）。**Layout and spacing cleanup across the UI**: the toolbar uses a right-aligned layout instead of five hand-computed offsets, the system-info tables use layouts with column weights instead of 30 hand-computed coordinates, tab widths are content-driven instead of a "7 px per character" estimate, all 24 empty `Rectangle` spacers are gone (folded into `padding` or the new `GroupGap` with `gap-*` tokens), and the banner/transfer-panel centring no longer hand-computes offsets.

- **`viewport-height` 的写法经过核实保持原样。** 那些 `viewport-height: max(self.height, <content>.preferred-height)` 一度被当成"虚高视口"的反模式，核对 Slint 源码后确认它们是**上游 bug #407 的必要 workaround**（`Flickable` 文档写明：用 `for` 循环填充内容时不会自动计算视口），本仓库 8 处全部属于这种情况，因此保留并补上依据注释。**Those `viewport-height` bindings stay**: checking Slint's source confirmed they work around upstream issue #407 (Flickable does not auto-compute the viewport when its content is built with a `for` loop).

## [0.7.7-fix3] - 2026-09-14

### 修复 / Fixed

- **修复：命令栏被关掉之后找不到回来的入口 —— 设置里新增「命令栏」开关。** 终端底部那条输入条（快捷命令 + 命令历史）此前**只能**用右上角工具栏那个代码图标切换，悬停才看得到提示，设置里没有任何入口。现在 **设置 → 布局 → 命令栏** 有开关，与工具栏图标是同一个开关（两边状态同步），**默认打开**。顺带修好两处相关行为：①点「还原本页默认」后，命令栏与开关都会回到默认状态（此前只改了配置、界面不动，看起来像"点了没反应"）；②开关与工具栏图标的状态始终一致。**Fixed: there was no way to bring the command bar back once it was hidden.** The terminal's bottom input strip (quick commands + history) could previously only be toggled from a toolbar code icon with a hover-only label. **Settings → Layout → Command bar** now has a switch — the same switch as the toolbar icon (both stay in sync), on by default. Two related fixes: restoring page defaults now actually resets the bar and the switch (it used to change only the config, so nothing moved), and the switch and the toolbar icon can no longer disagree.

- **修复：「界面动画」开关对 13/25 个动画无效。** 全项目 25 个 `animate` 块里有 13 个漏了 `enabled: AnimationSettings.enabled`，关掉动画后它们照旧播放。现在 25 个全部受控。同时把 11 处硬编码缓动曲线换成 `AnimationSettings` 的统一曲线：其中 9 处数值与原来**逐字等价**（零变化），2 处 `ease-out` 换成等价的 `AnimationSettings.color`，仅侧栏折叠的宽度动画改用"布局位移"曲线（`AnimationSettings.layout`，与文档规定一致，变化很轻微）。**Fixed: the "disable animations" setting didn't control 13 of 25 animations.** 13 `animate` blocks were missing `enabled: AnimationSettings.enabled`. Also replaced 11 hard-coded easing curves with the shared `AnimationSettings` tokens: 9 are byte-identical to the old value (no change), 2 map to the identical `AnimationSettings.color`, and only the sidebar's 500 ms width animation switches to the documented layout curve (a very slight change).

### 新增 / Added

- **设置 → 布局 → 命令栏**（见上）：终端底部输入条的显隐开关。**Settings → Layout → Command bar**: show or hide the terminal's bottom input strip.

### 内部 / Internal

- **UI 代码重构第一阶段（目标是观感完全一致）。** ①**死代码清理**：6 处未使用导入、0 实例的 `DockExpandButton`、无发射点的标签拖拽回调、`SingleTab.duplicated` 半死链、被父级覆盖的 `width: 220px`；删掉一条跨 5 个文件却**无人读取**的「SFTP 折叠高度」链路，以及写而不读的字段（`TermSpan.hidden`、`SysMetricRow.kind`、两个 `disks` 属性）。②**抽出公共组件**：分隔线（32 处内联 → `Divider`/`VDivider`）、关闭按钮（8 处 → `CloseButton`）、图标字形（95 处 → `IconText`）、界面字体文本（`Label`）、设置开关（20 处 → `SettingSwitch`）、图标按钮四套合一（删掉本地 `IconBtn` 与 welcome 的 `CollapseButton`）。③**交互状态改用 Slint 的 `states`**（拖拽停靠高亮 8 条三目 → 4 组状态、更新横幅高度切换并补上进出过渡）；④把 42 处硬编码阴影收敛到 5 档主题 token（33 处逐字等价，剩 7 处不规则值需视觉决策）。**Internal: first phase of the UI refactor (no visible change intended).** dead code removal (unused imports, a component with zero instantiations, callbacks with no emitter, a write-only "SFTP saved height" chain across 5 files, and write-only struct fields); shared components (divider, close button, icon text, label, setting switch, one icon button instead of four); Slint `states` for multi-state visuals; and 42 hard-coded shadows collapsed into 5 theme tokens.

## [0.7.7-fix2] - 2026-09-13

### 修复 / Fixed

- **修复：切换「界面字体」不生效（选了之后界面毫无变化）。** 传给 Slint 的 `font-family` 曾是一个**逗号分隔的字体栈**（所选家族 + 中文回退段 + 内嵌兜底），而 Slint 1.17 的 `font-family` 是**单个**家族名 —— 布局时整串原样交给 parley、**不拆逗号**，于是它被当成一个不存在的家族，整体落到平台默认字体上：在设置里换字体自然看不出任何变化（选「跟随系统（自动）」时同理）。现在显式选择**原样透传**，auto 交回 Slint 的平台默认字体，缺字（中文 / emoji）由 parley 按脚本自动回退 —— 既不需要、也无法用逗号链编排回退。**Fixed: switching the UI font had no effect.** The value handed to Slint used to be a comma-separated font *stack* (chosen family + CJK fallback + embedded last resort), but Slint's `font-family` is a single family name: the whole string goes to parley verbatim, without splitting on commas, so it matched no family and everything silently fell back to the platform default. An explicit choice is now passed through as-is, and "follow system (auto)" hands control back to Slint's platform default; missing glyphs are covered by parley's per-script fallback.

- **修复：界面字体的默认项显示成 Helvetica Neue 之类，与实际不符。** 选择器此前只能显示"字体栈里第一个可枚举的家族"：macOS 上 SF Pro Text 不在 fontdb 的枚举结果里，于是显示成 Helvetica Neue，而实际渲染同样落在那条链上。现在列表最前面有一项明确的**「跟随系统（自动）」**，出厂默认选中的就是它，存储值为空串（= 交给系统）。**Fixed: the UI font default displayed as e.g. Helvetica Neue.** The picker could only show "the first enumerable family in the stack" — on macOS `SF Pro Text` isn't in fontdb's enumeration, so it showed Helvetica Neue. The list now starts with an explicit **"System default (auto)"** entry, which the factory default selects (stored as an empty string, i.e. "let the system decide").

- **修复：「还原本页默认」后界面字体没有回到「跟随系统（自动）」。** 选择器索引此前按**展开后的值**计算，于是落到那个具体的家族条目上；而还原后存储值明明是空串（= auto）。现在索引按**存储值**算：空串 → 自动条目。**Fixed: restoring Appearance defaults didn't return the UI font to "System default (auto)".** The picker index was derived from the *expanded* value, so it landed on a concrete family even though the stored value was empty (= auto). The index now comes from the stored value: empty → the auto entry.

- **修复：外观页「还原本页默认」后界面仍罩着一层亮色。** 还原走的是 `apply_wallpaper(..., apply_builtin_theme = false)` —— 只换壁纸图、不套用它推荐的深浅色。用户此前若停在「简约·浅」，还原到默认的暗色壁纸后，背景变暗而主题仍是浅色，于是外层保留了一层白色磨砂；且 `theme_pref` 也没更新，重启不会自愈。现在与"用户手选内置壁纸"完全同一套规则：套用推荐配色 + 持久化 `theme_pref` + 同步已打开的进程监视窗。**Fixed: restoring Appearance defaults left a bright veil over the UI.** The reset called `apply_wallpaper(..., apply_builtin_theme = false)` — it swapped the wallpaper image but not the light/dark theme the built-in recommends. A user sitting on "Minimal · Light" ended up with the default dark wallpaper behind a still-light UI, and `theme_pref` was left stale so a restart didn't heal it. Reset now follows the same rule as manually picking a built-in wallpaper: apply the recommended palette, persist `theme_pref`, and keep an open process-monitor window in sync.

### 内部 / Internal

- **设置面板（Slint 侧）按页拆分。** `interface_panel.slint` 从 1666 行降到 334 行，只保留外壳（左侧导航 + 内容区 + 滚动视口）；7 个设置页各自成为 `ui/settings/pages/<page>.slint`，通用控件（设置行 / 段标题 / 步进器 / 色板）抽到 `ui/settings/chrome.slint`，分区容器与「还原本页默认」按钮分别是 `section.slint` / `reset_bar.slint`。页面内部与拆分前**逐字一致** —— 属性与回调在实例化处双向绑定或显式转发，因此行为零改动。**The settings panel is split by page on the Slint side.** `interface_panel.slint` drops from 1666 to 334 lines and keeps only the shell (left nav + content area + scroll viewport); each of the 7 settings pages now lives in `ui/settings/pages/<page>.slint`, shared controls (row, section header, stepper, swatch) moved to `ui/settings/chrome.slint`, and the section container / "restore page defaults" button live in `section.slint` / `reset_bar.slint`. Page internals are byte-for-byte identical to before the split (properties and callbacks are two-way bound or explicitly forwarded at the instantiation site), so behaviour is unchanged.

- **README 新增「自定义字体（外置字体）」章节。** 三平台的字体目录路径（含 macOS 那个只读的 App 内备用位置）、支持的格式、两个选择器的入口与过滤差异（终端字体只列等宽**系统**字体、界面字体列全部）、显示的是字体文件内部的家族名而非文件名、同名去重优先级（内嵌 > 外置 > 系统）、终端中文回退的 `CN/SC/TC/JP/KR/CJK/Han` 家族名约定、暗淡文本取 `字体名 + " Thin"` 家族、以及「放了字体但列表里看不到」的排查清单；同时订正了功能列表里过时的平台字体栈描述与配置文件名。**Added a "Custom fonts" section to the README.** It documents the per-platform fonts directory (including the read-only app-adjacent fallback on macOS), supported formats, the two pickers and how they filter (the terminal list includes only monospace *system* families, the UI list includes all), the fact that entries are the family names inside the files rather than filenames, duplicate priority (embedded > external > system), the `CN/SC/TC/JP/KR/CJK/Han` naming convention behind the terminal's CJK fallback, dim text resolving the `"<family> Thin"` family, and a checklist for "I dropped a font in but it isn't listed". Also corrected the stale platform-font-stack blurb and config filenames in the feature list.

## [0.7.7-fix1] - 2026-09-13

### 修复 / Fixed

- **修复：终端 / 外观设置页底部有一大段可以滚进去的空白。** 设置区是一层 `ScrollView`，此前把它的 `viewport-height` 绑到了 `settings-pages.preferred-height` —— 那个值取的是**被拉伸后**的高度（终端页实测 2533px），而实际内容只有 1199px，于是末尾凭空多出 1334px 空白。Slint 自己算的默认视口高度就是精确的内容高度，去掉这行绑定即可。**Fixed: Terminal / Appearance settings had a large empty area you could scroll into.** The settings area is a `ScrollView` whose `viewport-height` was bound to `settings-pages.preferred-height` — that value is the *stretched* height (2533px on the Terminal page) while the real content is 1199px, leaving 1334px of blank space at the end. Slint's default viewport height is the exact content height, so dropping the binding fixes it.

- **修复：`X.Y.Z-fixN` 形式的补丁版不会被更新检查提示。** 版本解析此前只取三段数字，`0.7.7-fix1` 与 `0.7.7` 算出来完全相同；同时这类带 `-` 的版本会被自动标成预发布，而更新检查读的 `/releases/latest` 默认排除预发布。现在补丁版按第四段（fix 序号）参与比较，且工作流只对 `-beta/-alpha/-rc` 标预发布，MSI 版本号映射为 `0.7.7.1`。**Fixed: patch releases of the form `X.Y.Z-fixN` were never offered as an update.** Version parsing kept only three numeric fields, so `0.7.7-fix1` compared equal to `0.7.7`; on top of that, versions carrying a `-` were auto-flagged as pre-releases, which the `/releases/latest` endpoint the update check reads excludes by default. Patch releases now sort by a fourth field (the fix number), only `-beta/-alpha/-rc` are marked pre-release, and the MSI version is mapped to `0.7.7.1`.

## [0.7.7] - 2026-09-12

### 修复 / Fixed

- **修复：终端页「还原本页默认」会清空已连接会话的屏幕。** 回滚行数是 alacritty 网格的**构造期**参数，改它必须重建网格、屏幕与回滚一并清空；而还原时该值通常本来就等于默认值，于是"还原"把一个正在使用的 SSH 会话清成了空白（改动字号才回来，是因为 resize 触发 SIGWINCH、shell 重新绘制）。现在只有回滚行数真的变化时才重建网格。**Fixed: restoring Terminal defaults blanked the screen of live sessions.** Scrollback is a construction-time parameter of the alacritty grid, so changing it must rebuild the grid and thereby clear the screen — but on restore it usually already equals the default, so a live SSH session was wiped for nothing (changing the font size brought content back only because the resize makes the shell repaint). The grid is now rebuilt only when the scrollback value actually changes.
- **修复：外观页还原后「界面字体」显示为「内嵌字体」。** 出厂默认是空串 = auto，实际生效值是平台相关的**字体栈**（如 `SF Pro Text, …, Heiti SC, Meatshell Mono`）。此前把 auto 硬映射到下标 0，而 0 是 `▍内嵌字体` 这条**不可选择的分组标题**，于是下拉框把标题当成了当前字体。现在索引换算与启动时共用一套规则：按栈里第一个真实存在的家族定位，且回退时只回退到可选家族、永不回退到标题。**Fixed: after restoring Appearance defaults the "UI font" field showed "Embedded fonts".** The factory default is empty = auto, whose effective value is a platform-specific font *stack*. Auto was hard-mapped to index 0 — which is the non-selectable `▍Embedded fonts` group header — so the combo box showed a header as the current font. Index resolution now shares one rule with startup: it picks the first family in the stack that actually exists, and never falls back to a header.
- **修复：布局页还原后运行状态侧栏跑到了右侧。** `LayoutSettings::default()` 长期是 `"right"`，而 `ui/app.slint` 声明的 `sidebar-dock` 是 `"left"` —— 播种与还原都取 Rust 这一侧，于是"还原"把侧栏从左挪到右。现在出厂默认统一为 `left`，并新增测试把 Rust 默认值与 Slint 声明值钉在一起（空白停靠边的老配置同样落到左侧）。**Fixed: restoring Layout defaults moved the status sidebar to the right.** `LayoutSettings::default()` had long been `"right"` while `ui/app.slint` declares `sidebar-dock: "left"`; both seeding and restore read the Rust side, so restoring moved the panel. The factory default is now `left`, with a test pinning the Rust default to the Slint declaration (legacy configs with an empty dock also land on the left).

- **修复：「还原本页默认」还原到的不是出厂默认值。** 各页还原读的是 `ConfigFile::default()`（派生 Default：全 0 / 全 false / 全空串），而不是真正的出厂默认 —— 结果终端字体退回 Meatshell Mono、字体大小显示 0、回滚行数被钳到 100、LF→CRLF 与 OSC52 被关闭、光标类型变回方块、内置规则集显示空白。现在新增页还原统一以 `fresh_config()`（与全新安装相同的出厂默认）为唯一数据源，并显式写全终端页各项：字体 JetBrains Mono / 13px / 光标竖线 / 光标颜色 #FFFFFF / 回滚 5000 行。**Fixed: "restore this page" did not restore factory defaults.** The reset handlers read `ConfigFile::default()` — the derived Default (all zeros / false / empty), not the factory defaults — so the terminal font fell back to Meatshell Mono, the size showed 0, scrollback got clamped to 100, LF→CRLF and OSC52 turned off, and the cursor reverted to a block. Page resets now share `fresh_config()` with brand-new installs and explicitly write every terminal-page item (JetBrains Mono / 13px / bar cursor / #FFFFFF / 5000 lines).
- **修复：布局页还原导致面板相互重叠。** 布局是派生状态：`sidebar_dock` / `welcome_as_sidebar` 变更之后，停靠边冲突消解、面板几何量与窗格树都必须重算，此前只写了 5 个属性。现在把启动时的布局播种抽成 `apply_layout_prefs` 供启动与还原共用，还原时持久化后延迟一帧执行整套迁移（含 welcome 页在侧栏与窗格树之间的迁移与 `refresh_panes`），并补上此前缺失的持久化。**Fixed: resetting the Layout page produced overlapping panels.** Layout is derived state — after `sidebar_dock` / `welcome_as_sidebar` change, the dock-conflict resolution, per-panel geometry and the pane tree must be recomputed. The reset only wrote five properties. The startup layout seeding is now extracted as `apply_layout_prefs` and reused, the transition is deferred by one frame (avoiding #323), and the change is persisted.
- **修复：快捷命令栏入口会彻底消失。** 命令栏的「Quick」入口按钮被绑定到 `quick-panel-open`，而不是"快捷命令是否停靠为侧栏"——布局还原把 `quick-commands-as-sidebar` 关掉之后侧栏消失、入口按钮却仍被隐藏，快捷命令就此无法访问。现按 #215 的原意改为 `quick-commands-as-sidebar && quick-panel-open`。**Fixed: the quick-command bar entry could disappear entirely.** The bar's "Quick" button was bound to `quick-panel-open` instead of "are quick commands docked as a sidebar" — turning the sidebar off left the button hidden, making quick commands unreachable. It now follows #215's intent: `quick-commands-as-sidebar && quick-panel-open`.
- **修复：设置 → 外观 → 「动画」开关没有后端，重启即回。** 此前它只写 Slint 全局（`AnimationSettings.enabled`），配置里没有对应字段。现在新增 `animations_disabled` 持久化字段，启动时由 config 播种、切换时写盘，「还原本页默认」也会把它恢复为开启。**Fixed: the Interface › Animations toggle had no backend and reset on restart.** It only wrote the Slint global (`AnimationSettings.enabled`) with no config field behind it. There is now a persisted `animations_disabled` field, seeded from config at startup, saved on toggle, and restored to enabled by the appearance page's reset.
- **修复：「隐藏特殊分区」归错了还原页。** 它的控件在 UI 上位于「外观」页，还原逻辑却把它挂在「传输」页 —— 还原外观不会重置它，还原传输反而会动它。现移到外观页的还原里。**Fixed: "Hide special partitions" was reset by the wrong page.** Its control lives on the Appearance page, but the reset logic had it under Transfer — resetting Appearance left it alone while resetting Transfer changed it. It now belongs to the Appearance reset.
- **移除：「新版本提示」页的「还原本页默认」按钮。** 该页只有启动检查一个开关，没有需要还原的内容。**Removed: the "reset this page" button on the Update page.** That page only holds the startup-check switch — nothing worth resetting.

### 变更 / Changed

- **出厂默认：壁纸遮罩透明度 15% → 30%。** 仅迁移仍停留在旧默认（15%）的用户，自定义滑条值一律保留；`defaults_rev` 升至 5。**Factory default: wallpaper overlay transparency 15% → 30%.** Only users still sitting on the old 15% default are migrated; custom slider values are preserved (`defaults_rev` bumped to 5).

- **修复：设置 → 布局 → 「还原本页默认」会导致布局错乱（面板相互重叠）。** 布局是派生状态：`sidebar_dock` / `welcome_as_sidebar` 变更之后，面板停靠边的冲突消解、各面板几何量与窗格树都必须重算。此前还原只写入了 5 个属性 —— 既没做停靠冲突消解（两个展开面板可能挤到同一条边），也没把 welcome 页在侧栏与窗格树之间迁移，更没触发 `refresh_panes`；此外还原根本没有写盘，重启即回退。现在抽取启动时的布局播种为 `apply_layout_prefs` 并在还原时复用（含停靠冲突消解），整个视觉迁移按运行时开关的既有模式延迟一帧执行（规避 #323 的递归销毁），并补上持久化。**Fixed: resetting Settings → Layout corrupted the layout (panels overlapped).** Layout is derived state: after `sidebar_dock` / `welcome_as_sidebar` change, the dock-edge conflict resolution, per-panel geometry and the pane tree must all be recomputed. The reset only wrote five properties — no dock-conflict resolution (two expanded panels could land on the same edge), no moving of the welcome page between the sidebar and the pane tree, and no `refresh_panes`; it also never persisted, so a restart silently reverted it. The startup layout seeding is now extracted as `apply_layout_prefs` and reused by the reset, the whole visual transition is deferred by one frame following the established runtime-toggle pattern (avoiding #323's recursive teardown), and the change is persisted.

## [0.7.6] - 2026-09-11

### 新增 / Added

- **设置页「还原本页默认」。** 终端 / 外观 / 布局 / 传输 / 更新五页各有一个「还原本页默认」按钮，位于该页最后一个设置项之后、随内容滚动，两段式确认（还原 → 确认还原？）后把该页设置恢复为出厂默认。只还原设置项（A 类）；壁纸与遮罩、挂载点过滤、自定义高亮规则等一律保留——高亮规则只逐条停用，不删除数据。WSL 与同步页全部是用户数据与账户配置，不提供还原。**"Reset this page" in Settings.** Terminal / Appearance / Layout / Transfer / Update each gain a reset button placed after that page's last setting (it scrolls with the content); a two-step confirmation restores that page to the factory default. Only settings (category A) are reset — wallpaper and overlay, mount-point filters and custom highlight rules are preserved (rules are disabled one by one, never deleted). WSL and Sync are entirely user data and account config, so they offer no reset.
### 变更 / Changed

- **出厂默认值更新四项（仅影响新用户）。** 默认字体族显式指定为内置的 JetBrains Mono；粘贴时默认转换行尾；输出高亮预设默认为 Rudder 内置规则；新用户的欢迎页不再默认常驻侧栏。`DEFAULTS_REV` 未提升，因此已有用户的 `sessions.json` 值保持不变。**Four factory defaults changed (new users only).** The default font family is now the embedded JetBrains Mono; pasting converts line endings by default; the output-highlight preset defaults to Rudder's built-in rules; and the welcome page no longer starts docked as a sidebar. `DEFAULTS_REV` was not bumped, so existing `sessions.json` values are untouched.
- **设置页导航重排**为：终端 → 外观 → 传输 → 布局 → [WSL] → 同步 → 更新（传输前移至布局之前）。**Settings navigation reordered** to Terminal → Appearance → Transfer → Layout → [WSL] → Sync → Update.
- **About 对话框视觉优化**：淡入淡出、卡片上浮、版本徽章、依赖列表排版（版本数据来源不变）。**About dialog polish**: fade in/out, card lift, version badge and dependency list typography (the version data source is unchanged).
- **移除标签拖拽分屏 / 合并（drag-to-split）。** 拖动标签不再显示 drop-zone 高亮框，也不再触发分屏或合并；标签条内的左右换序、点击选中不受影响，分屏仍可通过标签右键菜单的「向右分屏 / 向下分屏」完成，后续会另行重构实现。**Tab drag-to-split / merge was removed.** Dragging a tab no longer shows the drop-zone highlight or triggers a split or merge; reordering within the strip and click-to-select are unaffected, and splitting remains available from the tab context menu (Split right / Split down). A fresh implementation is planned.
- **移除标签双击「复制连接」手势（#340）。** 重命名只保留右键菜单一条路径，双击不再触发任何行为。**The tab double-click "duplicate connection" gesture was removed (#340).** Renaming is available from the context menu only; double-click no longer does anything.
- **侧栏拖拽的性能改动（live/applied 宽度拆分 + 松手缩放动画）经尝试后已回退**，净效果为零，侧栏拖拽行为与 0.7.5 一致。**A sidebar-drag performance change (splitting a live width from the applied one, plus a release animation) was tried and reverted** the same day; the net effect is zero and sidebar dragging behaves exactly as in 0.7.5.
- **「信任自签名/内网证书」的说明改为明确写出后果**："将不再校验服务器证书，连接可能被中间人冒充"。此前只说"仅用于可信 NAS 或局域网"，没有点明它是关闭身份校验。**The "Trust self-signed / intranet certs" description now states the consequence**: "stops verifying the server certificate — the connection can be impersonated". It previously only said "trusted NAS or LAN", without spelling out that identity verification is off.

### 安全 / Security

- **expect/send 触发器的「应答」此前以明文写入 `sessions.json`。** 该字段的文档一直写着"与登录密码一样加密存储"，但保存时并未处理它——而它的典型用法正是自动回答 `Password:` 提示。现在与登录密码使用同一套加密，旧配置在下次保存时自动迁移。**Trigger responses were stored in plaintext in `sessions.json`.** The field has always documented itself as "stored encrypted like the session password", but the save path never touched it — and the usual way to fill it in is answering a `Password:` prompt. It now shares the password's encryption, and existing configs migrate on the next save.
- **`https://` 代理不再被静默当作明文 HTTP CONNECT 处理。** 这条路径会把 `Proxy-Authorization: Basic`（base64 明文凭据）写在未加密的连接上。现在会明确报错并提示改用 `socks5://` 或 `http://`——注意会话对话框本身只生成这两种，所以受影响的只有手改过的配置和 `ALL_PROXY` 环境变量。**An `https://` proxy is no longer silently treated as a plaintext HTTP CONNECT.** That path put `Proxy-Authorization: Basic` (base64 credentials) on an unencrypted connection. It now fails with the two working alternatives; note the session dialog only ever emits the other two schemes, so this only affects hand-edited configs and `ALL_PROXY`.
- **`secret.key` 长度异常时不再就地覆盖。** 旧文件会改名保留为 `secret.key.bad`，并记录一条 error 级日志；同时加载时若发现"仍是密文却解不开"的密码会统计并报错，而不是让那串 `enc:v1:` 被当成密码发出去。**A wrong-sized `secret.key` is no longer overwritten in place.** It is kept as `secret.key.bad` with an error log, and load now counts passwords that remain unreadable instead of silently passing the stale `enc:v1:` blob to the server.

### 内部 / Internal

- **`run()` 从 2070 行降到 803 行：设置播种与持久化回调整体下沉。** 原本夹在「进程监视窗」与「wire 装配」之间的 1264 行（主题、字体、壁纸、快捷命令、UI 缩放、WebDAV、各页「还原本页默认」等）移入新的 `app/settings_ui.rs::seed_settings`，`src/app.rs` 由 3632 行降到 2303 行。调用次序保持不变，为纯重构，无用户可见行为变化。**`run()` shrank from 2070 to 803 lines: settings seeding moved out.** The 1264 lines that sat between the process-monitor window and the wiring step (theme, fonts, wallpaper, quick commands, UI scale, WebDAV, per-page "reset" …) moved into a new `app/settings_ui.rs::seed_settings`; `src/app.rs` went from 3632 to 2303 lines. Ordering is unchanged — a pure refactor with no user-visible behaviour change.
- **`AppContext` 成为唯一的状态根集合。** 五个 `wire_*` 函数与 `seed_settings` 现在都接收 `&AppContext`，`SessionWireCtx`（21 字段）与 `TabWireCtx`（13 字段）已删除 —— 此前正是「手工维护的字段副本漏字段」导致了关闭标签时泄漏 `tab_statuses`。**`AppContext` is now the single set of state roots.** All five `wire_*` functions plus `seed_settings` take `&AppContext`; the hand-maintained `SessionWireCtx` (21 fields) and `TabWireCtx` (13 fields) are gone — a missing field in one of those copies is exactly what caused the closed-tab `tab_statuses` leak.
- **配置拆成两个文件：`settings.json`（设置）与 `sessions.json`（会话）。** 此前每改一个开关都要把含加密口令的全部会话重新序列化、重新加密再整体重写一遍。现在两者同目录、共享 `secret.key`，改设置不再碰会话文件。**老配置零迁移**：合并前的 `sessions.json` 仍可原样读入，首次启动时自动把设置那半边另存成 `settings.json`（有 `settings.json` 时以它为准）。**The config is split in two: `settings.json` (settings) and `sessions.json` (sessions).** Previously every toggle rewrote the whole file, re-encrypting every stored password. They now live side by side and share `secret.key`. **No migration for existing installs**: a pre-split `sessions.json` still loads as-is, and the settings half is written out to `settings.json` on the first launch (which takes precedence from then on).
- **写盘防抖：连续改动合并成一次落盘（250 ms）。** 缩放 / 面板字号 / 终端字号是逐帧触发的滑条，此前一次拖动会产生几十次全量写盘；命令历史也是每执行一条就写一次。现在这些路径只标记「待写」，由定时器收尾，退出前强制 `flush`。**Debounced config writes (250 ms).** Scale, panel-font and terminal-font sliders fire on every frame, so a single drag used to trigger dozens of full rewrites, and command history was written on every command. Those paths now only mark the store dirty; a trailing timer performs the write, with a forced flush on exit.

### 性能 / Performance

- **资源采样不再每秒重枚举挂载点（实测 -89% 主线程开销）。** 用 samply 采样发现 1 Hz 的 `SystemSampler` 每次 tick 要花约 28 ms，其中 92% 来自 `Disks::refresh`——它会对每个挂载点执行 `statfs`。改为每 10 次 tick 才重枚举一次（CPU / 内存 / 网络仍每秒刷新），每次 tick 降到约 3 ms，主线程墙钟占用从 2.82% 降到约 0.4%，同时消除了每秒一次约 28 ms 的周期性主线程停顿。**The resource sampler no longer re-enumerates mounts every second (measured: −89%).** Profiling with samply showed the 1 Hz `SystemSampler` costing ~28 ms per tick, 92% of it in `Disks::refresh` (a `statfs` per mount point). It now re-enumerates only every 10th tick — CPU / memory / network still refresh every second — bringing a tick down to ~3 ms and main-thread wall occupancy from 2.82% to ~0.4%, and removing a ~28 ms main-thread stall every second.

### 修复 / Fixed

- **双击自绘标题栏无法最大化（三平台）。** 标题栏在 pointer-down 时就调用 `win-drag()` 把指针交给系统，第一次点击的 up 不再派发，`double-clicked` 因此永远不满足。改为位移阈值上膛：无位移的双击正常最大化 / 还原，超过 6px 的拖动照常移动窗口。**Double-clicking the custom title bar did not maximize (all three platforms).** The title bar called `win-drag()` on pointer-down, handing the pointer to the system so the first click's up was never dispatched and `double-clicked` could never fire. It now arms on a 6px movement threshold: a double-click without movement maximizes/restores, a longer drag moves the window as before.
- **macOS：交通灯右侧的 28px 让位条双击无反应。** 该区域为不干扰系统窗口拖拽而没有命中区，成了死区——既不在原生标题栏范围内，也没有自己的处理。现补上只处理双击的命中区（**不加** `win-drag`，拖拽继续交给系统），双击即可最大化。**macOS: the 28px strip right of the traffic lights ignored double-clicks.** It deliberately had no hit area so as not to interfere with system window dragging, which left a dead zone. It now handles double-click only (without `win-drag`, so dragging stays with the system).
- **重命名标签后标签条仍显示旧名。** `refresh_panes` 复用窗格旧标签子模型的条件只比较标签 id，而重命名改的是 title，于是被判定为"未变化"继续复用含旧标题的模型。现在比较加入 title：标题变化时派生子模型，纯几何刷新仍复用旧模型，不 churn 标签条。**Renaming a tab left the old title in the strip.** The condition for reusing a pane's previous tab sub-model compared only the tab id, while renaming changes the title. The comparison now includes the title: a title change derives a new sub-model, while purely geometric refreshes still reuse the old one.
- **设置页内容结束后留有一大片滚动空白。** `viewport-height` 原为 `max(可见高度, 内容高度)`，内容不足一屏时被强行撑满；改为严格等于内容高度，有多少设置就滚多少。**Settings left a large empty scroll area past the last item.** `viewport-height` was `max(visible, content)`, forcing a full screen even when the content was shorter; it now equals the content height exactly.
- **关闭标签页会泄漏该标签的资源状态。** `on_pane_tab_closed` 清理了终端缓冲、渲染闸门、SFTP 句柄等六类资源，唯独漏掉 `tab_statuses`（进程列表 / 网络历史 / 磁盘行），而清理函数拿不到它——因为它不在 `TabWireCtx` 里。反复开关标签会持续累积。**Closing a tab leaked its status entry.** The close handler released six kinds of per-tab resources but not `tab_statuses` (process list / network history / disk rows) — the handler could not even reach it, because it was missing from `TabWireCtx`.
- **两处真实文件驱动的终端回归测试此前一直在静默跳过。** 它们读取 `../terminal_chars_test.txt`，而该文件位于 `tests/` 下、cargo 运行测试时的工作目录是包根目录，路径永远解析不到，于是直接 `return`。现改为 `include_bytes!` 编译期嵌入，与 PPK fixture 的做法一致。**Two real-file terminal regression tests were silently skipping.** They read `../terminal_chars_test.txt`, but the file lives under `tests/` while cargo runs tests from the package root, so the read never resolved and the test returned early. They are now embedded at compile time via `include_bytes!`, matching the PPK fixtures.
- **SOCKS5 握手不再无视客户端提供的方法列表。** 之前无论对方是否提供「无认证」都一律回 `05 00`；现在若未提供则按协议回 `05 FF`（no acceptable methods）。**The SOCKS5 handshake no longer ignores the client's method list.** It always answered `05 00` regardless; it now replies `05 FF` when "no authentication" was not offered.
- **收敛了生产路径上的 6 处 `unwrap`/`expect`。** 分布在不同文件里、且同一函数内其它同类调用已经做了降级处理（锁中毒 → 复用数据 / 跳过本次），属于不一致而非设计。现在全仓 `lock().unwrap()` 为 0 处。**Six production-path `unwrap`/`expect` calls were brought in line with their neighbours.** Each sat next to similar calls that already degraded gracefully (poisoned lock → reuse the data / skip this pass); the outliers were inconsistencies, not design. The tree now has zero `lock().unwrap()`.
- **`-D` 动态转发绑定到非本机地址时会在终端输出一条警告**，说明该端口无认证、同网段设备均可借道。**A `-D` forward bound beyond loopback now prints a warning** into the terminal explaining that the port has no authentication and is usable by anything on that network.

## [0.7.5] - 2026-09-09

### 新增 / Added

- **在线一键更新（self_update + GitHub Releases）。** 设置 → 新版本提示新增「手动检查更新」（独立于启动开关）；发现新版本后横幅可「立即更新」：下载（实时进度）→ 自动替换（macOS 整体替换 .app 保留签名，Windows/Linux 原子替换可执行文件）→ 点击重启生效。权限不足或下载失败自动回退浏览器下载，不自行提权。
- **In-app one-click update (self_update + GitHub Releases).** Settings gains a manual "Check now" button (independent of the startup toggle); the banner then offers "Update now": download with live progress, replace in place (macOS swaps the whole .app bundle to keep its signature; Windows/Linux atomically replace the executable), then press Restart. Failures fall back to the browser download; the app never self-elevates.

- **Windows on ARM64 构建：zip + MSI 安装包。** 原生 ARM runner（windows-11-vs2026-arm）产出 zip 与 MSI，与 x86_64 并列。
- **Windows on ARM64: zip and MSI.** A native ARM runner produces both the zip and the MSI alongside x86_64.

- **连接失败时给出可读的原因分类与排查建议。** 认证失败 / 连接超时 / 连接被拒绝 / 网络不可达 / 域名解析失败 / 主机密钥校验失败 / 远端重置，各附行动指引（此前只显示原始错误链）。
- **Readable, actionable connection-failure reasons.** Auth failure / timeout / refused / unreachable / DNS / host-key / reset are classified with next-step guidance instead of a raw error chain.

- **命令输入框支持全选（Ctrl/Cmd+A）。** 多行输入此前没有内建全选，快捷键完全无响应。
- **Select-all in the command input (Ctrl/Cmd+A).** A multi-line TextInput had no built-in select-all, so the shortcut did nothing.

### 变更 / Changed

- **内置壁纸精简为简约·浅 / 简约·暗两张（纯代码绘制，零解码内存），图片壁纸改为用户自行上传。** 移除内嵌 miku/ms 图片（二进制 -579 KB；解码后各 14.7 MB 常驻）与程序绘制的幻想 3048；默认壁纸改为简约·暗，已选旧壁纸的用户自动迁移。
- **Built-in wallpapers trimmed to the two procedural ones (Light / Dark, zero decode memory); image wallpapers are now user-supplied.** The bundled miku/ms images (−579 KB binary; 14.7 MB decoded each) and the painted Fantasy 3048 are gone; the default is Minimal Dark and users of retired built-ins migrate automatically.

- **Windows 构建统一 WiX 4 与 VS2026。** x86_64 与 ARM64 的 MSI 都用 WiX 4 CLI 从同一 main.wxs 构建（cargo-wix/WiX 3 已移除）；两个 Windows 构建均运行 VS2026 工具链镜像。
- **Windows packaging unified on WiX 4 and VS2026.** Both architectures' MSIs build from one main.wxs via the WiX 4 CLI (cargo-wix/WiX 3 removed); both Windows builds run on VS2026 toolchain images.

- **emoji 解码缓存升级为近似 LRU（上限 512，约 10 MiB）。** 此前无上限，滚动含大量不同 emoji 的输出会持续累积（全集可到 70 MiB+）。
- **Emoji decode cache is now approximate-LRU (cap 512, ~10 MiB).** Previously unbounded, it accumulated across long sessions full of distinct emoji.

- **依赖清理：移除未使用的 russh-keys 直接依赖。**
- **Deps: removed the unused direct russh-keys dependency.**

### 修复 / Fixed

- **WiX 4 构建链修复**：UI 扩展缺失（WIX0144）、版本号含 v 前缀 / dispatch 时取分支名、Custom 条件语法（WIX0400）、ARM64 要求 InstallerVersion ≥ 500（WIX1143）。
- **WiX 4 build chain fixes**: missing UI extension (WIX0144), version carried the "v" prefix / branch name on dispatch, Custom condition syntax (WIX0400), InstallerVersion < 500 rejected for ARM64 (WIX1143).

## [0.7.4] - 2026-09-06

### 新增 / Added

- **Windows on ARM64 提供 MSI 安装包，且 x86_64 与 ARM64 统一改用 WiX 4。** ARM64 版现随 `rudder-<版本>-windows-aarch64.msi` 一同发布。因 cargo-wix 驱动的 WiX 3 工具集不支持 ARM64，安装包整体迁移到 **WiX 4 CLI**：`wix/main.wxs` 成为唯一的 WiX 4 定义文件（保留 v0.6.5 安装位置迁移逻辑与主程序组件的固定 GUID），x86_64 与 ARM64 通过 `-arch` 与各自的 UpgradeCode 构建；cargo-wix 与 WiX 3（choco wixtoolset）依赖已移除。安装包为 best-effort：工具链异常不会阻塞 zip 发布。
- **MSI for Windows on ARM64, with x86_64 unified on WiX 4.** ARM64 builds now ship `rudder-<version>-windows-aarch64.msi`. Since the WiX 3 toolset driven by cargo-wix has no ARM64 support, packaging moved to the **WiX 4 CLI**: `wix/main.wxs` is now the single WiX 4 source (keeping the v0.6.5 install-location migration search and the pinned main-executable component GUID), and both architectures build from it via `-arch` plus their own UpgradeCode. The cargo-wix and WiX 3 (choco wixtoolset) dependencies are gone. MSI builds stay best-effort so a toolchain hiccup never blocks the .zip.

## [0.7.3] - 2026-09-05

### 新增 / Added

- **在线一键更新（self_update + GitHub Releases）。** 设置 → 新版本提示新增「手动检查更新」（独立于启动开关）；发现新版本后横幅可「立即更新」：下载（实时进度）→ 自动替换（macOS 整体替换 .app 保留签名，Windows/Linux 原子替换可执行文件）→ 点击重启生效。权限不足或下载失败自动回退浏览器下载，不自行提权。
- **In-app one-click update (self_update + GitHub Releases).** Settings → New version prompt gains a manual "Check now" button (independent of the startup toggle); when a new release is found the banner offers "Update now": download with live progress, replace in place (macOS swaps the whole .app bundle to keep its signature; Windows/Linux atomically replace the executable), then press Restart. Unwritable paths or download failures fall back to the browser download; the app never self-elevates.

- **SFTP 下载断点续传。** 下载被取消或出错时保留半截文件（面板标注「已取消（可续传）」），再次下载同一文件自动从断点继续。
- **SFTP download resume.** Cancelled/failed downloads keep the partial file (marked "Cancelled (resume-able)") and the next download of the same file resumes from that offset.

- **双击选词 / 三击选行。** 终端双击选中整词、三击选中整行（alacritty 原生语义选区）。
- **Double-click word / triple-click line selection.** Native alacritty Semantic/Lines selection.

- **查找支持上下导航。** 查找栏 Enter 跳下一个匹配、Shift+Enter 跳上一个，循环回绕并刷新高亮。
- **Find navigation.** Enter jumps to the next match, Shift+Enter to the previous one, wrapping around with refreshed highlights.

- **新增 Windows on ARM64 构建（aarch64-pc-windows-msvc）。** 原生 ARM runner（windows-11-arm）产出 `rudder-<版本>-windows-aarch64.zip`；MSI 暂不支持 ARM64（WiX 3 限制），一键更新按架构匹配对应资产。
- **Windows on ARM64 build (aarch64-pc-windows-msvc).** A native ARM runner (windows-11-arm) produces `rudder-<version>-windows-aarch64.zip`; MSI stays x86_64-only (WiX 3 limitation) and self-update picks the matching asset per architecture.

### 修复 / Fixed

- **取消一次凭据对话框不再导致会话永久无法连接；输错密码（未记住）可重新弹出输入。**
- **Cancelling the credential dialog no longer bricks the session; a wrong password (not remembered) re-prompts on retry.**

- **文件夹传输可取消且显示聚合进度行**（原先取消按钮无效、每文件一行导致面板 O(n²) 卡顿）。
- **Folder transfers are cancellable with a single aggregate progress row** (the cancel button was a no-op and one row per file stalled the panel).

- **关闭会话清理外部编辑器临时目录**；资源监控恢复路径加 3s 超时并关闭被覆盖的旧通道（不再冻结约 90s 或泄漏服务端监控循环）。
- **External-editor scratch dirs are cleaned on session close**; the resource-monitor resume path gains a 3s timeout and closes replaced channels (no more ~90s freeze or leaked server-side loops).

- **终端渲染修复：** 同文换色（缓存增加样式比较）、SGR 真彩色分量 21/53 不再误判、Tab 展开截断到行尾、OSC 52 扫描全部 ESC（剪贴板不再随机失效）、单独按修饰键不再丢失回滚位置。
- **Terminal rendering fixes:** same-text restyles now repaint (style-aware cache), true-colour SGR components 21/53 no longer misparse, tab stops clamp to the line end, OSC 52 scans every ESC (clipboard writes no longer randomly dropped), lone modifier presses no longer snap the scrollback away.

- **zmodem：** 收尾不再吞掉提示符首字符（dev@host 不再变成 v@host）；接收同名文件自动加 .1/.2 序号不再覆盖。
- **zmodem:** the closing drain no longer eats prompt characters (dev@host stays dev@host); same-name downloads get .1/.2 suffixes instead of overwriting.

- **单行超长粘贴（如 100KB base64）现在也会弹确认审查**，不再直灌 PTY。
- **Single-line oversized pastes (e.g. 100KB base64) now go through the review dialog** instead of streaming straight into the PTY.

- **resize/reflow 后保持回滚位置**（clamp 到新历史），传输面板自动淘汰超过 200 行的已完成记录。
- **Scrollback position survives resize/reflow** (clamped to the new history) and the transfer panel auto-evicts finished rows past 200.

## [0.7.2] - 2026-08-31

### 新增 / Added

- **会话标签支持右键重命名（源自上游 `2834bde` 独立部分）。** 标签右键菜单新增「重命名会话」：弹窗预填当前标题，提交即改显示名；留空提交恢复保存的会话名。纯显示覆盖，不触碰配置。
- **Rename an open session's tab (from upstream `2834bde`).** A new Rename entry in the tab context menu renames the display title; an empty name restores the saved session name. Display-only, config untouched.

- **欢迎页主机卡片支持拖拽排序与跨分组拖拽（合入上游 `2834bde` + `8bf1185`）。** 按住主机卡片上下拖动即可在同组内排序（跨页拖动不中断），越过分组边界时自动移入相邻组；搜索过滤或内置系统行不可拖拽，顺序持久化保存。
- **Drag-to-reorder and cross-group drag for Welcome host cards (upstream `2834bde` + `8bf1185`).** Drag a host card to reorder it among its group (survives page flips) or across a group boundary into the neighbour; disabled while searching and for built-in rows, and the order persists.

- **终端字体双粒度缩放与专注模式（合入上游 `0bd5fdc` 剩余部分）。** Ctrl+=/-/0（macOS ⌘）缩放当前会话字体，加 Shift 则缩放全局默认；Ctrl+Alt+Z（macOS ⌥⌘Z）切换专注模式（隐藏侧栏/工具栏，仅留终端），并持久化偏好。
- **Two-level font zoom and zen mode (upstream `0bd5fdc`, remaining part).** Ctrl+=/-/0 (⌘ on macOS) zooms the current session's font, Shift adds the window-wide default; Ctrl+Alt+Z (⌥⌘Z) toggles zen mode (sidebar/toolbar hidden, terminal only) with the preference persisted.

- **传输管理工具栏视觉改进（合入上游 `0658dd3` 的 slint 部分）。** 工具栏标题与传输方向色区分，传输进行时标题旁显示呼吸状态灯；批量操作按钮间距与悬浮反馈对齐。
- **Transfer toolbar visual polish (upstream `0658dd3`, slint part).** A titled toolbar with direction-coloured rows and a breathing activity lamp while transfers run; batch-action buttons gain consistent spacing and hover feedback.

- **SSH 会话支持 rz 批量上传（#308，合入上游 5 个 commit）。** 远端执行 `rz` 后本机弹出文件选择，走 ZMODEM 协议上传；支持断点续传、CRC-16/32 自动协商与 8 KiB 块上限（对齐 lrzsz 接收缓冲）。
- **rz batch uploads over SSH (#308, five upstream commits).** Running `rz` remotely opens a local file picker and uploads over ZMODEM with resume, CRC-16/32 negotiation and the 8 KiB block cap that matches lrzsz's receiver buffer.

- **expect-send 登录触发器（#212，合入上游 `c915636`）。** 会话设置新增「登录触发器」：按「期待文本 → 发送文本」规则在登录阶段自动应答（支持连续多级触发与应答后回车选项）。
- **expect-send login triggers (#212, upstream `c915636`).** Sessions gain expect/send rules that answer interactive login prompts automatically, with multi-stage chains and an optional trailing Enter.

- **SFTP 下载冲突处理（合入上游 `0738bf1`）。** 下载目标已存在时弹窗提供「替换 / 共存（自动编号）/ 取消」；共存命名沿用已有「(n)」规则并处理无扩展名文件。
- **SFTP download-conflict handling (upstream `0738bf1`).** A dialog offers replace / keep-both (auto-numbered) / cancel when the local target exists; the numbered naming also covers extension-less files.

- **内置编辑器支持查找与替换（#287，合入上游 `f9dd09d`）。** Ctrl+F 打开查找栏：上一个/下一个、全部替换与计数，跨长文件稳定（限制 100k 行以内）。
- **Find & replace in the built-in editor (#287, upstream `f9dd09d`).** Ctrl+F opens a find bar with previous/next, replace-all and match counts, stable on files up to 100k lines.

- **回车键确认多行粘贴（#392，合入上游 `14e9f35`）。** 粘贴含换行的内容时按 Enter 确认发送、Esc 取消，避免误触；单行粘贴行为不变。
- **Enter confirms multi-line paste (#392, upstream `14e9f35`).** Pasting multi-line content now requires Enter to send or Esc to cancel; single-line pastes are unchanged.

- **命令栏显隐切换（合入上游 `0bd5fdc` 第一部分）与侧栏偏好同步持久化（`c915636` 第二部分）。** 命令栏可用快捷键/菜单随时隐藏，侧栏显隐与宽度偏好随每次操作即时落盘。
- **Command-bar toggle (upstream `0bd5fdc` part 1) and persisted sidebar preference (part 2 of `c915636`).** The command bar hides via a shortcut/menu; sidebar visibility and width persist immediately.

- **终端鼠标事件转发（合入上游 `d8eff40`）。** btop/htop/mc 等开启鼠标协议的 TUI 应用现在可以直接用鼠标操作：点击、拖拽、释放按远端请求的编码（X10/SGR）转发给 PTY；按住 Shift 点击仍是本地选择；滚轮在 tmux `mouse on` 时转发真实滚轮键码。
- **Terminal mouse forwarding (upstream `d8eff40`).** TUI apps that enable a mouse protocol (btop/htop/mc) now receive clicks, drags and releases in the encoding they requested (X10/SGR); Shift+click still selects locally, and the wheel sends real button codes when tmux has `mouse on`.

### 修复 / Fixed

- **macOS 配置与日志统一走官方路径。** 数据不再写入应用包旁的 `config/`、`log/` 目录（`/Applications` 通常只读），全部收敛到 `~/Library/Application Support/dev.rudder.rudder`（sessions/密钥/known_hosts/log/字体）；旧的 exe 旁数据首次启动自动迁移。Windows 保持 exe 旁专用不变。
- **macOS data & logs now use the official per-user location.** Data no longer lands in `config/`/`log/` beside the app bundle (`/Applications` is normally read-only); everything lives under `~/Library/Application Support/dev.rudder.rudder` (sessions/keys/known_hosts/log/fonts), with a one-time migration from any previous exe-adjacent config. Windows keeps its exe-adjacent layout.

- **macOS 外部字体支持应用旁目录（只读回退）。** 除了官方字体目录外，手动在 `/Applications/rudder.app/Contents/MacOS/rudder/config/fonts` 放置的字体也会被扫描加载；官方目录（`~/Library/Application Support/dev.rudder.rudder/fonts`）仍是推荐位置并自动创建。
- **macOS external fonts also load from an app-adjacent directory (read-only fallback).** Besides the official fonts dir, fonts placed manually in `/Applications/rudder.app/Contents/MacOS/rudder/config/fonts` are scanned too; the official `~/Library/Application Support/dev.rudder.rudder/fonts` remains the recommended, auto-created location.

- **历史命令下拉恢复最新命令排在最后（合入上游 `5699593`，0.7.1 回退 #331）。** 下拉列表不再反转存储顺序（最旧在前、最新在后），与输入框 ↑/↓ 召回顺序一致；打开时默认高亮最新命令。
- **Command-history dropdown shows newest at the bottom (upstream `5699593`, 0.7.1 revert of #331).** The dropdown no longer reverses storage order (oldest first, newest last), matching the ↑/↓ recall direction; the newest entry is highlighted on open.

- **会话「重命名」弹窗修复。** 弹窗此前依赖父容器尺寸，特定布局下被压缩成一条竖向窄条而无法使用；现改为按窗口根尺寸定位的固定尺寸对话框，居中显示、按钮可正常点击。
- **Rename-session dialog fixed.** The dialog previously relied on its parent container's size and could collapse into a narrow vertical strip on some layouts; it is now a fixed-size dialog positioned against the window root, centred and fully clickable.

- **标签栏 all-tabs 菜单图标显示为方框（tofu）修复。** 图标码位此前未指定图标字体，回退到默认 UI 字体导致缺字。
- **Tab-bar all-tabs icon rendered as a tofu box.** The Material Icons codepoint lacked an explicit icon-font family and fell back to the UI font.

- **i18n 补齐。** 修复 49 个界面文案在中英文切换时仍显示英文的问题（`.po` 缺失条目，含右键菜单「重命名会话/合并面板」、会话对话框「终端字符集/高级选项」等）；字体下拉分组标题、壁纸对话框标题、端口转发错误提示等 7 处硬编码文案补齐双语；字符集编码下拉各选项接入翻译。
- **i18n completion.** 49 UI strings that stayed English after switching languages are now translated (missing `.po` entries: tab context menu, session dialog, encoding, tunnels…); 7 hardcoded strings gained bilingual variants (font-group headers, wallpaper dialog, port-forward errors); the charset combo box entries now go through translation.

- **Linux 打包修正（合入上游 `1128c66` / `a5d3fc3`）。** desktop 条目 Categories 规范化为 `Network;TerminalEmulator;`（多主分类会让 GNOME 应用网格索引不一致）；安装脚本新增 `--system` 系统级安装模式（/usr/local + sudo），默认仍是免 root 的用户级安装，系统级安装会清理过期的用户级启动器。
- **Linux packaging fixes (upstream `1128c66` / `a5d3fc3`).** Desktop Categories normalised to `Network;TerminalEmulator;` (multiple main categories break GNOME app-grid indexing); the install script gains a `--system` mode (/usr/local via sudo) while staying per-user by default, and a system-wide install now removes a stale per-user launcher.

- **修复会话重连泄漏 SSH/PTY 线程（架构评审发现）。** 断线后按 Enter 重连时，旧会话句柄此前只从表里移除而未发送关闭命令（`SessionHandle` 无 Drop 实现），导致每重连一次泄漏一组 worker 线程；现改为先关闭再移除。应用退出路径的清理项同步对齐。
- **Fixed a reconnect resource leak (architecture review).** Reconnecting after a disconnect only *removed* the old session handle without closing it (SessionHandle has no Drop impl), leaking a worker-thread pair per reconnect; handles are now closed before removal, and shutdown cleanup is aligned.

- **消除两处 panic 隐患。** SFTP「共存」命名的 `unreachable!` 在生产路径上改为有界编号 + 时间戳降级；SSH 回显剥离的隐式不变式改为显式 `Option`（行为不变，省一次字符串扫描）。
- **Removed two panic hazards.** The `unreachable!` in SFTP keep-both naming is now a bounded loop with a timestamp fallback; the SSH echo-stripping invariant is expressed as an explicit `Option` (no behaviour change, one less scan).

- **OSC 52 剪贴板写入改为单 worker 线程 + 有界队列。** 此前每条剪贴板序列派生一个线程，远端输出可导致线程放大；现合并为只写最新值、永不阻塞终端。
- **OSC 52 clipboard writes now go through one bounded worker.** A thread per sequence could be amplified by remote output; writes are now coalesced to the newest value and never block the terminal.

- **31 处热路径锁操作改为降级处理。** `panic = "abort"`（release）下锁中毒等于进程消失；渲染门、标签关闭、侧栏刷新、系统采样器等 UI/会话热路径的 `lock().unwrap()` 统一改为「跳过本次、下轮重试」，并顺带消除三处结构相同的设置应用样板（收敛为公共辅助）。
- **31 hot-path lock calls now degrade gracefully.** With release `panic = "abort"`, a poisoned mutex killed the whole client; render gates, tab close, sidebar refresh and the sampler now skip the affected pass and retry next tick. Three identical settings-applier blocks were also collapsed into one helper.

- **SFTP 列表重建后清空勾选计数（合入上游 `0658dd3` 的 bug 修复部分）；编辑器聚焦延迟到下一事件循环（#386，`46d323c`）；窄工具栏固定显示「上一级」（`d1aa6aa` 部分）。**
- **SFTP selection count resets after a listing rebuild (upstream `0658dd3` bug part); editor focus defers one event loop (#386, `46d323c`); the narrow toolbar keeps its Up button (`d1aa6aa` part).**

- **Dropbear 连接秒断与提示符重复修复（合入上游 `cc44d8c`）。** 兼容 Dropbear 服务器 banner-less 的早期握手，不再误判断开；banner-less 主机的提示符不再重复显示。
- **Dropbear instant-disconnect and duplicate-prompt fix (upstream `cc44d8c`).** Early handshakes from banner-less Dropbear servers are no longer misread as a disconnect, and their prompts no longer repeat.

### 性能 / Performance

- **渲染缓存判等前移（架构评审 P2）。** 可见行在缓存命中时不再执行两次 String 分配（判等改用借用切片，仅在写入时构造 owned 值）；24–50 行 × 10–30 fps 下每秒消除数百到上千次无谓分配。
- **Render cache compares before allocating (review item P2).** Cache hits no longer perform two String allocations per visible row per frame (borrowed-slice compare; the owned copy is built only on write) — hundreds to thousands of needless allocations per second eliminated at 24–50 rows × 10–30 fps.

- **回滚视图按绝对行号缓存（架构评审 P1）。** 浏览历史时内容不变，此前每帧对每个可见行全量重算（含 22 条高亮正则）；现按 grid 行号缓存、主题/高亮规则变更自动失效，滚动浏览明显更流畅。
- **Scrollback rows are cached by absolute grid line (review item P1).** Scrolling a static history no longer re-highlights every visible row each frame (22 regexes); the cache invalidates on theme/rule changes, making history browsing noticeably smoother.

### 内部 / Internal

- **ZMODEM 协议层可测化 + 11 项协议测试。** 把字节流抽象为 `ZmodemIo` trait（内存流可注入测试），握手/帧解析/CRC 校验/转义/关闭握手首次获得覆盖；测试从 216 增至 229。
- **ZMODEM protocol layer made testable, +11 protocol tests.** The byte stream is abstracted behind a `ZmodemIo` trait so an in-memory stream drives the real state machine; handshake, framing, CRC, escaping and the close handshake are now covered. Tests: 216 → 229.

- **剩余 41 处锁操作补齐中毒恢复（架构评审 A1 收尾）。** 8/29 的热路径降级处理后，`app.rs`/`sftp.rs`/终端与采样器中残余的 `lock().unwrap()` 统一改为 `unwrap_or_else(into_inner)`，`panic = "abort"` 下锁中毒不再有崩溃路径。
- **Remaining 41 lock sites now degrade gracefully (review A1 wrap-up).** After the 8/29 hot-path pass, the leftover `lock().unwrap()` calls in `app.rs`/`sftp.rs`/terminal and sampler code use `unwrap_or_else(into_inner)`; a poisoned mutex no longer has a crash path under `panic = "abort"`.

- **AUR 包名迁移：`meatshell-bin` → `rudder-bin`。** 发布工作流、PKGBUILD（pkgname/url/source/安装路径）与 AUR README 全套对齐 Rudder 仓库与产物命名。
- **AUR package migrated: `meatshell-bin` → `rudder-bin`.** The publish workflow, PKGBUILD (pkgname/url/sources/paths) and AUR README now match the Rudder repository and release artifact naming.

- **`app.rs` 模块拆分（阶段 A+B，源自架构评审方案）。** 渲染票据、窗口几何、窗格布局、字体选择、更新检查、系统采样、标题栏控制 7 个职责迁出为独立模块，`app.rs` 从 7342 行降至 5925 行（-1417 行），行为零改动；顺带复活 2 个被悬空 cfg 意外禁用的窗口测试。
- **`app.rs` split into focused modules (stages A+B of the review plan).** Render ticketing, window geometry, pane layout, font selection, updater, sampler and window chrome moved out; `app.rs` shrank 7342 → 5925 lines with zero behaviour change, and 2 tests silently disabled by orphaned `cfg` attributes were revived.

## [0.6.15] - 2026-08-25

### 新增 / Added

- **SSH 终端支持多字符集（#338，合入上游 `7742c80`）。** 会话高级设置新增终端编码选择（UTF-8/GBK/Big5/Shift_JIS/EUC-KR/Windows-1252）：出站按键按会话编码转码，入站输出用有状态解码器还原（跨数据包的多字节字符正确拼接）；FinalShell 导入的编码设置随之生效。
- **Per-session character encoding for SSH terminals (#338, upstream `7742c80`).** Advanced settings gain an encoding selector; keystrokes are re-encoded outbound and the stream is decoded inbound with a stateful codec that survives packet splits. FinalShell-imported encodings now apply.

- **完整的单行 JSON 输出自动美化与着色（合入上游 `39cd57c`）。** 仅当整行可解析为对象/数组时重排缩进并按令牌着色（键青、字符串绿、数字洋红、布尔黄、null 灰）；提示符、部分 JSON 与非 SGR 控制序列逐字节保留。设置 → 输出高亮可关闭，切换即时作用于所有标签。
- **Automatic pretty-printing and colouring of complete JSON lines (upstream `39cd57c`).** Only whole-line parseable objects/arrays are re-indented and token-coloured; prompts, partial JSON and non-SGR controls are preserved. Toggle under Interface → Output highlighting, applied to live tabs instantly.

- **快速连接支持按名称/主机搜索（重做 #264，合入上游 `547b588`）。** 搜索框实时过滤保存会话、内置本地与 WSL 会话（忽略大小写与首尾空白），匹配分组临时展开、清空即恢复；新增清除按钮、无结果提示与可访问标签。
- **Quick Connect host search by name or host (rework of #264, upstream `547b588`).** A live search box filters saved, built-in and WSL sessions case-insensitively, force-expanding matching groups until cleared; clear button, empty-result hint and accessible labels included.

- **支持导入 SSH config 的 Include 指令（#341，合入上游 `3ad25cb`）。** 递归展开 `~/.ssh/config` 的 Include（相对路径、波浪号与 glob），带循环引用与深度上限防护；导入器仍只提取会话所需的少量字段。
- **Support SSH config `Include` directives when importing (#341, upstream `3ad25cb`).** Includes are expanded recursively (relative paths, tilde, glob) with cycle and depth guards; the importer still only extracts the few fields a session needs.

- **命令栏输入时自动展示匹配的历史命令提示（#349，合入上游 `087ff59`）。** 输入即过滤历史，↑/↓ 在候选间选择、Tab 补全、Esc 关闭；Ctrl+R 的完整历史搜索保留。
- **Show matching command-history suggestions while typing in the command bar (#349, upstream `087ff59`).** Live filtering with ↑/↓ selection, Tab completion and Esc dismissal; the full Ctrl+R history search is retained.

- **快捷命令管理对话框支持组内排序与完整 GUI 管理（#310，合入上游 `f7b49cf` + `aedc859`）。** 管理列表新增上移/下移并持久化同组顺序；命令输入框改为多行可滚动编辑，对话框右下角可拖拽调整大小（运行期间保持）。
- **In-group reordering and full GUI management for quick commands (#310, upstream `f7b49cf` + `aedc859`).** The manager gains move-up/down actions that persist per-group order; the command field becomes a multi-line scrolling editor and the dialog is drag-resizable for the session.

- **WSL 支持多配置启动项与默认启动目录（合入上游 `a64097e`）。** 设置 → WSL 页可添加多个启动项（名称、发行版可选、启动目录），欢迎页按配置展开独立入口；发行版留空用 Windows 默认，`~` 打开所选用户主目录。Rudder #352 的显式登录 Shell 启动方式保留，不回退 Arch/fish 修复。
- **Multiple WSL profiles with startup directories (upstream `a64097e`, adapted).** A new Interface → WSL page manages launch entries (name, optional distribution, startup directory) that expand into separate Welcome-page entries. Rudder's #352 explicit login-shell launch is preserved on top of `--distribution/--cd`.

- **标签栏新增「全部会话」下拉菜单，侧栏隐藏时自动暂停资源监控（合入上游 `b17da25`）。** 标签栏右缘常驻下拉入口，拥挤时也能快速切换任意会话；折叠侧栏后 SSH 会话的资源/进程监控通道被关闭（远端轮询停止），恢复可见时自动重开，系统采样定时器同步跳过刷新。
- **All-tabs dropdown menu; resource monitoring pauses while hidden (upstream `b17da25`).** A stable right-edge entry point lists every open session; collapsing the sidebar closes each SSH session's monitor channels (remote polling stops entirely) and they reopen when the sidebar returns. Upstream's zen-mode coupling does not apply to Rudder.

- **支持导入 FinalShell 连接导出（合入上游 `8a81341`）。** 导入向导同时识别 Rudder 与 FinalShell 的 JSON 导出：自动解析其基于 java.util.Random + MD5 派生 DES 密钥的密码加密（GBK 回退），导入后密码照常加密落盘；仅支持 SSH + 密码认证类型。
- **Import FinalShell connection exports (upstream `8a81341`).** The importer accepts both Rudder and FinalShell JSON exports: FinalShell's java.util.Random/MD5-derived DES passwords are decrypted (GBK fallback) and re-encrypted at rest like any other session. SSH + password auth types only.

- **优化侧栏快速连接的服务器信息显示（#339，合入上游 `c8832de`）。** 窄侧栏中的会话行改为两行紧凑布局，首行名称、次行始终显示 `用户@主机:端口`，避免固定宽度列裁掉 IP 地址；完整欢迎页保留原分栏布局。
- **Improve server details in the Quick Connect sidebar (#339, upstream `c8832de`).** Session rows in the narrow sidebar use a compact two-line layout — name first, `user@host:port` always visible beneath — while the full Welcome page keeps its column layout.

- **支持双击标签复制连接（#340，合入上游 `790365d`）。** 双击任意终端会话标签会创建一条独立的新连接，与右键"复制连接"一致；欢迎页标签不会被复制，现有单击选择和拖动排序/分屏行为保持不变。
- **Support duplicating connections by double-clicking tabs (#340, upstream `790365d`).** Double-clicking any terminal session tab now opens an independent duplicate connection, matching the context-menu action. The Welcome tab is excluded; single-click selection and drag reorder/split behavior remain unchanged.

### 修复 / Fixed

- **修复 SSH 辅助通道导致严格服务器断开主连接的问题（#264 后续，合入上游 `547b588`）。** 资源/进程/系统信息监控通道改为在会话主循环内串行开启（错峰 750ms/1500ms/2500ms），每个通道 3 秒超时、失败不阻塞后续阶段——不再在独立任务里并发抢开通道，避免部分 SSH 服务器在首条监控通道开启瞬间关闭主 PTY。
- **Fix strict SSH servers dropping the primary connection during auxiliary channel startup (#264 follow-up, upstream `547b588`).** Monitor channels now open serially from the session pump (750/1500/2500 ms staggered, 3 s timeout each, failures non-blocking) instead of from detached concurrent tasks.

- **修复内置 PowerShell/CMD/WSL 行右键弹出空白菜单的问题（#336，合入上游 `17110e5`）。** 这些内置会话没有编辑/移动/删除动作，此前右键会弹出一个空白矩形（看似输入框）；现在对 system-row 不再弹出菜单。
- **Fix the empty context menu popping up on built-in PowerShell/CMD/WSL rows (#336, upstream `17110e5`).** Built-in rows have no edit/move/delete actions, so right-clicking used to open a blank rectangle; the popup is now suppressed for them.

- **彻底修复欢迎页侧栏切换闪退（#323 后续，合入上游 `9d9de68` + `b24deb6`）。** 双向绑定属性的变更、配置保存与分屏刷新整体延迟到 Switch 回调返回之后执行，避免 Windows 下同步销毁 Switch 自身的组件树；普通欢迎页的焦点获取也延迟到下一轮事件循环，规避 Windows AccessKit 构建无障碍树时重入 Slint/winit 触发 `RefCell already borrowed`。Ctrl+Tab 标签循环能力保留。
- **Fully fix the welcome sidebar toggle crash (#323 follow-ups, upstream `9d9de68` + `b24deb6`).** The bound-property update, persistence, and pane refresh are all deferred until after the Switch callback returns; welcome-page focus acquisition is likewise deferred, preventing AccessKit re-entry. Ctrl+Tab cycling is preserved.

- **修复通过命令栏启动 `top`、`iftop` 等程序后 `q` 难以退出的问题（#345，合入上游 `22a8cc9` 的焦点部分）。** 命令框、快捷命令和历史记录的所有"立即执行"入口现在在发送命令后把键盘焦点安全地交还终端（复用 `focus-pending` 延迟聚焦机制），后续 `q`、方向键等交互按键直接到达远端 TUI；仅填充不执行的入口仍保留输入框焦点。
- **Fix `q` not exiting `top`/`iftop` launched from the command bar (#345, focus half of upstream `22a8cc9`).** Every immediate-execution path now returns keyboard focus to the terminal via the existing deferred-focus mechanism; fill-only entries keep input focus.

### 跳过说明 / Skipped

- 上游 `22a8cc9` 同时把"确认多行粘贴 / 额外粘贴快捷键"两个设置移入新的"输入"页——这两个设置项本身是上游特性，Rudder 未引入（粘贴确认对话框为自研 #271、恒开启），故该部分不合入。

- **修复 Windows 右键打开终端查找时闪退的问题（#343，合入上游 `a30ebfc`）。** 查找输入框延迟到弹窗事件分发与首轮布局完成后再聚焦，避免 Windows 的 IME/无障碍焦点处理重入 Slint 运行时；`Ctrl+F` 与右键"查找"仍会自动聚焦。
- **Fix the Windows crash when opening terminal Find from the context menu (#343, upstream `a30ebfc`).** The find input now defers focusing until popup event dispatch and the first layout pass finish; Ctrl+F and right-click → Find still auto-focus.

- **防止不同服务器的同名文件在外部编辑时互相覆盖（#318，合入上游 `4f8176f`）。** 外部打开/编辑使用按连接隔离的临时目录（临时目录名含主机与端口），本地文件名加入服务器地址；编辑监视器通过新增的 `UploadEdited` 命令把修改上传到原始远端完整路径，不再从带前缀的临时文件名推导目标。
- **Prevent same-named files from different servers colliding during external editing (#318, upstream `4f8176f`).** External open/edit now uses a connection-isolated temp directory and includes the server address in the local filename; the edit watcher uploads via a new `UploadEdited` command targeting the exact original remote path.

- **降低键盘输入后的字符回显延迟（合入上游 `5bdf46c`）。** 检测到真实按键发送后，对应会话在 180 ms 交互窗口内把终端刷新间隔从约 33 ms 降至约 8 ms，本地 CMD/PowerShell/WSL 与低延迟 SSH 会话的逐字输入更跟手；停止输入自动恢复原限速，滚屏阅读仍用低频刷新。
- **Reduce character-echo latency after keyboard input (upstream `5bdf46c`).** After a real key is sent the session temporarily lowers its render interval from ~33 ms to ~8 ms for a 180 ms window, falling back automatically when typing stops; scrolled-back views keep their lower refresh rate.

- **运行状态页挂载点容量单位支持 TB/PB（合入上游 `7602a6d`）。** `format_size` 改为循环除 1024 的通用换算，覆盖 B→PB 全部主流单位；TB 及以上保留两位小数。
- **Mount-point sizes on the status page now support TB/PB units (upstream `7602a6d`).** `format_size` uses a generic divide-by-1024 loop covering B through PB; two decimal places for TB and above.

- **修复系统信息弹窗表格列对齐与长内容截断的问题（合入上游 `3ffe1c9`）。** 单元格改按行宽固定比例定位，所有表格逐列对齐；长内容（挂载点路径、CPU 明细、宽表头）自动按字符换行，行高自适应，不再以省略号截断。
- **Align system-info table columns and wrap long cell content (upstream `3ffe1c9`).** Cells are placed at fixed fractions of the row width so columns align across all tables; overlong content wraps onto a second line with content-sized row heights instead of being elided.

- **修复 SFTP 文件列表名称左侧图标不显示的问题（合入上游 `d268a3f`）。** 条目行改用 Material Icons 独立图标列（folder / insert_drive_file）替代内嵌 emoji，避免字体回退导致图标缺失；目录/文件配色保持不变。
- **Fix missing icons next to SFTP file/folder names (upstream `d268a3f`).** Entry rows now use a dedicated Material Icons glyph column instead of inline emoji, avoiding font-fallback icon loss; dir/file coloring unchanged.

- **修复 WSL 发行版默认 Shell 为 fish 时终端无输出的问题（#352，合入上游 `3cf53ee`）。** 现在在发行版内读取 passwd 登录 Shell 并以登录模式显式启动，不再依赖 wsl.exe 的隐式选择；解析失败时回退 `SHELL` 或 `/bin/sh`。
- **Fix blank terminal when the WSL default shell is fish (#352, upstream `3cf53ee`).** The login shell is now resolved from passwd inside the distribution and launched explicitly in login mode instead of relying on implicit `wsl.exe` selection, falling back to `SHELL` or `/bin/sh`.

- **修复 Fedora 等非 Debian Linux 桌面按下 Ctrl 即触发终端快捷键的问题（#369，合入上游 `67203f4`）。** Linux 下 Slint/winit 可能把裸 Control 上报为 `U+0011`/`U+0016`；过滤范围从 Debian 系扩展到所有 Linux 发行版。真正的 Ctrl+Q/V/X 仍由最终字母事件生成。
- **Fix bare Ctrl triggering terminal shortcuts on Fedora and other non-Debian Linux desktops (#369, upstream `67203f4`).** Slint/winit may report a physical Control press as `U+0011`/`U+0016`; filtering now applies to every Linux distribution. Genuine Ctrl+Q/V/X chords still come from the final letter event.

- **修复 macOS 设置弹窗滚轮事件穿透到终端的问题（合入上游 `a8c4cf1`）。** 原生滚轮回退路径在 Slint 命中测试之前运行，现在设置弹窗打开时不再把部分累积的滚动手势带入其背后的终端。
- **Fix settings wheel events leaking into the macOS terminal (upstream `a8c4cf1`).** The raw wheel fallback runs before Slint hit testing; when the settings modal is open the accumulated gesture is now reset instead of targeting a terminal behind the dialog.

- **修复 macOS 使用 `Ctrl+Space` 切换输入法时误删字符（#348，合入上游 `ea45029`）。** 部分 macOS 输入法会把裸 Control 错误上报为 `U+0008`；该标记现在仅在 macOS 输入边界被过滤，不再作为 Backspace 发送到终端。Windows、Linux 及真正由最终字母事件生成的 Ctrl+H 不受影响。
- **Fix character deletion when switching macOS input methods with `Ctrl+Space` (#348, upstream `ea45029`).** Some macOS input methods report bare Control as `U+0008`; that marker is now filtered only at the macOS input boundary instead of being sent as Backspace. Windows, Linux, and genuine Ctrl+H generated from the final letter event remain unchanged.

- **修复 macOS 无法在文件选择器中选择无扩展名 OpenSSH 私钥的问题（#325，合入上游 `bb34bbf`）。** macOS 的私钥浏览器不再按扩展名过滤，可直接选择 `~/.ssh/id_ed25519`、`id_rsa` 等标准私钥；Windows 和 Linux 保持原有文件过滤行为。
- **Fix selecting extensionless OpenSSH private keys on macOS (#325, upstream `bb34bbf`).** The macOS private-key picker no longer filters by extension, allowing standard files such as `~/.ssh/id_ed25519` and `id_rsa` to be selected directly. Windows and Linux retain their existing file filters.

## [0.6.14] - 2026-08-22

### 清理 / Cleanup

- **移除死代码与冗余注释 / Remove dead code and redundant comments**: 删除 app.rs 中 3 个未使用的测试模块（process_row_tests、port_forward_draft_tests、history_view_tests）；删除冗余函数 is_special_partition；简化 handle_file_drop、mount_filter / hide_special_partitions；清理 terminal/*、config/impls、ssh/impls、resource 等模块中的死代码与冗余注释，提升代码可读性
- **模块声明整理 / Module declaration cleanup**: 7 个 `mod.rs` 内层同名模块 `mod X` 重命名为 `mod imp`，re-export 同步改为 `imp::*`，消除命名重复（module_inception）

### 优化 / Optimizations

- **消除 14 项 clippy 警告 / Clear 14 clippy lints**（cargo clippy --release 现已 0 警告 0 错误）：
  - `module_inception` ×7：config / i18n / layout / session / sftp / ssh / wallpaper 的 `mod X` → `mod imp`
  - `large_enum_variant` ×1：`SessionEvent::ResourceStats` 的 `sys` 字段由 `Option<SystemDetails>` 改为 `Box<Option<SystemDetails>>`
  - `too_many_arguments` ×6：将超参函数改为参数结构体化 —— `wire_session_callbacks`(20参)→`SessionWireCtx`、`wire_tab_callbacks`(12参)→`TabWireCtx`、`apply_session_event_to_window`(8参)→`SessionResources`、`layout_node`(8参)→`Rect`、`build_system_details`(10参)→`SystemDetailsInput`、`emit_transfer`(8参)→`TransferEmit`（含 13 处调用点改造）

### 开发 / Dev

- **合入上游结构性重构 (5d4e957) / Upstream structural refactor integration**: 有机整合 meatshell 提交 `5d4e957`（"refactor: split app and shared types into domain modules"）。经逐条核查，该提交为 100% 纯结构性重构、零逻辑变更，故按 Rudder 自身结构选择性合入而非盲搬：
  - `app.rs` 拆分为 14 个领域子模块，归入新建 `src/app/` 目录
  - `*/struct/types.rs` 语义化重命名：`layout.rs`、`prompts.rs`(session)、`transfer.rs`(sftp)、`state.rs`(terminal)、`components.rs`(ui)；`resource` 因与既有 `mod system` 模块名冲突，保留原名
  - 类型提取（impls → struct 模块）：`SftpCommand`/`SftpHandle`→`transfer.rs`、`CtrlKeySide`→`state.rs`(保留 `#[cfg]` 门控)、`SystemSnapshot`/`SystemSampler`→`resource/types.rs`(字段 `pub(crate)` 化以允许跨模块 impl)
  - `config`/`ssh`/`wallpaper`/`logging` 因与上游基线重度分歧或缺少对应 `struct` 子模块，未照搬，保留 Rudder 单体/既有结构

## [0.6.10-beta6] - 2026-08-14

### 新特性 / Features

- **关于对话框显示依赖版本 / About dialog shows dep versions**: 每次编译时 build.rs 解析 Cargo.lock 自动生成依赖列表及其版本号，在关于界面的开源许可信息下方以可滚动虚拟列表展示
- **终端输出高亮规则集 / Terminal output highlight rules**: 新增 tailspin 风格的「Rudder 规则」内置高亮集，按语义分色高亮数字、URL、IP、UUID、日期时间、键值对、路径、提示符、严重级别关键词等；设置 → 界面 → 终端可切换规则集，并设为默认
- **裸域名高亮 / Bare domain highlight**: 无协议前缀的多段域名（如 `www.baidu.com`、`mail.qq.com`）高亮为蓝色

### 修复 / Fixed

- **欢迎页侧栏切换闪退（#323） / Welcome page sidebar crash**: 延迟 refresh_panes 到下一事件循环，避免递归重建界面导致 Windows 下闪退
- **右侧面板重复收起栏占位 / Duplicate collapsed-strip spacing**: sb-taken 在 dock-area.sidebar-strip-outside 或 combine-collapsed-tools 为 true 时不再重复预留 36px
- **界面/终端字体下拉框未刷新选中项 / Font picker selection not refreshed**: 切换字体后关闭再打开设置，下拉框仍显示旧字体。索引属性由只读改为双向绑定（in-out + `<=>`），选择变化即时同步
- **关于对话框依赖列表溢出 / About dep list overflow**: 部分 UI 字体下依赖库文字溢出卡片。改用 ListView 虚拟列表（仅实例化可见项 + 自带滚动条），并修正 vertical-stretch 布局
- **选区首字符无法选中 / Selection first-character fix**: 拖选时选区起点（第一行第一个字符）总被跳过。改为根据鼠标在字符格内左右半边传入 Side，选区起止字符现在都能正确选中
- **高亮颜色方案与匹配 / Highlight colour & matching**: 移除灰色（裸数字/指针不再把日期与 IPv6 拆成灰色碎片）；IPv6 支持 `::` 压缩形式；补充月名日期（`Aug 15`）、年份（`2026`）、百分比（`48%`）规则

### 优化 / Optimizations

- **Rust edition 升级至 2024 / Rust 2024 edition**: `extern "system"` 块增加 `unsafe` 关键字；移除不必要的 `#[async_trait]`（russh 分支）
- **依赖库升级 / Dependency upgrades**: sysinfo 0.33→0.38, fontdb 0.16→0.23, russh-sftp 2→2.4
- **二进制体积优化 / Binary size**: `strip = true`, `panic = abort`; ureq/sysinfo/chrono `default-features = false` 减小最终体积

### 开发 / Dev

- **russh 0.62 升级分支 / russh 0.62 upgrade branch**: 在 `russh-0.62` 分支完成了 russh 0.49→0.62.6 的 API 迁移（修复 7 个 CVE），待 ssh-key 0.7 稳定后合入主线

### 已知问题 / Known Issues

- **波浪下划线 (SGR 4:3) 暂不支持 / Curly underline unsupported**: 因 Slint Path 在窄 span（CJK 单字符仅 2 cell）下波形过密导致视觉重叠，且 `fit: fill` 在不同宽度下缩放效果不一致，当前回退为单下划线。计划后续探索 Slint Path 或自定义 shader 方案后再实现

## [0.6.10-beta5] - 2026-08-10

### 新特性 / Features

- **界面字体设置 / UI font picker**: 设置 → 外观新增"界面字体"下拉框（内嵌/外置/系统三组），用于菜单、设置、对话框等 UI 文字显示，独立于终端字体设置
- **文本装饰线重构 / Text decoration overhaul**: 下划线、删除线、上划线、双下划线、点状线、虚线改用字体自适应线宽 (`max(1px, font-size/16)`)，HiDPI 下线条不再过细；各装饰线位置改为基于 cell 高度比例定位
- **点状下划线 (SGR 4:4) / Dotted underline**: 60 段小圆点填充 span 宽度，clip 裁剪溢出
- **虚线下划线 (SGR 4:5) / Dashed underline**: 25 段短线填充 span 宽度，clip 裁剪溢出

### 修复 / Fixed

- **装饰线位置漂移 / Decoration position fix**: Slint 匿名 for 块内 `property` 声明的 `parent.height` 被提升到组件层解析为 viewport 高度，导致装饰线偏移到错误行。改用 `root.cell-h` 行内计算
- **点状/虚线未覆盖完整 span / Dotted/dashed partial coverage**: 段数从 8/5 增至 60/25 确保覆盖宽 span

### 测试 / Tests

- **终端装饰线测试文件 / Terminal decoration test file**: `tests/terminal_chars_test.txt` 新增 19 组测试，覆盖单线/双线/点状/虚线/删除线/上划线及组合场景

## [0.6.10-beta4] - 2026-08-09

### 修复 / Fixed

- **53 号色块回归 / Cube-53 regression**: 修复 SGR 拦截器把 `48;5;53m` 的 256 色索引 `53` 误判为 SGR 53(上划线)并剥离的问题——被误伤后 cell 背景变为透明,53 号色块显示为主题背景色(纯黑/纯白背景下即黑/白);同样误伤 `38;5;53`(前景)与 `48;5;21`/`38;5;21`(被误重写为双下划线)。拦截器现跳过 `38;5;N`/`48;5;N` 的索引参数,独立 `53m` 上划线不受影响
- **256 色标准色恢复 / Exact xterm palette**: 移除暗色主题对 256 色背景的提亮逻辑,所有色块(含 53 号暗品红)恢复精确 xterm 标准值,与 Windows Terminal / PowerShell 渲染一致;提亮曾导致 53 号与 91 号视觉重合

### 新特性 / Features

- **系统字体可选 / System fonts in picker**: 设置 → 终端字体下拉框新增系统等宽字体(fontdb 枚举),按「内嵌字体 / 外置字体 / 系统字体」分组标题展示,系统字体列在最后;选择后仅保存纯家族名,配置可移植
- **分组标题列表 / Grouped font picker**: 字体下拉框从逐条带前缀改为分组标题(▍内嵌字体 / ▍外置字体 / ▍系统字体)+ 缩进家族名,标题行不可选

### 清理 / Cleanup

- 修复 3 个编译警告:窗口关闭回调重命名(`close` → `request-close`,避免遮蔽内置函数)、无用 `mut`、死代码标注

### 测试 / Tests

- 回归测试 169 项全部通过,新增:拦截器不误伤 256 色索引、render() 完整路径 53 号精确品红、完整测试文件端到端 53 号精确值、暗色主题精确 xterm 色板

## [0.6.10-beta3] - 2026-08-09

### 新特性 / Features

- **运行时外部字体加载 / Runtime font loading**: 将 `.ttf`/`.otf`/`.ttc`/`.otc` 字体文件放入字体目录(Windows: `<exe>/config/fonts`;macOS/Linux: per-user 配置目录),重启后自动注册并在 设置 → 界面 → 终端字体 中可选;不再内嵌 80MB MapleMono,内置字体精简为 JetBrainsMono + MeatshellMono + MaterialIcons
- **Windows 全量可移植化 / Portable Windows layout**: 安装版/便携版一致,配置(`config/`)、日志(`log/`)、字体(`config/fonts/`)全部位于程序运行目录,不再写入 AppData;首次启动自动从旧 AppData 迁移已有数据(macOS/Linux 保留原有逻辑)
- **TTC/OTC 集合字体支持 / Font collection support**: 单个 `.ttc`/`.otc` 文件内的全部字体面都会注册并出现在设置中

### Bug 修复 / Fixed

- **16 色渲染 / 16-color rendering**: SGR 30-37/40-47/90-97/100-107 不再折叠为黑白,Named 颜色正确映射 0-15 索引(反显+彩色随之恢复)
- **文本属性全链路 / Text attributes**: dim/italic/underline(单/双/波浪/点/虚线)/hidden/strikethrough/overline 从解析到渲染全链路透传;dim=前景 55% 透明度(配合瘦体家族)、hidden=全透明、italic=字体变体、下划线/删除线/上划线=自绘 1px 装饰线
- **SGR 21/53 拦截 / SGR 21/53 interception**: vte 0.15 将 SGR 21 解析为 CancelBold、SGR 53(上划线)完全丢弃 → ingest 层按 CSI 分段拦截,21 重写为 `4:2` 双下划线,53 记录精确列区间(绝对锚点,滚动后跟随)
- **上划线越界与不稳定 / Overline overflow & flakiness**: 上划线从 span 级布尔改为列区间裁剪(不再横跨整行);拦截器跨 chunk 缓冲(SSH/管道分块不再丢失);渲染缓存命中时按当前区间刷新
- **制表符渲染 / Tab rendering**: `	` 展开为至下一 8 列制表位的空格,不再显示黑框
- **回显剥离可靠性 / Setup echo stripping**: setup 命令回显在任意会话次数/时序下都不会显示(窗口过期整段丢弃替代行尾切割;final guard 终极保险;late-echo 10s 生命周期防误吞历史命令)
- **中文斜体 / Chinese italic**: Windows UI 字体候选加入 DengXian(等线,自带 Italic 变体)——Slint 不做合成斜体,依赖字体真实斜体变体
- **浅色主题一致性 / Light theme consistency**: 256 色背景块在浅色主题下统一浅色化(与 RGB 分支一致)

### 测试 / Tests

- 回归测试 125 → **163**(新增 38 项:16 色映射、样式 flags、tab 展开、上划线区间/裁剪/滚动存活/缓存刷新、跨 chunk SGR、final guard、字体扫描/家族名解析/目录断言)

## [0.6.10-beta2] - 2026-08-08

### 新特性 / Features

- **OSC 52 剪贴板**：支持远程主机通过 OSC 52 转义序列读写本地剪贴板（`terminal.osc52_clipboard` 设置）
- **convertEol 设置**：新增终端 `convertEol` 选项，控制 CR 转换行为
- **隐藏特殊分区**：磁盘信息面板可隐藏特殊分区（如 SWAP / System Reserved），并支持挂载点过滤（`hide_special_partitions` / `mount_filter`）
- **Scrollback 可配置**：终端滚动行数可在设置中配置，范围 100–1,000,000，默认 5000，附带内存占用提示与输入校验，保存时写回规范化数值
- **JetBrainsMono 内嵌字体**：默认终端字体改为内嵌 JetBrainsMono，不再依赖系统安装字体

### 设置页重构 / Settings Restructure

- 设置导航从 10 个域精简为 6 个功能域
- 新增 convertEol、OSC 52、隐藏分区、挂载过滤设置项（NIC 过滤在开发阶段添加后又移除）

### Bug 修复 / Fixed

- **OSC 52 slice bug**：修复剪贴板序列处理时的切片越界及 `hide_special` 参数缺失问题
- **TextInput 样式**：Slint `TextInput` 原生无 `border-radius`/`border-width`，改为用 `Rectangle` 包裹实现边框与背景
- **重复定义清理**：移除重复的 `default_true` 定义与重复的 scrollback 解析逻辑（`usize` shadow）
- **终端导航图标**：修复缺失的 U+E8B9 图标与页面切换逻辑
- **触摸悬停层级**：修复触摸模式下悬停 z-order 问题

### 图标 / Icons

- 替换旧的 macOS/Linux 图标为新的 Rudder 图标
- 多分辨率图标生成改用 Lanczos 降采样，质量更佳

## [0.6.9-beta2] - 2026-08-03

### 项目重命名：meatshell → Rudder

- **项目名**：`meatshell` → `rudder`（Cargo package、XDG app ID、配置目录、日志前缀、i18n 文件、asset 文件全部更新）
- **图标替换**：窗口图标、任务栏图标、关于对话框图标更换为 Rudder 船轮图标（`rudder.ico` + `rudder_icon_1024.png`）
- **GitHub 仓库**：远程仓库名从 `SZhenY/meatshell` 改为 `SZhenY/Rudder`
- **README 重写**：移除 FinalShell 灵感描述，聚焦 Fork 来源和优化清单（中英双语）
- **About 对话框**：新增 "Forked from yituorou/meatshell" 说明行
- **欢迎页 i18n**：中文 "Rudder —— 一款轻量级的 Rust + Slint SSH 客户端"

### UI 动画 & 交互优化

- **SFTP 面板动画**：`sf-viz` / `sf-h-viz`（动画）与 `sf-taken` / `sf-h-taken`（终端瞬跳）分离，消除终端连续抖动
- **SFTP 折叠修复**：`compact` 属性覆盖所有停靠方向（原来只在左右停靠时生效），顶部/底部折叠不再残留可点击区域
- **欢迎页侧栏动画**：从 `if` 显隐改为始终渲染 + 动画宽度 + 内容 opacity 淡入，实现平滑展开/收起
- **所有侧栏动画时长**：从 200ms ease-in-out 统一改为 150ms ease-out

### 设置页调整

- **"欢迎页设为侧栏"**设置项从独立的"欢迎页"页面移入"侧栏"页面，作为侧栏设置的子集
- 删除不再需要的"欢迎页"导航标签

### 编译优化

- **Release profile**：`opt-level = "s"`、`lto = "fat"`、`codegen-units = 1`、`strip = "debuginfo"`、`overflow-checks = false`
- **chrono**：移除未使用的 `serde` feature

## [0.6.9-beta1] - 2026-08-02

### 架构变更：vt100 → alacritty_terminal 迁移完成

原项目（yituorou/meatshell）的终端模拟引擎已从 `vt100` 完全迁移至 `alacritty_terminal` 0.26。
本 tag 是迁移后首个稳定 beta，包含 Scrollback 修复、Storage scrollback 方案、渲染优化、动画系统、死代码清理等。

#### vt100 → alacritty_terminal 对比分析

| | vt100（原版） | alacritty_terminal（本 fork） |
|---|---|---|
| Scrollback | 自维护 `VecDeque<Line>` history | Grid 原生 scrollback（`Line(-N)` 索引） |
| 内存（100K 行） | ~28 MB（history） | 0（仅 Grid 内建，约 192 MB） |
| 内存（5K 行） | ~1.4 MB | ~9.6 MB（Grid Cells） |
| cat 600MB 文件 | ~75s（`feed_batched` 分批） | ~0.01s（无需分批） |
| 行重建 | 全屏 `build_row` | damage() 增量 + is_clear() 空行跳过 |
| 宽字符/CJK | vt100 自行计算宽度 | alacritty 统一管理（`unicode-width`） |
| Reflow 支持 | 无 | 内建（`Term::resize`） |
| 自定义代码量 | `feed_batched` + `detect_scroll` + `MAX_HISTORY` (~85 行) | 0（删除） |

**好处：**
- **Scrollback 零成本读取**：不再需要 `detect_scroll` 算法捕获滚动行，直接 `build_line(Line(-N))` 按需读取
- **damage() 增量渲染**：alacritty 内建脏行追踪，`ingest_chunk` 仅 rebuild 变化的行（平均 5-10 行 vs 全屏 50 行）
- **is_clear() 空行跳过**：典型终端 80-90% 行为空，空行直接返回不遍历列
- **Unicode 统一处理**：CJK 宽字符、emoji、combining marks 由 alacritty 网格管理，消除 vt100 计算偏差
- **Reflow 支持**：窗口 resize 时 alacritty 自动重新折行，无需重放 `raw` 流
- **代码整洁**：删除 ~85 行 scrollback 捕获代码 + ~355 行死代码

**坏处：**
- **内存增大**：每个 Cell 48 字节（vs vt100 的 ~8 字节），100K 行 80 列 = ~384 MB（vt100 约 64 MB）。实际 scolling_history 设为 100K 时约 192 MB
- **Colors 表未配置**：`term.colors()` 返回全 `None`，无法直接复用 alacritty 的颜色主题系统（仍需 meatshell 自定义 `ANSI16_DARK/LIGHT` 调色盘）
- **search API 不匹配**：alacritty 的 `search_next` 为 vi 模式增量搜索设计，无法直接替换 meatshell 的批量 `compute_find_matches`
- **构建时间**：alacritty_terminal 编译开销大（~30s vs vt100 ~5s）
- **依赖树**：新增 `unicode-width`、`unicode-segmentation`（已在树中）、`regex-automata`
- **行为变化**：部分 ANSI 转义序列处理差异（如 HVP/CUP 重写、URXVT 鼠标编码废弃）

### Bug 修复 / Fixed

- **Scrollback 大文件查看修复**：修复 `cat` 大文件或 `history` 命令后无法向上滚动。新增 `feed_batched()` 按半屏分批，确保 `detect_scroll` 捕获全部滚动行（后续随 Storage 方案移除 `feed_batched`）
- **SFTP 终端遮挡修复**：SFTP 面板 dock 到终端右侧时不再遮挡 `btop`/`htop`。`term-cols` 改用实际终端可见宽度（`term-available-w`），收起态 36px 工具栏也正确计算
- **Scrolling_history 容量回退修复**：Storage 方案删除 `MAX_HISTORY(100K)` 后忘记更新 alacritty 的 `scrolling_history`（旧值 5000），导致最大滚动行数从 100K 降至 5K。已修复为 100000

### 性能优化 / Performance

- **Storage scrollback 方案**：删除自维护 `VecDeque<Line> history`，直接从 alacritty Grid 读取 scrollback（`Line(-N)` 负索引）。删除 `detect_scroll`/`feed_batched`/`MAX_HISTORY`/`live_rows` 约 85 行代码，节省 ~28 MB 内存
- **damage() 增量行重建**：`ingest_chunk` 利用 `TermDamage` 脏行追踪，仅 rebuild 实际变化的行
- **is_clear() 空行跳过**：`build_row`/`build_line` 使用 `Row::is_clear()` 跳过空行，避免 80-90% 的列遍历
- **render_term_span ASCII 快速路径**：纯 ASCII 文本（>95% 终端输出）跳过 grapheme 分段、emoji 查找、CJK 检测，单 span 渲染从 ~15μs 降至 ~2μs（7.5x 加速）
- **spans Vec 预分配**：`render()` 中 spans 预分配 `rows × 6` 容量，消除多次 realloc

### 构建优化 / Build

- **编译加速**：`lto = "fat"` → `"thin"`（链接快 ~4x），`codegen-units` 1 → 16（用满 16 核并行编译）
- Dev 依赖 `opt-level = 2`（保持测试构建速度）

### 死代码清理 / Dead Code Removal (-355 行)

- 删除硬件信息检测子系统（`local_hardware_info` 等 7 函数，~280 行）
- 删除 `LocalHardwareInfo`/`LocalGpuInfo` 结构体
- 删除 `TermBuffer.config` 冗余字段、`MouseReport::Urxvt` 废弃变体
- 删除 `char_at_cell_start`/`char_after_cell_end`/`vis_point`/`invalidate_render_cache`/`display_offset` wrapper/`build_screen_lines`
- 移除未使用依赖 `thiserror`
- 修复 15/17 个编译 warning（剩余 2 个为 Slint 框架 `close` 回调名冲突，无法修复）

### 动画系统 / Animation System

- **侧边栏收展动画**：单一动画属性 `sb-taken`（200ms ease-in-out）驱动 `sidebar-shell` + `quick-area` + `ToolStrip`，消除多元素独立动画冲突（"火车启动"效应）
- **SFTP 面板收展动画**：单一动画属性 `sf-taken`（200ms ease-in-out）驱动 `central` + `SftpPanel` + `ToolStrip`
- **内容淡入**：Sidebar 内容 120ms `opacity` 淡入，与外部 UI 框同步
- **终端重排**：150ms 防抖确保 SSH resize 在动画结束后才触发，btop/vim 在最终尺寸到位后一次性重绘

### 文档 / Documentation

- **README 技术栈更新**：补充 alacritty_terminal/portable-pty/russh-sftp/chacha20poly1305 等实际依赖
- **README 项目布局更新**：更新为当前 14 个子系统目录结构
- **README Fork 说明**：标注 fork 自 yituorou/meatshell，终端引擎从 vt100 迁移至 alacritty_terminal

### 统计 / Stats

| | 文件 | 增 | 删 | 净 |
|---|------|----|----|-----|
| 本次 tag 累计 | 13 | +166 | -481 | -315 |
| 其中死代码 | — | — | -355 | — |

---

## [0.6.9] - 2026-07-31

### OpenWrt SSH shell integration fix / OpenWrt SSH shell 集成修复

- **修复 OpenWrt SSH 登录时泄露并卡在 shell 集成初始化命令的问题（#314、#317）。** 连接现在先通过独立的非交互 SSH 通道识别远端 shell，只向真正支持该集成的 Bash/Zsh 会话发送提示符钩子；BusyBox ash、fish 与未知 shell 不再收到 `test -z \"$FISH_VERSION\" ...` 长命令。
- **Prevent shell-integration setup from leaking or hanging OpenWrt SSH sessions (#314, #317).** MeatShell now identifies the remote shell through a separate non-interactive SSH channel and sends the prompt hook only to Bash/Zsh; BusyBox ash, fish, and unknown shells no longer receive the long `test -z \"$FISH_VERSION\" ...` command.

### 修复 / Fixed

- **修复终端粘贴、命令框、光标、选区与回滚历史问题（#319）。** 括号粘贴现在也会把 Windows CRLF 规范化为单个终端换行，命令框保留多行 heredoc 的原始换行；Vim/nano 的竖线光标不再右移，事件积压时真实 Backspace 不再被实时键状态误判，按键时会恢复光标可见；普通单击不再复制字符，`ESC[3J` 同时清除 MeatShell 自己维护的回滚与重放缓存。
- **修复 macOS 下 `Ctrl+X` 在 nano 中错误打开搜索的问题（#312）。** Slint 在 macOS 上会先把单独按下的物理 Control 键报告为控制键标记，再发送组合键字符；程序现在会在平台事件边界过滤该标记，只把随后的真实 `Ctrl+X` 控制字符发送到 PTY，同时保持 Command 应用快捷键与其他平台行为不变。
- **改善超大终端输出的渐进显示与响应性（#311）。** 持续输出现在按累计字节预算、在完整输出块边界提交 UI 快照，并用可等待的请求代次消除丢失通知和重复渲染；当事件积压过大或夹有连接状态事件时会优先追赶队列，避免节奏等待造成内存增长或延迟 `Connected` / `Closed`。隐藏标签、标签关闭及事件循环退出均不会让输出泵固定空等。

---

### Fixed

- **Fix terminal paste, command bar, cursor, selection, and scrollback behavior (#319).** Bracketed paste now normalizes Windows CRLF to one terminal newline, while the command bar preserves multiline heredocs. Vim/nano bar cursors no longer shift right, genuine Backspace events survive delayed dispatch, keyboard input restores cursor visibility, plain clicks no longer copy a character, and `ESC[3J` clears MeatShell's own scrollback and replay buffers.
- **Fix `Ctrl+X` opening search instead of exiting nano on macOS (#312).** Slint reports a standalone physical Control press as a modifier marker on macOS before delivering the chord character. MeatShell now filters that marker at the platform event boundary and forwards only the real `Ctrl+X` control character to the PTY, without changing Command shortcuts or other platforms.
- **Improve progressive rendering and responsiveness under very large terminal output (#311).** Sustained output now commits UI snapshots at complete output-chunk boundaries after a cumulative byte budget, while generation-based wait tickets eliminate lost notifications and redundant renders. A large event backlog or pending connection-state event switches to catch-up mode so pacing cannot inflate memory use or delay `Connected` / `Closed`; hidden tabs, tab closure, and event-loop shutdown no longer cause repeated timeout waits.

### 改进 / Changed

- **快速连接分组默认收起并记住展开状态。** 首次启动时快速连接中的系统与会话目录保持收起；用户展开或收起目录后会立即保存该状态，刷新会话列表及重启应用后仍保持原样。

### 性能 / Performance

- **提升终端鼠标拖选文字的响应速度。** 拖动选区时只刷新轻量选区图层，不再为每次鼠标移动重新生成整块终端文本与样式，长回滚记录下也能即时显示选中内容。

---

### Changed

- **Default Quick Connect groups to collapsed and remember their state.** System and session folders start collapsed, while later expand/collapse choices are saved immediately and survive session-list refreshes and application restarts.

### Performance

- **Improve terminal text-selection responsiveness.** Dragging now refreshes only the lightweight selection overlay instead of rebuilding all terminal text and styling for every mouse movement, keeping selection immediate with long scrollback histories.

## [0.6.8] - 2026-07-26

### 改进 / Changed

- **Windows MSI 会沿用已有安装目录并创建桌面快捷方式（#293）。** 安装程序会优先读取 MeatShell 记录的目录，并可通过旧版主程序组件位置迁移 v0.6.5-v0.6.7 的自定义安装路径；全新安装仍默认使用 `Program Files`。MSI 安装时还会在当前用户桌面创建 MeatShell 快捷方式，卸载时一并移除。

### 修复 / Fixed

- **修复内置壁纸覆盖已保存浅色/深色主题的问题。** 启动时恢复内置壁纸不再根据壁纸亮度强制切换主题，用户选择的浅色或深色模式会在重启后保留；仅在用户主动选择内置壁纸时应用其推荐主题。
- **修复新建 Telnet 会话的默认端口（#303）。** 从 SSH 或串口切换到 Telnet 时，端口现在会从 SSH 默认值 `22` 自动调整为 Telnet 标准端口 `23`；切回 SSH 时恢复为 `22`，非默认端口保持不变。
- **修复 AUR 发布工作流校验失败。** 发布步骤现在通过作业环境变量判断所需的 AUR 仓库 Secret 是否完整配置，避免在 `if` 条件中直接引用不受支持的 `secrets` 上下文而导致工作流无法运行。
- **修复手动产物构建的版本校验。** 从分支手动运行 Release 工作流时改为根据 `Cargo.toml` 校验二进制版本，不再把分支名误当成版本号；手动构建仍只上传工作流产物，不创建 GitHub Release。
- **修复 Windows 使用 `Ctrl+Space` 切换输入法后 Ctrl 状态残留（#309）。** 当微软输入法把 Ctrl 松开标记为 `VK_PROCESSKEY` 时，程序现在会根据事件保留的左右 Ctrl 物理键信息向 Slint 补齐对应的松开事件；正常终端 Ctrl 快捷键及其他操作系统不受影响。

---

### Changed

- **Preserve the existing Windows MSI install location and add a desktop shortcut (#293).** Setup now prefers MeatShell's recorded directory and can migrate custom v0.6.5-v0.6.7 locations from the legacy executable component; clean installs still default to Program Files. MSI installs also create a MeatShell shortcut on the current user's desktop and remove it during uninstall.

### Fixed

- **Preserve the saved light/dark theme when restoring a built-in wallpaper.** Startup no longer forces a theme from the built-in wallpaper's luminance, so the user's light or dark preference survives a restart. The recommended paired theme is applied only when the user actively selects a built-in wallpaper.
- **Use the standard Telnet port for new sessions (#303).** Switching from SSH or Serial to Telnet now changes the SSH default `22` to the standard Telnet port `23`; switching back to SSH restores `22`, while non-default ports are preserved.
- **Fix AUR publishing workflow validation.** The publishing step now checks the required AUR repository secrets through job environment variables, avoiding the unsupported direct use of the `secrets` context in an `if` condition that prevented the workflow from running.
- **Fix version verification for manually dispatched artifact builds.** Release workflow runs started from a branch now verify the binary against the package version in `Cargo.toml` instead of treating the branch name as a version. Manual builds continue to upload workflow artifacts without creating a GitHub Release.
- **Fix the Ctrl modifier remaining active after switching the Windows IME with `Ctrl+Space` (#309).** When Microsoft IME labels a Ctrl release as `VK_PROCESSKEY`, the application now uses the retained left/right physical Ctrl identity to deliver the matching release to Slint. Normal terminal Ctrl shortcuts and other operating systems are unaffected.

### 新增 / Added

- **macOS 支持在设置中选择界面渲染器。** “设置 → 界面 → 渲染”现在在 macOS 上提供 FemtoVG 和 Skia 两种后端，遇到文字缺失或显示异常时可以直接切换，重启 MeatShell 后生效；`SLINT_BACKEND` 环境变量仍优先于界面设置。
- **支持使用快捷键循环切换标签页（#294）。** `Ctrl+Tab` 切换到当前分栏的下一个标签页，`Ctrl+Shift+Tab` 切换到上一个，并在首尾循环；macOS 使用物理 Control 键。快捷键面板新增“标签页”分组并列出两项操作。

### 修复 / Fixed

- **修复 SSH 内部初始化命令污染远端历史（#289）。** Shell integration 初始化完成后会主动清理当前初始化项及旧版本残留，不再依赖远端是否启用 `HISTCONTROL=ignorespace`；迟到回显过滤也只在连接初始化阶段生效，切换标签页后按上键不会再召回内部命令、清空终端行或破坏首屏内容。
- **修复 SSH 会话中 Bash 历史命令重绘错位（#289）。** 隐藏 shell integration 初始化命令后会主动复位并清空当前终端行，使本地 VT 光标与远端 PTY 重新同步；在 Debian 等桌面系统中使用上下方向键浏览历史时，提示符和命令不再相互重叠或依次拼接。

### 性能 / Performance

- **优化大容量终端回滚历史（#290）。** 终端历史缓冲改用双端队列；超过 100,000 行上限时从队首逐行回收，不再通过 `Vec::drain` 搬移全部剩余记录，持续输出大量内容时的裁剪开销更加稳定。

---

### Added

- **Select the UI renderer from Settings on macOS.** Settings → Interface → Rendering now offers the FemtoVG and Skia backends on macOS, allowing users to switch when text is missing or rendered incorrectly. Changes apply after restarting MeatShell, and `SLINT_BACKEND` continues to override the saved setting.
- **Add keyboard shortcuts for cycling tabs (#294).** `Ctrl+Tab` selects the next tab in the focused pane, while `Ctrl+Shift+Tab` selects the previous one, wrapping at both ends; macOS uses the physical Control key. The shortcuts panel now includes both actions in a dedicated Tabs section.

### Fixed

- **Prevent SSH shell setup from polluting remote history (#289).** Shell integration now removes both its current initialization entry and leftovers from older versions from Bash history instead of relying on the remote `HISTCONTROL=ignorespace` setting. Late-echo filtering is limited to connection setup, so pressing Up after switching tabs no longer recalls internal commands, clears terminal rows, or damages the initial screen.
- **Fix misaligned Bash history repainting in SSH sessions (#289).** After hiding the shell-integration setup command, MeatShell now resets and clears the current terminal row to resynchronize the local VT cursor with the remote PTY. Browsing history with the arrow keys on Debian and other desktops no longer overlaps the prompt or appends recalled commands beside one another.

### Performance

- **Optimize large terminal scrollback histories (#290).** The terminal history buffer now uses a double-ended queue. Once the 100,000-line cap is reached, old rows are reclaimed from the front without shifting every retained row through `Vec::drain`, keeping pruning costs stable during sustained high-volume output.

## [0.6.7] - 2026-07-25

### 新增 / Added

- **Windows 支持选择界面渲染器（#280）。** “设置 → 界面 → 渲染”新增自动、GPU 与软件三种模式；自动模式直接使用 Slint 的渲染器初始化与软件回退机制，不额外扫描显卡或启动检测窗口。现有安装继续默认使用软件渲染以保留高分屏、虚拟机和远程桌面的兼容性，设置将在下次启动时生效，`SLINT_BACKEND` 环境变量仍可用于诊断覆盖。

### 改进 / Changed

- **按业务功能重组源码目录。** 除 `main.rs` 与 `app.rs` 外，配置、终端、SSH、SFTP、布局、资源监控等 Rust 模块均迁入 `src/<功能>/` 业务包；数据结构放入 `struct/`，实现放入 `impls/`，并由各包的 `mod.rs` 提供统一入口，减少根目录文件和跨模块维护成本。

---

### Added

- **Add selectable UI renderers on Windows (#280).** Settings → Interface → Rendering now offers Automatic, GPU, and Software modes. Automatic relies directly on Slint's renderer initialization and software fallback without scanning the GPU or opening a probe window. Existing installations keep software rendering as the compatibility default for high-DPI displays, virtual machines, and remote desktops. Changes apply on the next launch, while `SLINT_BACKEND` remains available as a diagnostic override.

### Changed

- **Reorganize source files into feature-oriented packages.** Rust modules other than `main.rs` and `app.rs` now live under `src/<feature>/`, covering configuration, terminal, SSH, SFTP, layout, resource monitoring, and other features. Data structures live in `struct/`, implementations in `impls/`, and each package exposes a focused `mod.rs` facade.


## [0.6.6] - 2026-07-23

### 新增 / Added

- **快捷指令支持主窗口四向停靠（#215）。** “设置 → 界面 → 侧栏”新增“快捷命令作为侧栏”开关；开启后，现有快捷指令弹窗底部“管理”旁才显示拖拽把手，可将快捷指令拖到与快速连接、资源面板相同的主窗口停靠层，并在左、右、上、下边缘显示吸附高亮。成功停靠后，命令栏里的原快捷入口会隐藏，只保留侧栏或收起后的单个闪电图标；同边已有收起工具条时，闪电、快速连接与资源图标会合并到同一列（上/下停靠时为同一行），不再各占一列。只有该边没有其他收起面板时才单独创建工具条。同一边缘只允许一个面板展开，面板方向、尺寸及收起状态会持久保存。

### 修复 / Fixed

- **改进侧边停靠的 SFTP 面板窄宽布局。** 提高面板最小宽度，提前切换双行紧凑工具栏，并将次要路径操作收纳到“更多”菜单；路径输入框在独立行中保留稳定间距，避免拖窄时控件压缩、重叠或错位。
- **修复 KDE Wayland 下窗口恢复后的点击偏移（#286）。** Wayland 现在采用合成器实际配置的启动尺寸，不再调用仅具建议性质的窗口尺寸恢复请求，避免渲染位置与点击坐标不一致。
- **简化会话端口转发规则编辑（#277）。** 端口转发改为可直接保存的多行表单：“添加”只新增一组输入框，所有已填写规则会在保存时统一校验并持久化，不再同时显示“待添加表单”和“已添加摘要”两套界面。
- **修复 Windows 输入法切换后输入框失效（#236）。** 反复切换中英文输入法后，用户名、密码及其他输入框现在仍可继续输入。

---

### Added

- **Dock quick commands on any main-window edge (#215).** Interface → Sidebars now includes a “Quick commands as a sidebar” switch. Once enabled, a drag handle appears beside “Manage” in the existing popup and can dock the commands at the same main-window layer as Quick Connect and Resources, with snap highlighting on every edge. After docking, the original command-bar entry is hidden and only the sidebar or its single collapsed lightning icon remains. On an edge with an existing collapsed tool strip, the Quick Commands, Quick Connect, and Resources icons share one column (or one row for top/bottom docks) instead of reserving separate strips; a standalone strip is created only when needed. Only one panel may stay expanded on an edge, and the dock edge, size, and collapsed state persist.

### Fixed

- **Improve the narrow layout of side-docked SFTP panels.** Increase the panel minimum width, switch to the compact two-row toolbar earlier, and move secondary path actions into the More menu. The path input keeps stable spacing on its own row, preventing controls from being squeezed, overlapped, or misaligned when the panel is narrowed.
- **Fix click offsets after restoring a window on KDE Wayland (#286).** Wayland now uses the startup size actually configured by the compositor instead of requesting restoration through advisory-only window sizing, keeping rendered content aligned with pointer coordinates.
- **Simplify session port-forward rule editing (#277).** Port forwards now use a directly savable multi-row form. Add only creates another input row, and every completed rule is validated and persisted together on save instead of showing separate pending and added-rule interfaces.
- **Fix text fields becoming unusable after switching IMEs on Windows (#236).** Username, password, and other text fields continue accepting input after repeatedly switching between Chinese and English input methods.

## [0.6.5] - 2026-07-17

### 新增 / Added

- **支持自定义终端输入光标（#275）。** 设置 → 字体新增块状、竖线和下划线三种光标形状；点击颜色预览可从弹出色板选择常用颜色，也可通过十六进制 RGB 输入精确自定义。选择会即时应用于所有已打开及新建终端并持久保存；Vim 等全屏编辑器中的竖线光标会显示在当前字符右边缘，避免行尾双宽 emoji 遮住光标。隐藏的 IME 输入锚点不再额外绘制白色系统插入线，终端中只保留一个可见光标。既有配置默认继续使用块状光标和主题前景色。

### 修复 / Fixed

- **修复 SFTP 左右停靠时工具栏越界（#285）。** 侧边 SFTP 面板增加与紧凑工具栏匹配的最小宽度，窄宽度下文件与隧道标签切换为图标并隐藏次要批量操作，面板内容同时启用裁剪，不再覆盖相邻 terminal。
- **缩短 SSH 会话终端首屏等待时间。** SSH 认证和 PTY 建立后会立即读取并显示首个终端输出，不再同步等待 shell integration、SFTP、资源监控和进程监控；SFTP 在终端就绪后启动，轻量资源采样、进程列表与一次性详细系统信息再按优先级分阶段后台加载。新增 `[SESSION_START]` 分阶段耗时日志，便于区分网络握手、认证、PTY 和首屏输出耗时。
- **修复跨平台多行文本粘贴格式错位（#284）。** 终端现在会跟随远端 shell、编辑器或复用器请求的括号粘贴模式，将剪贴板内容作为单个受保护的数据块发送，从而保留 Windows 到 Linux 粘贴时的换行、缩进和多行布局；未启用该模式的程序仍会把 CRLF/LF 统一转换为终端回车。
- **优化当前标签的高亮样式（#283）。** 移除标签内部突兀的顶部横条，改用主题强调色光条完整包裹当前标签，在壁纸和不同明暗主题下保持清晰可辨。
- **修复“测试连接”未验证 SSH 凭据的问题（#276）。** SSH 测试现在复用正式终端连接的握手与认证流程，实际校验密码、keyboard-interactive、私钥及口令，并遵循代理、跳板机和主机密钥验证；编辑连接时留空的密码会继续使用已保存凭据。新增包含空格、符号和中文的密码加密落盘回归测试，避免端口可达被误报为登录成功。

---

### Added

- **Add customizable terminal insertion cursors (#275).** Settings → Font now offers block, bar, and underline cursor shapes. Clicking the color preview opens a palette of common colors, while the hexadecimal RGB field supports precise custom values. Changes apply immediately to every open and new terminal and persist across launches. In full-screen editors such as Vim, a bar cursor is placed at the current cell's trailing edge so a double-width emoji cannot obscure the end-of-line caret. The hidden IME input anchor no longer paints an extra white system caret, leaving exactly one visible terminal cursor. Existing configurations keep the block cursor and theme foreground color by default.

### Fixed

- **Fix SFTP toolbar overflow when docked left or right (#285).** Side-docked SFTP panels now enforce a minimum width matching the compact toolbar. At narrow widths, Files and Tunnels switch to icons and secondary batch actions are hidden, while panel clipping prevents any content from covering the adjacent terminal.
- **Reduce SSH terminal time-to-first-frame.** The first PTY output is now read and displayed immediately after SSH authentication and terminal creation instead of synchronously waiting for shell integration, SFTP, resource monitoring, and process monitoring. SFTP starts after the terminal is ready, followed by staged background loading for lightweight resources, processes, and one-shot detailed system information. New `[SESSION_START]` stage timings distinguish transport, authentication, PTY, and first-output latency.
- **Fix cross-platform multi-line paste formatting (#284).** The terminal now honors bracketed-paste mode requested by the remote shell, editor, or multiplexer and sends clipboard contents as one protected payload, preserving line endings, indentation, and multi-line layout when pasting from Windows to Linux. Applications without bracketed-paste support keep the existing CRLF/LF-to-terminal-return normalization.
- **Improve active-tab highlighting (#283).** The distracting inset top bar is replaced with a complete accent-colour outline around the active tab, keeping it identifiable across wallpapers and light or dark themes.
- **Fix connection tests that did not validate SSH credentials (#276).** SSH tests now reuse the real terminal handshake and authentication flow, validating passwords, keyboard-interactive authentication, private keys and passphrases while honoring proxies, jump hosts, and host-key verification. Blank password fields while editing reuse saved credentials, and a persistence regression test covers passwords containing spaces, symbols, and Chinese text so an open port is no longer reported as a successful login.

## [0.6.4] - 2026-07-17

### 新增 / Added

- **原生支持 PuTTY / MobaXterm 的 PPK 私钥（#281）。** SSH、SFTP 与跳板连接现在可直接加载 PPKv2 和 PPKv3 文件，支持 RSA、Ed25519 及 NIST ECDSA 密钥，并支持 PPKv2 的 SHA-1 派生及 PPKv3 的 Argon2 加密私钥。PPK 会先在内存中完成 AES-CBC 解密和 HMAC 完整性校验，再转换为 russh 使用的密钥对象；不会调用外部 `puttygen`，也不会将转换后的私钥写入临时文件。私钥选择器同时加入 `.ppk` 类型，粘贴的 PPK 内容也可自动识别。

### 修复 / Fixed

- **修复主窗口无法记住上次调整大小的问题（#278）。** 配置中的窗口尺寸会由首个原生 `Resized` 事件驱动恢复；若 Slint 的默认 `1440×900` 初始化随后覆盖请求，后续尺寸事件会继续重新应用保存值，直到原生窗口实际达到目标尺寸后才允许写回配置，不再依赖固定延迟或机器启动速度。窗口尚未归属具体显示器时会回退到主显示器，最大化、最小化及安装更新期间的临时尺寸不会覆盖用户选择；恢复过程会写入 `[WINDOW_SIZE]` 诊断日志。
- **修复 Windows 运行期间无法通过安装程序更新的问题（#267）。** 用户确认退出后，MeatShell 会记录关闭状态、隐藏主窗口及附属窗口、主动关闭 SSH/本地终端/SFTP 工作线程并清空活动会话，然后退出事件循环。Windows Installer 或 Restart Manager 随后重复发送的关闭请求会直接放行，不再反复弹出确认框或进入无法关闭的状态；确认按钮连续点击也只执行一次退出流程。
- **修复 Debian 桌面端 nano 中 `Ctrl+X` 错误进入搜索的问题（#274）。** Slint 在 Debian 及其衍生桌面环境按下 Ctrl 时可能先产生 `U+0011` 或 `U+0016` 裸修饰键标记；MeatShell 会依据客户端本机 `/etc/os-release` 仅在 Debian 系发行版精准过滤这些标记，避免 nano 先收到 `Ctrl+Q`。真正的 `Ctrl+X`、`Ctrl+R` 等控制组合仍按原字节发送，Windows、macOS 及其他 Linux 发行版保持原逻辑。
- **修复超长多行粘贴无法确认的问题（#271）。** 短内容继续使用紧凑确认框；超过 600 个字符或 12 行的 AI 提示词及其他长文本会自动切换为最大 `1160×760`、受主窗口边界约束的滚动审阅界面，完整显示粘贴内容，并将取消/粘贴按钮固定在底部。关闭应用时会临时隐藏粘贴审阅框，确保退出确认始终位于最上层；取消退出后，未发送的粘贴内容会原样恢复。

---

### Added

- **Add native PuTTY / MobaXterm PPK private-key support (#281).** SSH, SFTP, and jump-host connections can now load PPKv2 and PPKv3 files directly, including RSA, Ed25519, and NIST ECDSA keys, with encrypted keys supported through the PPKv2 SHA-1 derivation scheme and PPKv3 Argon2. PPK data is decrypted with AES-CBC, authenticated with HMAC, and converted to russh key objects entirely in memory. MeatShell neither invokes an external `puttygen` nor writes converted private keys to temporary files. The key picker includes `.ppk`, and pasted PPK content is detected automatically.

### Fixed

- **Fix the main window forgetting its last adjusted size (#278).** The first native `Resized` event now drives restoration from configuration. If Slint's default `1440×900` initialization subsequently overrides the request, later resize events keep reapplying the saved dimensions until the native window actually reaches its target; only then can resize events write configuration. This removes fixed-delay and machine-speed assumptions. Startup falls back to the primary monitor when necessary, transient maximize, minimize, and installer geometry is ignored, and restoration emits `[WINDOW_SIZE]` diagnostics.
- **Fix updates getting stuck while MeatShell is running on Windows (#267).** After the user confirms exit, MeatShell records the shutdown state, hides the main and detached windows, actively closes SSH/local-terminal/SFTP workers, clears live sessions, and then exits the event loop. Repeated close requests from Windows Installer or Restart Manager pass through without reopening the prompt or leaving the application uncloseable, and repeated clicks execute shutdown only once.
- **Fix `Ctrl+X` opening search instead of exiting nano on Debian desktops (#274).** Slint may emit a bare `U+0011` or `U+0016` modifier marker when Ctrl is pressed on Debian and derivative desktops. MeatShell now consults the client's local `/etc/os-release` and filters those exact markers only for Debian-family distributions, preventing nano from receiving an unintended `Ctrl+Q`. Real `Ctrl+X`, `Ctrl+R`, and other control combinations keep their original bytes, while Windows, macOS, and other Linux distributions retain their previous behaviour.
- **Fix unconfirmable long multi-line pastes (#271).** Short content keeps the compact confirmation card, while AI prompts and other text exceeding 600 characters or 12 lines automatically use a scrollable review surface up to `1160×760`, constrained to the main window. The complete paste remains reviewable and the Cancel/Paste actions stay fixed at the bottom. Requesting application exit temporarily hides paste review so the quit confirmation is always topmost; cancelling exit restores the unsent paste unchanged.

## [0.6.3] - 2026-07-16

### 新增 / Added

- **终端支持彩色 emoji（#269）。** 终端输出会按完整 Unicode grapheme 识别普通 emoji、肤色修饰、旗帜和 ZWJ 家庭/职业组合，并以缓存的 Twemoji 彩色图像替代 Slint software/femtovg 渲染器产生的单色字体轮廓；图像仍严格占用原终端单元格，普通文字、ANSI 样式、CJK、选择与光标定位保持不变。
- **进程监视支持居中打开、复制 PID 与安全结束进程。** 进程窗口每次打开时会在主窗口当前所在屏幕居中，并保留用户调整后的窗口尺寸。窗口中的 PID 现在可点击复制；右键进程行可发起结束操作，菜单在右键松开后才显示，避免同一次鼠标事件跳过确认。非 root 登录者结束本人进程时会先二次确认，结束 root 或其他用户的进程则必须输入当前登录用户的管理员（sudo）密码；登录用户本身为 root 时无需再次输入密码。操作通过独立 SSH exec 通道执行，不写入交互终端或命令历史；密码输入关闭回显并使用可清零密文承载，执行前还会重新校验来源会话、PID 与属主，避免切换标签后误操作。
- **纯文本日志级别自动高亮。** 终端会为未携带 ANSI 颜色的 `TRACE`、`DEBUG`、`INFO`、`NOTICE`、`WARN`、`WARNING`、`ERROR`、`FATAL`、`CRITICAL` 和 `PANIC` 级别标记增加主题自适应颜色；结构化日志中的 `level=error` / JSON level 字段也受支持。远端程序已有的 ANSI 样式以及 vim、nano、htop 等全屏 TUI 保持不变。
- **新增输出高亮设置与 DevOps 规则集。** 设置 → 输出高亮可即时启用或关闭客户端高亮，并在保守的“日志级别”与扩展的“DevOps”规则集之间切换；DevOps 模式额外识别部署结果、重试、健康状态及结构化 `status` / `state` / `result` 字段，切换时会同步重绘当前终端与历史输出。
- **支持自定义输出高亮规则。** 设置 → 输出高亮现在可添加关键词或正则表达式规则，选择是否区分大小写、仅高亮匹配文字或高亮整行，并从红、黄、绿、青、紫、灰六种颜色中选择；规则可单独启停或删除，会持久化并即时应用于当前终端和历史输出。无效正则会在保存前提示，用户规则优先于内置规则但不会覆盖远端 ANSI 样式。

### 修复 / Fixed

- **不再采集或显示本地系统详情（#268）。** 详细系统信息现在仅对当前已连接的 Linux SSH 会话开放；欢迎页、本地终端、连接中及已断开的会话会隐藏侧栏信息按钮并禁用标题入口，同时清空详情模型。Windows 启动时不再为本机 GPU 等详情启动 PowerShell/CIM 探测，避免启动卡顿和窗口闪烁；侧栏的本机 CPU、内存、网络及磁盘概览保持不变。
- **修复 Windows 11 双屏不同分辨率/缩放下的窗口定位与最大化恢复（#254、#272）。** 设置卡片在被拖动或缩放后，每次重新打开都会按主窗口当前可用尺寸重新约束大小并居中，不再沿用另一块屏幕上的旧逻辑坐标；主窗口从遮挡、失焦或 DPI 切换中恢复时会主动触发两次重绘，并在原生最大化标记与当前显示器几何尺寸明显不一致时重新应用最大化，避免窗口右侧消失或只显示旧屏幕大小的渲染区域。
- **修复进程列表停止刷新以及 root 进程无法结束。** 进程采样现已拆分到独立的轻量 SSH 通道，不再被可能卡住的 `df`、`lspci` 等系统信息探测拖死；提权改为与手工操作一致的 `sudo -S`，使用关闭回显的 PTY，等待密码提示后再以回车提交当前登录用户的 sudo 密码，避免 `su root` 在 root 账户被锁定时始终认证失败。进程控制各阶段、远端安全输出及耗时会写入 `error.log`，密码内容始终脱敏。结束操作仍使用可正常清理资源的 `SIGTERM`（`kill -15`）。
- **修复结束 root 进程时密码弹窗导致程序闪退。** 条件弹窗中的密码输入框不再在 Slint 布局初始化阶段同步抢占焦点，而是在下一轮事件循环、布局完成后自动聚焦，避免触发属性递归检测；同一修复也覆盖 MFA 动态输入框。
- **移除终端底部多余的焦点恢复行。** 终端输出区原先保留的 16px 焦点恢复条会显示第二个 I-beam 鼠标光标并占用约一行空间；现已由覆盖整个终端主体的聚焦层接管，隐藏 IME 输入点缩为跟随真实终端光标的 1×1 锚点，释放完整终端高度。

---

### Added

- **Render color emoji in the terminal (#269).** Terminal output recognizes complete Unicode graphemes—including ordinary emoji, skin tones, flags, and ZWJ family/profession sequences—and replaces the monochrome glyphs produced by Slint's software/femtovg renderers with cached Twemoji color images. Images retain their exact terminal-cell footprint, leaving ordinary text, ANSI styling, CJK, selection, and cursor positioning unchanged.
- **Center the process monitor, copy PIDs, and safely terminate remote processes.** The process window now opens centered on the main window's current screen while preserving its user-adjusted size. PIDs are clickable to copy, and a row context menu can terminate a process; the menu opens on right-button release so the same pointer event cannot skip confirmation. Non-root logins must confirm their own processes and provide the connected user's administrator (sudo) password for root or other users' processes, while a root login needs no additional password. Actions run through a separate SSH exec channel without entering the interactive terminal or command history, password echo is disabled, secrets use zeroizing storage, and the source session, PID, and owner are revalidated before execution.
- **Automatically highlight plain-text log levels.** The terminal now adds theme-aware colours to unstyled `TRACE`, `DEBUG`, `INFO`, `NOTICE`, `WARN`, `WARNING`, `ERROR`, `FATAL`, `CRITICAL`, and `PANIC` markers, including structured `level=error` and JSON level fields. Existing ANSI styling and alternate-screen TUIs such as vim, nano, and htop remain untouched.
- **Add output-highlighting settings and a DevOps preset.** Settings → Output Highlighting can now enable or disable client-side highlighting immediately and switch between the conservative Log Levels preset and an expanded DevOps preset. DevOps mode also recognises deployment results, retries, health states, and structured `status` / `state` / `result` fields; switching presets redraws both live and historical output.
- **Support custom output-highlighting rules.** Settings → Output Highlighting can now add keyword or regular-expression rules with case sensitivity, matching-text or whole-line scope, and red, yellow, green, cyan, magenta, or gray colours. Rules can be enabled individually or removed, persist across launches, and apply immediately to live and historical output. Invalid regexes are rejected before saving; user rules take priority over built-in presets without overriding remote ANSI styling.

### Fixed

- **Stop collecting and exposing local system details (#268).** Detailed system information is now available only for the active connected Linux SSH session. Welcome, local-terminal, connecting, and disconnected states hide the sidebar info button, disable the resource-title entry point, and clear detail models. Windows startup no longer launches PowerShell/CIM probes for local GPU details, preventing startup stalls and console flashes, while the sidebar's local CPU, memory, network, and disk summary remains available.
- **Fix window placement and maximized recovery on Windows 11 mixed-resolution/DPI displays (#254, #272).** After the settings card has been dragged or resized, every reopen now constrains it to the main window's current available size and recenters it instead of retaining logical coordinates from another display. When the main window returns from occlusion, lost focus, or a DPI transition, it requests two redraws and reapplies maximization if the native maximized flag no longer matches the current monitor geometry, preventing a missing right side or a render surface stuck at the previous display size.
- **Fix frozen process lists and root-process termination.** Process sampling now runs on a dedicated lightweight SSH channel, so a blocked `df`, `lspci`, or other system-information probe cannot freeze stale PIDs in the process window. Privilege elevation now matches manual operation through `sudo -S`: an echo-disabled PTY waits for the prompt and submits the connected user's sudo password, avoiding the guaranteed failure of `su root` on hosts with a locked root account. Process-control stages, safe remote output, and timings are written to `error.log` with the password always redacted. Termination still uses the cleanup-friendly `SIGTERM` (`kill -15`).
- **Fix the crash when opening the root-password prompt.** Password fields created inside conditional dialogs now request focus on the next event-loop turn, after Slint has completed layout, instead of synchronously during initialization and triggering the property-recursion guard. The same fix also protects dynamic MFA inputs.
- **Remove the redundant terminal focus-recovery row.** The terminal previously reserved a 16px focus strip that showed a second I-beam pointer and consumed roughly one output row. Full-body focus handling now replaces it, while the hidden IME input is a 1×1 anchor that follows the real terminal cursor, restoring the full terminal height.

## [0.6.2]

### 新增 / Added

- **新增终端字体加粗开关 (#262)。** 设置 → 字体新增“终端字体加粗”，可将普通终端输出强制渲染为加粗字重，并会随配置持久化；ANSI 自带粗体仍然照常生效。
- **新增详细系统信息窗口。** 点击侧栏“服务器资源 / 本机资源”标题或信息按钮可打开独立窗口，按概览、CPU、GPU、CPU 占用、内存、交换、网络接口与文件系统分区展示当前资源来源的详细状态，并跟随侧栏数据实时刷新。
- **新增本地终端入口。** 快速连接列表新增内置 `system` 分组，可直接打开本机 PowerShell、CMD、WSL（Windows 可用时）或当前系统 Shell；内置项不写入配置，也不允许编辑、删除或移动分组。

### 修复 / Fixed

- **修复 SFTP 文件列表下方出现大块空白的问题 (#259)。** “文件 / 隧道”两个内容区改为互斥渲染，隐藏的隧道面板不再继续占用 SFTP 面板布局高度，文件列表可用空间恢复正常。
- **修复 oh-my-zsh 首屏显示 shell integration 注入命令的问题 (#257)。** 连接 zsh/oh-my-zsh 服务器时，隐藏注入命令回显的逻辑现在能处理 `\r` 与软换行，并优先按注入命令尾部定位删除范围，避免 `test -z "$FISH_VERSION" ...` 泄露到终端首屏。

---

### Added

- **Add a bold terminal text option (#262).** Settings → Font now includes a bold terminal text toggle that persists in the config and forces regular terminal output to render with a bold face while preserving ANSI bold behavior.
- **Add Ctrl multi-selection and Shift range extension in the terminal (#262).** Hold Ctrl to add separate selection ranges and Shift to extend the active range; copied text preserves selection order.
- **Add a multi-line paste safety prompt (#262).** Clipboard content containing line breaks now requires explicit review and confirmation before it is sent to the terminal.
- **Collapse the built-in system terminal group by default.** WSL is listed only when `wsl.exe --status` reports that WSL is available.
- **Add a server resource details window.** Clicking the sidebar “Server resources / Local resources” title or info button opens a detached system-information window with CPU, memory, swap, network, and filesystem status that updates with the sidebar data.

### Fixed

- **Fix the long shell-integration setup command appearing after SSH login (#266).** Late-echoed initialization commands are now filtered even when they arrive after the initial connection-output suppression window.
- **Fix a large blank area under the SFTP file list (#259).** The Files / Tunnels content panes now render mutually exclusively, so the hidden tunnel panel no longer consumes SFTP panel layout height and the file list regains its available space.
- **Fix shell-integration setup echo leaking on oh-my-zsh servers (#257).** When connecting to zsh/oh-my-zsh hosts, the setup-echo suppression now handles `\r` and soft-wrapped output and anchors removal on the setup command suffix, preventing the `test -z "$FISH_VERSION" ...` command from appearing on the first terminal screen.

## [0.6.1] - 2026-07-11

### 新增 / Added

- **新增运行时 SSH 隧道面板 (#206)。** SFTP 底部面板新增“文件 / 隧道”切换，已连接 SSH 会话可在运行中新增和停止本地转发 `-L` 与 SOCKS 动态转发 `-D`，现有会话配置不会被自动改写。

### 修复 / Fixed

- **移除点击标签页时复制标签名称的旧行为。** 点击标签页现在只负责切换会话，多窗口/分屏标签交互不再污染剪贴板。

---

### Added

- **Add a runtime SSH tunnel panel (#206).** The SFTP bottom panel now has Files / Tunnels tabs, allowing connected SSH sessions to add and stop local `-L` forwards and SOCKS dynamic `-D` forwards at runtime without modifying the saved session configuration.

### Fixed

- **Remove the old copy-title-on-tab-click behavior.** Clicking a tab now only switches sessions, so multi-window/split-pane tab interaction no longer overwrites the clipboard.

## [0.6.0] - 2026-07-10

### 修复 / Fixed

- **修复拖动资源侧栏宽度时突然变宽的问题 (#244)。** 资源侧栏分隔条改为使用稳定的窗口绝对坐标计算宽高，不再把移动中的分隔条局部坐标反复累加到当前宽度，避免拖动时宽度突然跳变。
- **修复 Windows 10 无边框窗口点击坐标整体错位的问题 (#193)。** Windows 创建 Slint/winit 窗口前会禁用 undecorated shadow 兼容层，避免部分 Win10 环境把隐藏边框计入命中区域，导致渲染位置与鼠标点击位置产生垂直偏移。
- **改善 Windows 高 DPI 缩放下字体发糊的问题 (#224)。** Windows 默认使用 Slint software 渲染器，避开 2K/4K 屏幕开启 125%/150% 等缩放时 OpenGL/FemtoVG 路径可能导致的 UI 与设置页文字偏糊问题；仍可通过 `SLINT_BACKEND` 手动切换渲染器。
- **修复 SFTP 面板拖动后拖拽上传命中区域错误的问题 (#253)。** 文件拖拽上传的落点判断会跟随 SFTP 面板的左、右、上、下停靠位置，只在当前文件列表区域内触发上传，不再固定只识别默认底部文件区。
- **支持显式选择键盘交互认证 (#249)。** SSH 会话新增“键盘交互”认证方式，可直接走 keyboard-interactive 登录；密码 / 首次应答会自动用于第一条普通提示，MFA / OTP 等额外提示继续弹窗询问，SFTP 连接也复用同一认证路径。
- **修复 macOS 触控板无法滚动终端的问题 (#252)。** 终端滚动命中层显式铺满输出区域，并在 macOS 上增加 winit 级触控板滚轮兜底；触控板双指滚动会进入终端回滚/alt-screen 滚轮逻辑，不再只能拖动右侧滚动条。

---

### Fixed

- **Fix sudden resource-sidebar width jumps while resizing (#244).** The resource-sidebar splitter now computes size from stable window-space coordinates instead of repeatedly adding local splitter deltas to the current width, preventing resize jumps while dragging.
- **Fix whole-window click offset on Windows 10 frameless windows (#193).** Windows now disables winit's undecorated-shadow compatibility layer before creating Slint/winit windows, preventing some Win10 environments from counting hidden frame space in hit testing and shifting clicks vertically away from rendered pixels.
- **Improve blurry text on Windows high-DPI scaling (#224).** Windows now defaults to Slint's software renderer, avoiding the OpenGL/FemtoVG path that can make UI and settings text look soft on 2K/4K displays using 125%/150% scaling; `SLINT_BACKEND` can still override the renderer manually.
- **Fix drag-and-drop upload hit testing after moving the SFTP panel (#253).** File-drop upload detection now follows the SFTP panel on the left, right, top, or bottom dock and only triggers inside the current file-list area instead of staying fixed to the default bottom panel.
- **Support explicit keyboard-interactive authentication (#249).** SSH sessions can now choose keyboard-interactive directly; the saved password / first answer is used for the first regular prompt, MFA / OTP prompts still ask interactively, and SFTP reuses the same auth path.
- **Fix terminal scrolling with the macOS trackpad (#252).** The terminal scroll hit layer now explicitly covers the output area, and macOS gets a winit-level trackpad wheel fallback; two-finger scrolling feeds the terminal scrollback/alt-screen wheel path instead of requiring the scrollbar thumb.

## [0.5.71] - 2026-07-10

### 新增 / Added

- **SFTP 文件列表支持排序 (#248)。** 文件列表的名称、大小、修改时间表头支持点击排序，点击循环为升序、降序、恢复默认；右键菜单新增“清除排序”，可直接恢复默认排序。

### 改进 / Changed

- **WebDAV 上传前自动创建缺失目录。** 上传连接配置前会逐级检查远端父目录，目录不存在时尝试通过 WebDAV `MKCOL` 创建；如果文件夹不存在且无权限创建，会返回明确提示“文件夹不存在也无权限创建”。

### 修复 / Fixed

- **修复顶部工具栏与 SFTP 操作栏间距问题 (#245)。** 统一沉浸式标题栏场景下顶部工具栏图标的 Y 轴计算，并增加 SFTP 文件面板操作栏高度和上下内边距，避免上传按钮贴近拖动条。
- **修复复制终端软换行文本时多出换行的问题 (#241)。** 终端行会保留 vt100 的软换行标记，复制选区时跳过由终端宽度造成的自动折行换行，只在真实换行处插入换行符。
- **修复部分旧服务器 SFTP 认证失败的问题 (#186)。** SFTP 在 password 认证被拒后会像终端连接一样重连并尝试 keyboard-interactive，兼容只开放键盘交互认证的 GBK/旧服务器。

---

### Added

- **Support sorting the SFTP file list (#248).** The name, size, and modified-time headers now cycle through ascending, descending, and default order when clicked. The context menu also adds “Clear sort” to restore the default order.

### Changed

- **Create missing WebDAV folders before upload.** Before uploading the connection config, WebDAV now checks each remote parent folder and creates missing folders with `MKCOL`; if a folder is missing and cannot be created, it reports “folder does not exist and cannot be created”.

### Fixed

- **Fix top toolbar and SFTP action bar spacing (#245).** The top toolbar Y offset is now centralized for immersive-titlebar layouts, and the SFTP file panel action bar has more height and vertical padding so the upload button no longer sits too close to the splitter.
- **Preserve logical lines when copying soft-wrapped terminal text (#241).** Terminal rows now retain vt100 soft-wrap metadata, and selection copy skips newlines introduced only by terminal-width wrapping while preserving real line breaks.
- **Fix SFTP authentication on some legacy servers (#186).** When password authentication is rejected, SFTP now reconnects and tries keyboard-interactive like terminal sessions do, improving compatibility with GBK/legacy servers that only allow keyboard-interactive auth.

## [0.5.7] - 2026-07-08

### 新增 / Added

- **新增默认壁纸 MS (#231)。** 新用户首次启动默认使用 `assets/ms.jpg` 作为壁纸；已有用户配置不会被迁移或覆盖，保留原本的壁纸选择。

### 改进 / Changed

- **优化标签页标题显示与复制 (#228)。** 标签页宽度会按标题显示宽度动态调整，中文等非 ASCII 字符按双宽估算，长标题会适当缩小字号以减少截断；移除悬浮提示以避免影响顶部拖动交互，单击标签页可复制完整标题。
- **优化壁纸设置面板滚动。** 内置壁纸列表过宽时会在设置面板内横向滚动，避免缩放或窗口较窄时壁纸选项溢出。
- **欢迎页作为侧栏时隐藏空会话提示。** 开启“欢迎页为侧栏”后，不再在主区域显示“从左侧选择一个会话开始”，避免提示遮挡壁纸和主界面。

### 修复 / Fixed

- **修复版本号与发布校验问题 (#226, #229, #236)。** 命令行支持 `--version` / `-V`，发布脚本与工作流会校验 Cargo 版本、锁文件版本和产物版本，避免再次发布版本号不一致的构建。
- **修复程序目录配置被卸载删除后连接丢失的问题。** 启动时如果程序目录配置没有连接，会从用户目录配置副本恢复 `sessions.json`、`secret.key` 和 `known_hosts`；后续保存会同步写入程序目录和用户目录两份配置，降低更新/卸载误删风险。
- **修复串口历史输出搜索不到的问题 (#233)。** 当前可见行没有命中时会继续搜索 scrollback 历史，找到匹配后自动滚动到对应位置并重绘高亮。
- **修复 Windows 无边框窗口恢复后超出屏幕的问题 (#234)。** 启动与保存布局时按当前显示器尺寸钳制窗口大小，并读取 native 最大化状态，避免 Win11 下恢复到大于屏幕的窗口尺寸。

---

### Added

- **Add MS as the default wallpaper (#231).** New users now start with `assets/ms.jpg` as the default wallpaper; existing user configurations are not migrated or overwritten.

### Changed

- **Improve tab title display and copy (#228).** Tab widths now adapt to the title's display width, counting Chinese and other non-ASCII characters as double width, and long titles use a smaller font to reduce truncation. Hover tooltips were removed to avoid interfering with top-bar drag interactions, while clicking a tab copies the full title.
- **Improve scrolling in wallpaper settings.** Built-in wallpaper choices now scroll horizontally inside the settings panel instead of overflowing on smaller or scaled windows.
- **Hide the empty-session prompt when the welcome page is docked as a sidebar.** The main pane no longer shows "Select a session from the left to start" when the welcome sidebar is already visible.

### Fixed

- **Fix version and release validation issues (#226, #229, #236).** The CLI supports `--version` / `-V`, and release scripts/workflows validate Cargo versions, lockfile versions, and built artifact versions to prevent mismatched releases.
- **Recover connections when the program-directory config was removed during uninstall/update.** If the program config has no connections, startup restores `sessions.json`, `secret.key`, and `known_hosts` from the user config backup; future saves write both the program directory and user directory copies.
- **Fix searching serial scrollback history (#233).** When no visible row matches, search continues through scrollback history, scrolls to the first match, and redraws highlights.
- **Clamp restored frameless windows to the current monitor on Windows (#234).** Startup and layout saving now clamp window size to the visible monitor and read the native maximized state, preventing Win11 restores from exceeding the screen.

## [0.5.6] - 2026-07-06

### 修复 / Fixed

- **修复分屏终端在右侧资源面板展开时被错误压缩到 10 列。** 显式绑定分屏内容区尺寸，并仅在终端视图拥有真实布局尺寸后才上报 resize，避免右侧资源面板展开时的瞬时 0 宽布局被折算成 10 列，导致右侧终端内容异常换行。

---

### Fixed

- **Avoid transient 10-column terminal resize in split panes.** Explicitly size the split-pane content area and only report terminal resize events after the terminal view has a real layout size. This prevents right resource panel changes from turning a transient zero-width layout into a 10-column terminal resize.

## [0.5.5] - 2026-07-05

### 新增 / Added

- **支持分屏合并 (#216)。** 标签页右键菜单新增「Merge panes」，可将当前分屏的所有标签合并到其它 pane，并自动折叠空分屏。
- **支持拖到标签栏合并分屏。** 像 IDEA 一样，将某个分屏里的标签拖到另一个分屏的标签栏后释放，即可把标签移入目标标签组；源分屏移空后会自动合并回单窗口。

### 改进 / Changed

- **优化当前标签页识别度 (#200)。** 暗色模式下当前标签页使用更明确的层级底色；开启壁纸时会从壁纸取色，让标签栏更沉浸。
- **标签页关闭按钮固定在右侧。** 短标签名不再把关闭按钮挤到中间，所有标签的关闭入口位置保持一致。
- **关闭确认弹窗按钮接入主题色。** 关闭应用确认弹窗不再使用系统默认蓝色按钮，主按钮会跟随主题和壁纸取色。

### 修复 / Fixed

- **修复 less 搜索高亮不可见 (#217)。** 正确处理默认前景/背景色下的 reverse-video 反色序列，使 `less` 中 `/` 或 `?` 搜索命中能够正常显示高亮。

---

### Added

- **Split-pane merging (#216).** The tab context menu now includes "Merge panes", moving all tabs from the current split pane into another pane and collapsing the emptied pane automatically.
- **Drag-to-tab-strip pane merge.** Like IDEA, dragging a tab from one split pane onto another pane's tab strip moves it into that tab group; if the source pane becomes empty, it collapses back into a single window.

### Changed

- **Improve active-tab visibility (#200).** Dark mode now gives the active tab a clearer surface level, while wallpaper mode derives the active-tab colour from the wallpaper for a more immersive look.
- **Pin tab close buttons to the right edge.** Short tab names no longer pull the close button toward the middle, keeping the close affordance aligned across tabs.
- **Theme the close-confirmation buttons.** The app-close confirmation dialog now uses themed buttons instead of the platform-default blue button, so the primary action follows the current theme and wallpaper accent.

### Fixed

- **Fix invisible `less` search highlights (#217).** Reverse-video sequences with default foreground/background colours now render a visible background, so `/` and `?` matches in `less` are highlighted correctly.

## [0.5.4] - 2026-07-04

### 新增 / Added

- **SSH 跳板机（堡垒机）支持 (#211)。** 会话可指定另一个已保存的 SSH 会话作为跳板机（类似 OpenSSH 的 ProxyJump）：先连上跳板并认证，在其上开一条 direct-tcpip 通道到目标机，再完成目标机的 SSH 握手。终端与 SFTP 两条连接都经跳板走，跳板连接在整个会话期间保活、会话关闭时一并断开。跳板复用被引用会话自身的主机/账号/密钥/keyboard-interactive 认证，未存凭据时沿用原有登录弹窗；自动忽略指向自己或已删除会话的无效引用；当前仅支持单级跳板。会话对话框「高级」区（仅 SSH）新增「跳板机（可选）」下拉。

### 修复 / Fixed

- **修复多会话大量输出导致界面卡死 (#209)。** 将 VT100 解析移出 UI 线程、按约 30fps 节流渲染、合并输出块并改用按标签页独立的缓冲锁，某台服务器解压大量文件时不再拖垮其它会话与整个界面。
- **修复欢迎页会话面板首次建会话时高度跳变 (#214)。** 快速连接卡片现在始终撑满剩余高度、空状态占位区随之拉伸，建会话前后面板高度保持一致、不再跳动。

---

### Added

- **SSH jump host (bastion) support (#211).** A session can tunnel through another saved SSH session as a jump host (like OpenSSH's ProxyJump): connect and authenticate to the jump, open a direct-tcpip channel to the target, and run the target's SSH handshake over it. Both the shell and SFTP connections go through the jump, which is kept alive for the whole session and torn down when it closes. The jump reuses the referenced session's own host/user/key/keyboard-interactive auth, falling back to the usual login prompt when no credentials are stored; dangling or self references are ignored; single hop only for now. The session dialog's Advanced section (SSH only) gains an optional "Jump host" dropdown.

### Fixed

- **Fix UI freeze on heavy output across multiple sessions (#209).** VT100 parsing moved off the UI thread, rendering throttled to ~30fps, output chunks coalesced, and per-tab buffer locks adopted, so unzipping many files on one server no longer stalls other sessions or the whole UI.
- **Stop the welcome session panel height jump on the first session (#214).** The quick-connect card now always fills the remaining height and the empty-state placeholder stretches to match, keeping the panel height stable before and after adding a session.


## [0.5.3] - 2026-07-04

### 新增 / Added

- **欢迎页侧栏支持四向停靠与持久化。** “欢迎页为侧栏”开启后，快速连接面板现在可以拖到左/右/上/下任一侧，并记住停靠位置、宽度和收起状态。
- **资源面板收起状态持久化。** 资源面板的展开/收起会按最后一次用户操作恢复；只有老配置里没有该状态时，才回退读取“设置 - 界面 - 侧栏”的默认收起设置。
- **同边收起图标栏合并与外侧停靠。** 快速连接和资源面板在同一侧时，只允许一个面板展开；两个都收起时图标位于同一列/同一行；一个展开一个收起时，收起图标栏始终贴在该侧最外侧。
- **资源面板新增内部浅色内容底。** 资源面板现在和快速连接一样有 inset 的圆角浅色/磨砂内容底，视觉层级更统一。
- **开发构建提速配置。** dev profile 下本 crate 取消优化、依赖保持轻度优化，并在 Windows MSVC 下使用 `rust-lld.exe`，提升日常增量 build/check 速度。

### 修复 / Fixed

- **修复欢迎页为侧栏时 tab 栏仍显示“+”的问题。** 开启欢迎页侧栏后，tab 栏不再显示新建欢迎页入口，避免无法切回欢迎页的误导。
- **修复启动时同边双面板同时展开的兜底问题。** 如果配置恢复后快速连接和资源面板同边且都处于展开状态，启动时会自动收起资源面板，保持“一侧只展开一个面板”。
- **修复不同停靠方向下收起箭头位置和图标不一致。** 收起按钮按停靠方向放到合适一侧，并统一使用 Material Icons 箭头。

---

### Added

- **Four-edge docking and persistence for the welcome sidebar.** When “Welcome page as sidebar” is enabled, the quick-connect panel can now dock to the left, right, top, or bottom, and remembers its dock edge, size, and collapsed state.
- **Persistent resource-panel collapse state.** The resource panel now restores the user’s last expanded/collapsed state; older configs without this state still fall back to the Interface sidebar default.
- **Merged outer collapse strips for same-edge panels.** When quick connect and the resource panel share an edge, only one panel expands at a time; collapsed icons share one column/row, and a collapsed strip stays on the outer edge when the other panel is expanded.
- **Inset light content surface for the resource panel.** The resource panel now matches quick connect with an inset rounded frosted content surface.
- **Faster development builds.** The dev profile now leaves the local crate unoptimized, keeps dependencies lightly optimized, and uses `rust-lld.exe` on Windows MSVC for faster incremental build/check cycles.

### Fixed

- **Hide the tab “+” button when the welcome page is a sidebar.** This avoids a misleading new-welcome-tab entry when the welcome page already lives in the sidebar.
- **Prevent same-edge double-expanded panels on startup.** If restored config would expand both quick connect and the resource panel on the same edge, the resource panel is collapsed at startup.
- **Normalize collapse arrow placement and icons across dock edges.** Collapse buttons now use Material Icons and move according to the current dock edge.


## [0.5.1] - 2026-07-01

### Added / 新增

- **会话备注 + 快捷命令「点击是否自动回车」选项(B站建议)
  1. 会话备注:新建/编辑会话对话框加「备注(可选)」字段,存跳板机信息、
         账号提示、负责人等任意文字。Session 新增 note 字段(serde 默认空,兼容
         老配置),随会话持久化。2. 快捷命令回车选项:新增/编辑快捷命令时多一个开关「点击即发送执行」
         (默认开,保持现状)。关闭后,点击该快捷命令只把命令填入输入框、不加
         末尾回车、不发送,方便先微调再回车发送(仿 FinalShell)。QuickCommand
         新增 send_enter 字段(serde 默认 true,老命令照常点击即执行)。 涉及 config.rs(两个字段 + default_true)、app.rs(两条 plumbing)、 session_dialog.slint(备注字段)、app.slint(对话框属性/回调/复选框)、 terminal_view.slint(QuickCmd.send-enter + 点击分支)。

---

  per-session note + quick-command "send on click" toggle (bilibili suggestions)

  1. Session note: the new/edit session dialog gains an optional "Note" field for
       stashing jump-host details, credential hints, an owner, etc. Session gets a
       `note` field (serde default empty, so old configs load) persisted with it.2. Quick-command Return toggle: adding/editing a quick command now has a "Send +
       run on click" switch (on by default = current behaviour). When off, clicking
       the command only drops it into the input box — no trailing Return, not sent —
       so it can be tweaked before sending (like FinalShell). QuickCommand gets a
       `send_enter` field (serde default true, existing commands keep executing).Touches config.rs (two fields + default_true), app.rs (both plumbings), session_dialog.slint (note field), app.slint (dialog props/callbacks/checkbox), terminal_view.slint (QuickCmd.send-enter + the click branch).


## [0.5.0] - 2026-06-30

### Added / 新增

- **分屏(IDEA 式拖动分屏)。** 标签右键「向右拆分 / 向下拆分」,或直接把标签拖到某个 pane 的上/下/左/右
  边缘(带高亮预览)即可分屏;中间的分隔条可拖动调整两边比例,支持任意嵌套。每个 pane 有自己独立的标签组
  和当前标签;关掉某个 pane 的最后一个标签会自动折叠回去。
  **Split panes (IDEA-style drag-to-split).** Right-click a tab → "Split right / Split down", or just
  drag a tab to a pane's top / bottom / left / right edge (with a highlight preview) to split; drag the
  splitter between panes to rebalance, nest arbitrarily. Each pane has its own tab group and active tab;
  closing a pane's last tab collapses it back.

- **复制打开(再开一个当前会话)。** 终端标签右键「复制打开」,对当前会话再开一条独立连接,落在同一个 pane。
  **Duplicate connection.** A terminal tab's right-click menu opens a second, independent connection to
  the same session, landing in the same pane.

- **欢迎页可设为侧栏 + IDEA 式收起抽屉。** 设置 → 界面 → 欢迎页,可把会话列表停靠到左侧(不再占用一个「新
  标签页」标签),打开的会话占据中央;欢迎页 / 资源面板 / SFTP 收起后都变成沿停靠边的「图标条」(点图标
  展开),取代原来的箭头展开按钮。欢迎侧栏宽度可拖动调整。
  **Welcome page as a sidebar + IDEA-style collapse drawers.** Interface → Welcome page can dock the
  session list on the left (no more "New tab" tab); opened sessions fill the centre. The welcome /
  resource / SFTP panels now collapse to an icon strip along their docked edge (click to re-open),
  replacing the old arrow expand button. The welcome sidebar is drag-resizable.

- **沉浸式壁纸遮罩透明度可调 + 界面字体大小。** 设置 → 界面 → 壁纸 新增「壁纸遮罩透明度」拖动条,自己调
  壁纸透出的程度(只影响背景填充,不动文字);设置 → 界面 → 字体 新增「界面字体大小」,可单独放大设置面板。
  **Adjustable wallpaper-overlay opacity + settings font size.** Interface → Wallpaper adds a
  "Wallpaper transparency" slider controlling how much the wallpaper shows through (background fills
  only, text untouched); Interface → Font adds a "Settings font size" control to enlarge the panel.

- **每个会话独立记住自己的 SFTP 状态。** SFTP 的收起 / 高度 / 宽度改为按会话独立,分屏下各 pane 互不影响
  (新会话默认读「默认收起 SFTP」等公共配置)。
  **Per-session SFTP state.** SFTP collapse / height / width are now remembered per session, so split
  panes no longer interfere with one another (new sessions seed from the shared defaults).

### Fixed / 修复

- **设置面板字体发虚。** 设置卡片居中后落在半像素位置,导致面板内文字渲染在亚像素偏移上而发虚;现对齐到
  整数逻辑像素,和资源面板一样清晰。
  **Blurry settings-panel text.** The settings card was centred on a half-pixel, so its text rendered on
  subpixel offsets and looked soft; it now snaps to whole logical pixels, as crisp as the resource panel.

## [0.4.20] - 2026-06-28

### Added / 新增

- **终端内容随窗口缩放重排 (reflow) (#169)。** 此前拖动窗口宽度时,已打印的内容会被截断(变窄丢右半、
  变宽接不回)。现保留喂给 vt100 的字节流(限长 2 MiB),窗口宽度变化时用新宽度重放一遍,历史与当前屏
  按新宽度重新折行——变窄换行、变宽接回,全程不丢字符;对齐 FinalShell。alt-screen(tmux/vim)仍由
  远端 SIGWINCH 重绘。
  **Terminal content reflows on window resize (#169).** Dragging the width used to clip already-printed
  lines. meatshell now retains a capped (2 MiB) copy of the byte stream and replays it at the new width,
  rewrapping scrollback and the live screen with no lost characters, matching FinalShell. Alt-screen
  programs (tmux/vim) still rely on the remote's SIGWINCH redraw.

- **alt-screen 里把鼠标滚轮转发给程序 (#170)。** 之前在 tmux / less / vim 等全屏程序里滚轮被吞掉、滚不动。
  现转发给远端:程序开了鼠标跟踪(如 tmux `mouse on`)就发滚轮鼠标事件(SGR / X10),否则退化为方向键
  (alternate-scroll),让 less / man / vim 也能滚。对齐 FinalShell / MobaXterm。
  **Forward the mouse wheel to alt-screen programs (#170).** In tmux / less / vim the wheel did nothing.
  It is now forwarded — a mouse-wheel event when the app tracks the mouse (e.g. tmux `mouse on`), else
  arrow keys (alternate-scroll) so less / man / vim scroll. Matches FinalShell / MobaXterm.

- **文本批量导入 SSH 连接 (#150)。** 设置菜单新增「批量导入(文本)」,每行 `host|port|user|password|name`
  (后面字段可省略),一次粘贴导入多台主机;按 host+user+port 去重,密码加密入库。
  **Batch-import SSH connections from text (#150).** A new "Batch import (text)" menu item accepts
  `host|port|user|password|name` per line (trailing fields optional), importing many hosts from one
  paste; dedupes by host+user+port, passwords encrypted at rest.

- **新建 / 编辑会话的「分组」改为可输入下拉框 (#179)。** 既能手输新分组,也能点 ▼ 从已有分组里选。
  **The session dialog's "Group" field is now an editable dropdown (#179).** Type a new group, or pick
  an existing one from the ▼ list.

- **终端支持 Shift+Insert 粘贴 (#144)。** X11 / xterm 的经典粘贴键现在也认。
  **Paste with Shift+Insert in the terminal (#144).** The classic X11 / xterm paste shortcut now works.

### Fixed / 修复

- **主机密钥被拒后不再卡死新连接 (#152)。** 首次连接弹「未知主机」确认框时,若误点卡片外背景把它关掉,
  之前会把该主机缓存成「拒绝」,导致这一轮运行里之后每次连它都直接报 "Unknown server key",必须重启。
  现在:拒绝不再写缓存(下次连接照常再弹),且安全确认框不再响应背景点击关闭。
  **A rejected host key no longer locks out new connections (#152).** Dismissing the "Unknown host"
  dialog by clicking the backdrop used to cache a reject for the whole run, so every later connect
  failed with "Unknown server key" until restart. Rejections are no longer cached (the next connect
  prompts again), and the security dialog no longer dismisses on a backdrop click.

- **兼容旧服务器算法,修复 "No common algorithm" 连不上 (#172)。** russh 默认只协商现代算法,老服务器 /
  网络设备只支持旧 KEX(group14 / group1-sha1)或 CBC 加密时握手失败。现把这些作为兜底追加(现代算法
  仍优先),终端与 SFTP 一致,旧设备也能连。
  **Reach legacy servers, fixing "No common algorithm" (#172).** russh's defaults negotiate only modern
  algorithms; old servers / gear that only speak legacy KEX (group14 / group1-sha1) or CBC ciphers failed
  the handshake. These are now offered as fallbacks (modern still preferred) for both the shell and SFTP.

- **SFTP 文件修改时间按本地时区显示 (#168)。** 之前按 UTC 显示,UTC+8 用户看到的时间差 8 小时。现用本机
  时区换算(跟随系统,不写死)。
  **SFTP file mtime shown in local time (#168).** It was rendered as UTC (8 h early for a UTC+8 user);
  now converted to the machine's local timezone.

- **Linux 缩放窗口后鼠标卡在缩放态 (#159)。** 从边角缩放后,窗口管理器吃掉了结束缩放的松开事件,Slint
  一直保持着对缩放热区的指针抓取——之后到处点都触发缩放。现在缩放后主动补一个释放事件让 Slint 丢掉抓取
  (X11 必现、Wayland 偶发都修)。
  **Mouse stuck in resize mode after a Linux window resize (#159).** The window manager consumed the
  button-release that ends a resize, so Slint kept its pointer grab on the resize handle and every click
  re-started a resize. We now dispatch a synthetic release afterwards so Slint drops the grab (fixes both
  the reliable X11 case and the occasional Wayland one).

- **shell 集成回显抑制窗口 1.2s→2s (#176)。** 慢速 PTY / SSH 上,注入的初始化命令回显 + OSC 7 晚于 1.2s
  到达,导致回退过早、注入行泄漏到终端。放宽到 2s。
  **Widen the shell-integration echo-suppression window 1.2s→2s (#176).** On slow PTY / SSH the injected
  setup line's echo + OSC 7 arrived after 1.2 s, so it fell back early and the line leaked into the
  terminal.

- **设置菜单加批量导入后溢出 (#150)。** 设置下拉菜单原来写死高度,加第 8 项后末项溢出圆角背景;改为跟随
  内容高度自适应。
  **Settings menu overflowed after the batch-import entry (#150).** The dropdown had a hardcoded height;
  it now sizes to its content.

### Performance / 性能

- **合并 shell 输出事件,修复 tail -f 等高频输出导致界面假死 (#171)。** 事件泵原来逐个把每段输出投递到 UI
  线程并整屏渲染,`tail -f` / 大文件刷屏时 UI 被淹没成假死。现一次性扫空已排队事件、合并相邻输出,一波
  突发只解析 + 渲染一次,界面保持响应。
  **Coalesce shell output events, fixing the tail -f UI freeze (#171).** The pump dispatched every output
  chunk to the UI thread for a full render; under high-frequency output the UI drowned. It now drains
  queued events at once and merges adjacent output, parsing + rendering a burst once.

## [0.4.19] - 2026-06-28

### Added / 新增

- **macOS 沉浸式标题栏 (#162)。** 此前 Mac 保留原生标题栏,暗模式下顶部是一条突兀的白条。现把
  原生标题栏设为透明并让窗口内容延伸到其下(fullSizeContentView),标题栏改为显示窗口底色 / 壁纸,
  跟随暗 / 浅色;顶部预留交通灯按钮的位置并做磨砂,与其它面板统一。Windows/Linux 不受影响。
  **Immersive title bar on macOS (#162).** macOS kept the native title bar, which showed a jarring
  white strip at the top in dark mode. The native title bar is now transparent with the window content
  extending under it (fullSizeContentView), so it shows the window background / wallpaper and follows
  dark / light; the top reserves room for the traffic-light buttons and is frosted to match the other
  panels. Windows/Linux unaffected.

### Fixed / 修复

- **修正 macOS 快捷键映射,0.4.18 写反了 (#158)。** Slint 在 macOS 上把 `control` 报成 Cmd(⌘)、
  `meta` 报成物理 Ctrl,0.4.18 正好用反,导致 ⌘ 快捷键不触发、物理 Ctrl 反而误触发,基本不可用。
  本版改正并在真机(Mac mini M4)逐一验证:⌘C / ⌘V / ⌘F / ⌘⇧R / ⌘S 正常触发,物理 Ctrl 的
  ^C / ^X / ^U / ^W 正常直达 shell。另外 macOS 上 Cmd+字母 经 Slint 送来的是控制字符(⌘S = `\u{13}`),
  编辑器保存据此补上识别,修复 ⌘S 失灵。
  **Corrected the macOS shortcut mapping that 0.4.18 had backwards (#158).** On macOS Slint reports
  `control` as Cmd (⌘) and `meta` as the physical Ctrl; 0.4.18 used them the wrong way round, so ⌘
  shortcuts did nothing and the physical Ctrl triggered them instead — essentially unusable. This
  release fixes it and verifies every case on real hardware (Mac mini M4): ⌘C / ⌘V / ⌘F / ⌘⇧R / ⌘S
  fire correctly and the physical Ctrl's ^C / ^X / ^U / ^W reach the shell. Also, on macOS Cmd+letter
  arrives as a control char (⌘S = `\u{13}`), so the editor's save now recognizes that form too, fixing ⌘S.

## [0.4.18] - 2026-06-26

### Added / 新增

- **Windows 11 圆角窗口 + 投影 (#162 / #166)。** 自绘标题栏的无边框窗口此前是直角、无阴影,
  不符合 Win11 风格。现用 DWM 给它补上系统**圆角**(DWMWA_WINDOW_CORNER_PREFERENCE)和**投影**
  (DwmExtendFrameIntoClientArea);Win10 自动忽略圆角属性,其他平台无影响。
  **Native rounded corners + drop shadow on Windows 11 (#162 / #166).** The frameless window (custom
  title bar) had square corners and no shadow. DWM now gives it the system rounded corners and
  shadow; ignored on Windows 10, a no-op elsewhere.

- **macOS 上 app 快捷键改用 Cmd(⌘),释放 Ctrl 给终端 (#158)。** Mac 有 Ctrl 和 Cmd 两个键,之前
  app 快捷键全占了 Ctrl,导致 nano 里 ^X 等控制键发不到 shell。现按 macOS 习惯:查找 / 复制 /
  粘贴 / 历史 / 保存用 ⌘,物理 Ctrl 原样直达 shell;命令框的 Ctrl+A/E/K/U 行编辑保留 Ctrl;设置 →
  快捷键也显示 ⌘ / ⌃。Windows/Linux 不变。
  **macOS app shortcuts now use Cmd (⌘), freeing Ctrl for the terminal (#158).** macOS has both Ctrl
  and Cmd; app shortcuts all used Ctrl, so terminal control keys (^X in nano…) couldn't reach the
  shell. Now find / copy / paste / history / save use ⌘ and the physical Ctrl passes straight through;
  the command box's Ctrl+A/E/K/U line editing stays on Ctrl; Settings → Shortcuts shows ⌘ / ⌃.
  Windows/Linux unchanged.

### Fixed / 修复

- **SFTP 闲置一段时间后失效 (#160)。** SFTP 连接没有 keepalive,空闲时被 NAT / 防火墙 / 服务器空闲
  超时掐断,之后点目录"文件夹读取失败"、增删改全废。两条连接(终端 + SFTP)现都加 30s keepalive
  保活,真死了由 keepalive_max 关闭。
  **SFTP stopped working after sitting idle (#160).** The SFTP connection had no keepalive, so it was
  silently dropped by NAT / firewall / server idle timeouts; afterwards every operation failed. Both
  connections now send a 30 s keepalive, with keepalive_max still closing a genuinely dead one.

- **git clone / curl 输出在极窄列(~10)乱折行 (#163)。** 布局回流时 root.width 瞬间读成 ≈0,终端
  列数塌到下限 10 并立刻 resize 远程 PTY,正在跑的输出就按 10 列乱折。现给 PTY resize 加 150ms
  防抖,只应用静置后的尺寸,一闪而过的坏值不再发到服务器。
  **git clone / curl output wrapped at ~10 columns (#163).** A layout reflow momentarily reported a
  near-zero width, collapsing the terminal column count to its floor of 10 and resizing the remote
  PTY, which garbled in-flight output. PTY resizes are now debounced (150 ms) so only the settled
  size reaches the server.

- **设置 / 下载下拉菜单在资源面板停靠时错位。** 资源面板停右 / 上时齿轮 / 下载按钮会随工具栏位移,
  但两个下拉用的是固定坐标,会飘到资源面板上。现让下拉跟随按钮位移。
  **Settings / download dropdowns floated over the docked resource panel.** The gear / download
  buttons shift with the toolbar when the resource panel docks right / top, but the two dropdowns
  used fixed coordinates. They now follow their buttons.

- **浅色模式次要 / 弱化文字太浅。** 沉浸壁纸 + 浅色下,副标题、磁盘 / 路径标签、说明文字等灰得发飘、
  对比度差。浅色模式的 text-secondary / text-muted 已加深(深色模式不变)。
  **Faint secondary / muted text in light mode.** With the immersive wallpaper + light mode,
  subtitles, disk / path labels and hints were too pale on the bright background. Light-mode
  secondary / muted text is darkened (dark mode unchanged).

- **沉浸壁纸下,收起的资源面板展开按钮旁露出"黑块"。** 给展开按钮预留的 30px 空位没有背景,露出
  底下深色壁纸,浅色主题里就是一小块黑。现补上与按钮一致的磨砂背景。
  **A "black block" next to the collapsed resource-panel expand button in immersive mode.** The 30px
  gap reserved for the expand button had no background and showed the raw (dark) wallpaper; it now
  uses the same frosted background as the button.

### Security / 安全

- **记录 RUSTSEC-2026-0154 不可达,暂不升级 russh (#151)。** 该 DoS 在 russh 的 ssh-agent 帧解析,
  meatshell 完全不用 ssh-agent,漏洞代码路径在本二进制里不可达、不可利用;而唯一修复版
  (russh ≥ 0.60.3)会引入一堆**预发布**加密库(ed25519-dalek pre、aes-gcm rc…),在 SSH 客户端里
  用未审计的 rc 密码库风险更大。故 russh 暂留 0.49,等其依赖脱离 -rc 再迁移;新增 audit.toml 附完整理由。
  **Documented RUSTSEC-2026-0154 as unreachable; holding russh at 0.49 (#151).** The DoS is in russh's
  ssh-agent frame parsing, which meatshell never uses — the path is dead code here. The only patched
  russh (>= 0.60.3) drags in a stack of pre-release crypto crates, a worse trade than this unreachable
  DoS, so russh stays at 0.49 until its deps leave the -rc channel. Adds audit.toml with the full
  rationale.

## [0.4.17] - 2026-06-24

### Added / 新增

- **MFA / 验证码登录(JumpServer 等强制开启 MFA 的堡垒机)(#86)。** 这类堡垒机在
  keyboard-interactive 里先要密码、再要动态验证码;旧版对每个提示都回填密码,验证码那步
  必然失败(这正是"不支持 JumpServer"的真实原因)。现在密码挑战自动用已保存密码应答,
  其余挑战(MFA / 验证码)弹出「双重验证」对话框向你索取,回车即继续;终端与 SFTP 并发
  连接只问一次,输错码重连会重新弹框,而非静默重放旧码。
  **MFA / verification-code login on bastions that force MFA (JumpServer etc.) (#86).** Such
  bastions ask for the password then a one-time code over keyboard-interactive; the old code
  answered every prompt with the password, so the code step always failed. Now the password
  challenge is answered automatically and any other challenge pops a "Two-factor (MFA)" dialog
  showing the server's prompt; the shell and SFTP ask once, and a wrong code re-prompts on
  reconnect instead of being replayed.

- **纯键盘命令历史检索(#140)。** 命令框按 `Ctrl+R` 唤出历史并聚焦搜索框,`↑↓` 选择、
  回车执行、`Esc` 关闭并回到终端;终端里 `Ctrl+Shift+R` 跳过去(用 Shift 保留 shell 自身的
  反向搜索)。整个历史检索可全程不碰鼠标。
  **Keyboard-only command-history search (#140).** `Ctrl+R` in the command box opens the
  history with its search box focused; `↑↓` select, Enter runs, `Esc` closes and returns to
  the terminal. `Ctrl+Shift+R` jumps there from the terminal (Shift keeps the shell's own
  reverse-search).

- **会话选项:禁用 shell 集成(Windows / pwsh 服务端)(#140)。** 会话编辑「高级」里新增
  开关,勾上后跳过 cwd 跟随注入与远程资源监控——专为非 POSIX shell(Windows pwsh/cmd)
  准备,避免注入破坏 shell。
  **Session option: disable shell integration (Windows / pwsh server) (#140).** A new toggle
  in the session dialog's advanced section skips the cwd-follow hook and the resource monitor —
  for non-POSIX shells (Windows pwsh/cmd) where injecting them breaks the shell.

### Changed / 优化

- **空闲降耗:失焦停光标闪烁 + 后台暂停/降频系统采样(#127)。** 几个周期性定时器原先即便
  窗口在后台、终端空闲也照常触发整窗重绘。现在:光标在窗口失焦时停止闪烁(改为常亮);
  系统采样在最小化/被遮挡时暂停、仅失焦时降到 ~5s。实测后台空闲 CPU 从约 10% 降到接近 0。
  **Cut idle CPU: stop the cursor blink when unfocused, pause/throttle the system sampler in
  the background (#127).** Periodic timers used to repaint the whole window even backgrounded
  and idle. The cursor now stops blinking (shows solid) when the window is unfocused, and the
  sampler pauses when minimized/occluded and backs off to ~5 s when merely unfocused.

- **弹窗交互:Esc 关闭 + 关闭确认抢焦点(#140)。** 设置 / 关闭确认 / 凭据 / MFA 现在都能用
  `Esc` 关闭;关闭确认弹窗会抢走键盘焦点——回车/空格关闭、`Esc` 取消(「点叉 + 空格」一气
  呵成),终端背后不再被误输入。快捷键弹窗内容过多时可滚动。
  **Dialog interaction: Esc-to-close + focus the close-confirm dialog (#140).** Settings /
  close-confirm / credential / MFA dialogs now close with `Esc`; the close-confirm dialog grabs
  keyboard focus (Enter/Space close, `Esc` cancels) so X-then-Space closes it and the terminal
  no longer keeps receiving input behind it. The shortcuts dialog scrolls when it's too tall.

### Fixed / 修复

- **Windows / pwsh 服务端 shell 失效(回归,自 0.4.7)(#140)。** cwd 跟随注入的是 POSIX
  专用 hook,pwsh/cmd 既跑不了、也不回吐它等待的 OSC 7,导致客户端一直屏蔽终端输出、空白
  卡死(SFTP 是独立通道,所以不受影响)。现给屏蔽窗口加 1.2s 超时兜底:非 POSIX shell 也能
  正常显示;配合上面的「禁用 shell 集成」开关可做完全干净的处理。
  **Windows / pwsh server shell stopped working (regression since 0.4.7) (#140).** The
  cwd-follow setup injects a POSIX-only hook; a Windows pwsh/cmd shell can't run it and never
  echoes the OSC 7 the client waits for, so output stayed hidden and the terminal went blank.
  The suppression now has a 1.2 s timeout so a non-POSIX shell is usable again; pair it with the
  new "disable shell integration" toggle for a fully clean result.

- **修正 macOS 安装说明(#135)。** README 写的是 `tar -xzf …macos-*.tar.gz` + 裸 `meatshell`
  二进制,但实际发布产物是 `.zip` + `meatshell.app` 应用包,三条命令全对不上。已改为:解压
  `.zip` →(可选)移入 `/Applications` → 去 `com.apple.quarantine` 隔离属性 → `open`。
  **Fixed the macOS install instructions (#135).** The README said to `tar -xzf …macos-*.tar.gz`
  and run a bare `meatshell` binary, but the release artifact is a `.zip` containing
  `meatshell.app`. Updated to: unzip → optionally move to `/Applications` → clear
  `com.apple.quarantine` → `open`.

## [0.4.16] - 2026-06-23

### Added / 新增

- **沉浸式壁纸主题(可换壁纸 + 全局沉浸配色)。** 新增「设置 → 界面 → 壁纸」,提供
  macOS 风格的缩略图选择器:内置 **3 张**(简约·浅、简约·暗、**幻想3048**——赛博朋克合成波,
  星空 + 发光星球 + 霓虹网格,均为程序化绘制、无图片资源),也可「选择文件…」用自己的图片。
  选定后壁纸铺满整个窗口(含终端、侧栏、SFTP,以及独立的进程窗),各面板**磨砂半透**让壁纸
  透出,同时从壁纸提取主色**自动重着色强调色并微调背景**,深浅由壁纸亮度决定(内置款),
  自定义照片则交给主题开关手动控制可读性。**下个版本默认即「幻想3048 + 暗色」。**
  **Immersive wallpaper theming (custom wallpaper + global tinting).** Adds Settings →
  Interface → Wallpaper with a macOS-style thumbnail picker: **3 built-ins** (Meat Light,
  Meat Dark, and **Fantasy 3048** — a cyberpunk synthwave scene with a starfield, a glowing
  planet and a neon grid, all drawn procedurally with no image assets) plus a "Choose
  file…" option for your own image. The wallpaper fills the whole window (terminal,
  sidebars, SFTP and the detached process window), panels **frost translucently** to let it
  show through, the accent is **recoloured from the image's dominant colour** and surfaces
  are subtly tinted, with light/dark taken from the wallpaper's brightness (built-ins) while
  custom photos leave light/dark to the theme toggle for readability. **The next release
  ships with "Fantasy 3048 + dark" as the default.**

- **便携模式:配置改存到程序同目录的 `config/`(#141)。** 用户数据(`sessions.json`、
  加密密钥、`known_hosts`、`error.log`)现在优先存放在**可执行文件旁的 `config/` 文件夹**,
  整个程序可以随 U 盘携带,也不再往用户目录(`%APPDATA%`)里塞东西。当程序装在只读位置
  (如 Program Files / `/usr`)时,自动回退到原来的「按用户的系统配置目录」——这也是旧版本
  的存放位置,所以**老安装原样可用**。首次切到便携目录时,会把旧用户目录里的数据**复制**
  过去(只复制不删除、不覆盖已存在文件,作为兜底),升级用户不会丢失已保存的会话。
  **Portable mode: config moves to a `config/` folder next to the app (#141).** User data
  (`sessions.json`, the encryption key, `known_hosts`, `error.log`) is now stored, by
  preference, in a **`config/` folder beside the executable**, so the whole app can travel
  on a USB stick and stops cluttering the user profile (`%APPDATA%`). When the app is
  installed somewhere read-only (Program Files / `/usr`), it falls back to the per-user OS
  config dir — the same place older versions used, so **existing installs keep working
  untouched**. On the first launch that lands on the portable dir, data from the legacy
  per-user dir is **copied** over (copy-not-move, never overwriting, as a safety net) so
  upgrading users don't lose saved sessions.

- **终端内查找:Ctrl+F 唤出查找栏。** 在会话里按 Ctrl+F 即可弹出顶部查找栏(与右键菜单
  → 查找一致),输入即时高亮所有匹配,Esc 关闭;已在「设置 → 快捷键」中登记。
  **Find in terminal: Ctrl+F opens the find bar.** Press Ctrl+F in a session to bring up
  the find bar (same as right-click → Find); matches highlight as you type and Esc closes
  it. Now listed under Settings → Shortcuts.

- **面板可拖动吸附停靠(资源面板 + SFTP)。** 资源面板和 SFTP 面板现在都能拖到四条边
  (上/下/左/右):拖动面板手柄时,四条边浮现高亮放置区,松手即吸附到那条边。两个面板都
  可拖动调节大小;折叠后会缩成停靠边缘的一个小展开按钮(彻底隐藏面板)。**自适应:** 资源
  面板横向(上/下)停靠时,内部小组件自动改为横排;SFTP 竖向(左/右、窄)停靠时隐藏目录树,
  并随宽度**渐进隐藏「大小→时间」列**(名称快被挤成「…」时才让位),横向(上/下、宽)停靠
  则恒显示全部列。SFTP 工具栏左侧新增专用拖动手柄,密集控件下也能稳稳拖动。
  **Drag-to-dock panels (resource panel + SFTP).** Both the resource panel and the SFTP
  panel can now be dragged to any edge (top / bottom / left / right): dragging the
  panel's handle shows highlighted drop zones on all four edges, and releasing snaps it
  there. Both panels are drag-resizable and collapse to a small expand button on their
  docked edge (fully hiding the panel). **Responsive:** the resource panel lays its
  widgets out in a row when docked horizontally; the SFTP panel hides its directory tree
  when docked vertically (narrow) and progressively drops the **Size → Modified** columns
  as it narrows (only once the Name would elide to “…”), while a horizontal (wide) dock
  always shows every column. A dedicated drag grip was added to the SFTP toolbar so the
  panel is grabbable even though its toolbar is full of controls.

- **布局持久化。** 两个面板的停靠边与宽/高,以及父窗口大小,都会在退出时保存、下次启动
  恢复——可以保留你喜欢的窗口尺寸和面板布局。
  **Layout persistence.** Each panel's docked edge and size, plus the window size, are
  saved on exit and restored on the next launch — so your preferred window size and
  panel arrangement stick.

### Changed / 优化

- **历史命令的搜索框移到下拉框底部 (#131)。** 命令历史下拉向上展开,搜索框原先在顶部、
  位置随历史条数上下浮动、不好找;现在固定在下拉框**底部**(紧挨命令输入框),列表在其上方
  填充并可滚动——位置稳定、一眼可见,和 FinalShell 一致。
  **History search box moved to the bottom of the dropdown (#131).** The command-history
  dropdown opens upward; the search box used to sit at the top, drifting up and down with
  the number of entries and hard to find. It's now pinned to the **bottom** of the
  dropdown (right above the command input), with the scrollable list filling the space
  above it — a fixed, immediately visible spot, matching FinalShell.

- **SFTP 折叠按钮与资源面板统一,并保持在右侧。** 两个面板现在共用同一个展开按钮组件;
  SFTP 的控件本就在右侧,折叠后的展开按钮也随之停在右下/右上,不再突兀地跳到左边。
  **SFTP collapse button unified with the resource panel, kept on the right.** Both panels
  now share one expand-button component; since SFTP's controls live on the right, its
  collapsed expand button stays at the bottom-/top-right instead of jumping to the left.

### Fixed / 修复

- **含中文的行复制/查找列错位 (#132)。** 终端纯文本按「一字一字符」存储,而中文(CJK)字
  在网格上占两列;复制时把选区列号当作字符下标,导致丢失的字符数恰好等于选区前面的中文
  字数(如选「1pctl update password」实际只复制到「e password」)。现引入 unicode-width
  做「字符↔网格列」换算:复制所见即所得,在宽字形第二格起选也会整字纳入;查找高亮框(同源
  问题)改按网格列绘制,中文行之后也能精确罩住文字。
  **Copy & find column drift on lines with CJK glyphs (#132).** The terminal's plain text
  stores one char per glyph, but a wide (CJK) glyph spans two grid cells; copy treated a
  selection's column as a char index, dropping as many characters as there were wide glyphs
  before the selection (selecting “1pctl update password” yielded only “e password”). A
  char-to-column conversion (via unicode-width) makes copy WYSIWYG — anchoring on the
  second cell of a wide glyph still grabs the whole glyph — and find highlights (same root
  cause) now sit on grid columns so they line up after CJK.

- **macOS 欢迎页布局错位。** 欢迎页的标题、副标题、快速连接卡片在 macOS 上被拉开(标题与
  副标题间出现大空隙)。现在 Welcome 显式填满内容区、头部固定在顶部按自然高度排列,卡片填满
  其余空间。
  **macOS welcome-page layout spread apart.** The title, tagline and quick-connect card
  were spaced out on macOS (a large gap between the title and tagline). The Welcome view
  now explicitly fills the content area and the header is pinned to the top at its
  natural height, with the card filling the rest.

## [0.4.13] - 2026-06-21

### Fixed / 修复

- **堡垒机(JumpServer 等)密码登录“认证失败” (#86)。** 这类堡垒机默认只放行
  `keyboard-interactive` 认证、关闭 `password` 方法,旧版只尝试 `password`,因此直接
  “认证失败”——Xshell/MobaXterm/WindTerm 能登正是因为会自动回退。现在密码认证失败后会
  断开并重连一条全新连接,改用 `keyboard-interactive` 以密码应答服务器提示。注意:russh
  在一次失败的认证后无法在同一句柄上切换认证方法(会卡死),因此回退必须重连。已在真实的
  keyboard-interactive-only sshd 上验证登录成功。
  **Password login through bastions (JumpServer etc.) failed with “authentication
  failed” (#86).** Such bastions disable the `password` SSH method and only accept
  `keyboard-interactive`; the old code only tried `password`, so it failed outright —
  other clients get in because they fall back automatically. Now, on password-auth
  failure we disconnect and reconnect on a fresh handle, then authenticate via
  `keyboard-interactive`, answering each prompt with the password. (russh hangs if a
  second auth method is attempted on a handle whose first attempt already failed, so a
  reconnect is required.) Verified against a real keyboard-interactive-only sshd.

### Changed / 优化

- **设置·界面简约重做。** 右侧从竖排改为「分区 + 标签左·控件右」的紧凑布局(iOS 风
  开关、`[− 值 +]` 步进器、固定字号不随界面缩放放大,解决“字体过大”观感);仍为内嵌
  模态浮层,打开时遮罩吞鼠标 + 抢焦点吞键盘,禁止对主窗口的一切输入,卡片只能在窗口内拖动。
  **Redesigned Interface settings.** The right pane moves from stacked fields to a
  compact “section + label-left · control-right” layout (iOS-style switches,
  `[− value +]` steppers, fixed typography that ignores UI scale — fixing the
  “fonts too big” feel). Still an embedded modal overlay that blocks all input while
  open (veil swallows mouse, focus scope swallows keys); the card only drags within
  the window.

- **初始窗口放大到 1440×900。** 从 1200×760 提升到更舒适的默认尺寸,对齐同类客户端。
  **Larger default window, 1440×900.** Up from 1200×760, matching comparable clients.

- **Quieter startup logs.** Silenced fontdb's harmless "malformed font" warning for
  system fonts it can't parse but skips anyway (e.g. Windows' `mstmc.ttf`), and
  demoted the routine UI-font-selection line to `debug` — only an actual font-load
  failure still warns. `error.log` stays clean.
  **更安静的启动日志。** 屏蔽 fontdb 对无法解析(但会自动跳过)的系统字体发出的
  「malformed font」无害告警(如 Windows 的 `mstmc.ttf`),并把常规的界面字体选择日志
  降为 `debug`——只有真正的字体加载失败才会告警。`error.log` 保持干净。

### Added / 新增

- **侧栏可拖动调宽。** 在资源面板与主区之间加了可拖动分隔条,宽度可在 160–520px 间
  调节并持久化到配置(重启保留);折叠侧栏时分隔条自动隐藏,拖动期间禁用折叠动画以跟手。
  **Drag-resize the sidebar.** A draggable splitter sits between the resource panel and
  the main area; the width is adjustable within 160–520px and persisted to config
  (survives restart). The splitter hides when the sidebar is collapsed, and the
  collapse animation is disabled while dragging for 1:1 tracking.

- **进程监视独立窗口。** 进程监视从内嵌浮层提升为真正的独立 OS 窗口,可拖出主窗口、
  拖到第二块屏幕;无边框自绘标题栏 + 右下角缩放手柄,与主窗口实时共享同一份进程数据。
  **Detachable process-monitor window.** The process monitor is now a real top-level OS
  window that can be dragged outside the main window or onto a second monitor, with a
  frameless custom titlebar and a bottom-right resize grip; it shares one live process
  model with the main window.

- **Group quick commands, collapsible (#55).** Quick commands now take an optional
  group/folder name. Leaving it empty drops the command into the implicit
  "default" group. In the command-bar popup each group shows a header that can be
  clicked to collapse/expand it — same behaviour as the welcome page's quick-connect
  session groups. The manage dialog gained a "Group (optional)" field and shows the
  grouping.
  **快捷命令支持分组、可收起 (#55)。** 快捷命令新增可选的分组名,留空则归入隐式的
  「default」分组。命令栏弹窗里每个分组带标题,点击即可收起/展开——和欢迎页快速连接的
  会话分组体验一致。管理对话框新增「分组（可选）」输入框并按分组展示。

- **Full quick-command management, mirroring the session panel (#55).** Right-click
  a command — in the command-bar popup or the manage dialog — for Edit / Duplicate /
  Delete / Move to group, and right-click a group header for Rename / Delete (empty) /
  New group; the manage dialog also has a "+ New group" button. Same right-click
  model as the welcome page's quick-connect sessions. Groups start **collapsed** by
  default, and empty groups persist so you can pre-create folders.
  **快捷命令完整管理,对齐会话面板 (#55)。** 在命令栏弹窗或管理对话框里右键命令(编辑、
  复制、删除、移动到分组),右键分组标题(重命名、删除空分组、新建分组),管理对话框另有
  「+ 新建分组」按钮——与欢迎页快速连接会话的右键体验一致。分组**默认收起**,空分组会被
  保留以便预先建好文件夹。

## [0.4.12] - 2026-06-20

### Fixed / 修复

- **macOS 26 blank text — switch the default CJK UI font to one femtovg can render
  (#129, #108).** Root cause finally pinned: on some macOS 26 machines femtovg
  cannot rasterize the *modern* system CJK fonts (PingFang SC, Hiragino) — fontdb
  finds them but every glyph comes out blank — while the older Heiti/STHeiti/Songti
  faces render perfectly (verified per-font on an M2 / macOS 26). It was never the
  renderer (0.4.11's femtovg revert alone didn't help) nor font *loading* (fontdb
  loaded 900+ faces). The UI now prefers the reliably-rendering "Heiti SC" (a clean
  sans-serif that ships on every macOS), with STHeiti/Songti as further fallbacks
  and the embedded "Meatshell Mono" as a last resort so the window is never blank.
  A `MEATSHELL_UI_FONT="<family>"` env var can force any family without a rebuild.
  **修复 macOS 26 文字全白——默认中文界面字体改用 femtovg 能渲染的字体 (#129, #108)。**
  根因最终定位:部分 macOS 26 机器上 femtovg 无法栅格化*新版*系统中文字体(PingFang
  SC、Hiragino)——fontdb 能找到它们,但每个字形都画成空白;而老字体
  Heiti/STHeiti/Songti 渲染完全正常(已在 M2 / macOS 26 上逐字体实测)。既不是渲染器
  (0.4.11 单独退回 femtovg 没用),也不是字体*加载*(fontdb 加载了 900+ 个 face)。
  界面现在优先用稳定渲染的「Heiti SC」(所有 macOS 自带的干净黑体),STHeiti/Songti
  作为后备,内置「Meatshell Mono」兜底,确保窗口永不全白。可用环境变量
  `MEATSHELL_UI_FONT="<字体名>"` 免重编强制指定任意字体。

## [0.4.11] - 2026-06-20

### Fixed / 修复

- **macOS text-invisible regression — renderer no longer force-switched (#129, #108).**
  0.4.10 force-set the Skia renderer on macOS to work around femtovg failing to
  render text on macOS 26 (#108). That shipped unverified and broke a *different*
  set of Macs (Apple Silicon, macOS 26.5): Skia could not resolve the "PingFang SC"
  UI font, so all text vanished there instead (icons survived because they use an
  embedded font). The default now stays femtovg (known-good for the majority);
  Skia is still compiled in on macOS and can be opted into at launch with
  `SLINT_BACKEND=winit-skia` for machines where femtovg fails.
  **修复 macOS 文本全部消失的回退问题——不再强制切换渲染器 (#129, #108)。** 0.4.10 为
  绕过 macOS 26 上 femtovg 取字失败(#108),在 macOS 强制改用 Skia 渲染器;该改动
  未经真机验证就发布,反而弄坏了另一批 Mac(Apple Silicon / macOS 26.5):Skia 无法
  解析「PingFang SC」界面字体,导致这些机器上文字全部消失(图标因使用内嵌字体而正常)。
  现默认改回 femtovg(对绝大多数机器正常);macOS 仍编译 Skia,femtovg 失效的机器可在
  启动时用 `SLINT_BACKEND=winit-skia` 手动启用。

### Added / 新增

- **Cancel an in-progress upload, with remote cleanup (#100).** Uploads can now be
  cancelled like downloads; cancelling removes the half-written file on the remote
  so no partial junk is left behind.
  **上传也支持取消并清理远端半成品 (#100)。** 上传可像下载一样取消;取消会删除远端已
  写入的半成品文件,服务端不留垃圾。

- **Sponsor / donation link in the README.** Added a WeChat sponsor QR for anyone
  who'd like to support development.
  **README 增加赞助/捐赠入口。** 加入微信赞助二维码,欢迎支持项目开发。

### Changed / 优化

- **Silenced ICU4X segmentation-data log noise.** Suppressed the spurious ICU4X
  data-error warnings so they no longer clutter the log / error.log.
  **屏蔽 ICU4X 段落数据噪音日志。** 抑制无意义的 ICU4X data-error 警告,不再污染日志
  与 error.log。

## [0.4.10] - 2026-06-19

### Added / 新增

- **SFTP multi-select with one-archive download (#100).** Check multiple files in
  the SFTP panel and download them together: the selection is packed into a single
  `tar` on the remote (named after the first item, e.g. `11等文件.tar`), pulled in
  one transfer, then the temp is removed. Any download action (right-click, row,
  toolbar) packs the whole checked set when 2+ are checked; a single selection
  downloads as a plain file. Batch delete is also supported, and an empty folder
  is reported instead of creating an empty local directory.
  **SFTP 文件多选 + 打包下载 (#100)。** 在 SFTP 面板勾选多个文件即可一起下载:选中
  项在远端打包成单个 `tar`(以第一个文件命名,如 `11等文件.tar`),一次性下载后删除
  临时包。勾选 ≥2 项时,任意下载动作(右键/行内/工具栏)都打包整组;单选则按普通
  文件下载。同时支持批量删除;下载空文件夹会给出提示而非创建空目录。

- **Cancel an in-progress transfer (#100).** Each transfer row shows a cancel
  button while active or preparing; cancelling removes the partial local file and,
  for archive downloads, the remote temp archive — no junk left on either side.
  **可取消进行中的传输 (#100)。** 传输记录每行在下载中/准备中时显示取消按钮;取消会
  删除本地半成品文件,打包下载还会删除远端临时包,本地与服务端都不留垃圾。

- **Name port-forward rules (#100).** Port-forward rules can be given an optional
  name so they're easy to tell apart in the list.
  **端口转发规则可命名 (#100)。** 转发规则可设置可选名称,便于在列表中区分。

- **Global UI scale setting (#100 #117 #118).** A scale control in Interface
  settings zooms the whole UI (fonts, spacing, radii) from 80% to 200%.
  **界面整体缩放设置 (#100 #117 #118)。** 界面设置新增缩放控件,可将整个界面(字体、
  间距、圆角)从 80% 到 200% 缩放。

### Changed / 优化

- **Much faster downloads (#100).** Downloads now use a dedicated, pipelined SFTP
  channel that keeps many READ requests in flight at once (like uploads already
  did), hiding round-trip latency — large files and archive bundles download
  noticeably faster.
  **下载大幅提速 (#100)。** 下载改用专用、流水线化的 SFTP 通道,多个读请求并发在途
  (与上传一致),掩盖往返延迟 —— 大文件和打包包下载明显更快。

- **Switch directories during transfers.** SFTP transfers run on their own task,
  so listing and changing directories stays responsive while files move.
  **传输时仍可切换目录。** SFTP 传输在独立任务上运行,文件传输期间列目录、切换目录
  依然流畅。

### Fixed / 修复

- **macOS 26 (Tahoe): all UI text invisible (#108).** The default femtovg renderer
  failed CoreText font lookup on macOS 26, blanking every glyph including the
  embedded mono font. macOS now uses the Skia renderer (Windows/Linux unchanged).
  **macOS 26 (Tahoe) 界面文本全部消失 (#108)。** 默认 femtovg 渲染器在 macOS 26 上
  取字失败,所有文字(含内嵌等宽字体)消失。macOS 现改用 Skia 渲染器(Windows/Linux
  不变)。

- **Welcome session list now scrolls (#116).** When there are more sessions than
  fit, the welcome screen's session list scrolls instead of clipping.
  **欢迎页会话列表可滚动 (#116)。** 会话过多时,欢迎页的会话列表可滚动,不再被裁切。

## [0.4.9] - 2026-06-19

### Added / 新增

- **Searchable command-history dropdown (#101).** The command-history list is now
  filterable — type in the search box to narrow entries instantly, then click or
  press Enter to run the match.
  **命令历史下拉支持搜索 (#101)。** 历史列表新增搜索框,输入关键字即可实时过滤,
  点击或回车直接执行匹配项。

- **Readline keys in the command box + shortcuts reference (#103).** The command
  box now honours common readline bindings (Ctrl+A/E/K/U/W, Alt+B/F/D/Backspace,
  etc.) for fast inline editing; a keyboard-shortcuts reference panel is also
  added so users can discover available bindings at a glance.
  **命令输入框支持 Readline 快捷键 + 快捷键参考 (#103)。** 命令框现在支持常见
  readline 绑定(Ctrl+A/E/K/U/W、Alt+B/F/D/Backspace 等)进行快速行内编辑;
  另加快捷键参考面板,方便用户一览可用组合键。

- **Scroll arrows when tabs overflow (#122).** When open tabs exceed the tab bar
  width, left/right arrow buttons appear so users can scroll through the hidden
  tabs instead of losing access to them.
  **标签溢出时显示滚动箭头 (#122)。** 当打开的标签超出标签栏宽度时,左右箭头
  按钮出现,可滚动查看被遮挡的标签。

- **Slim scrollbar for the terminal output area (#103).** The terminal's vertical
  scrollbar is now a thin, auto-hiding overlay that doesn't eat into the column
  count, giving more screen real estate to the actual output.
  **终端输出区窄滚动条 (#103)。** 终端纵向滚动条改为细窄的自动隐藏覆盖层,
  不再占用列数,把更多屏幕空间留给实际输出。

### Fixed / 修复

- **Preserve the MOTD/banner when hiding the injected setup line (#98).** The
  previous approach stripped too aggressively and could swallow the server's
  MOTD/banner that arrives before the shell prompt; the matcher now only discards
  the single injected line, leaving the banner intact.
  **隐藏注入设置行时保留 MOTD/横幅 (#98)。** 之前的做法剥离过度,会把 shell 提示符
  之前到达的服务器 MOTD/横幅一并吞掉;现在匹配器仅丢弃注入的那一行,横幅原样保留。

- **Reserve space for toolbar icons + scroll overflowing tabs (#122).** The tab
  bar now leaves a right margin so the last tab's close button isn't hidden
  behind the toolbar icons; tabs that still overflow are scrollable.
  **为工具栏图标预留空间 + 溢出标签可滚动 (#122)。** 标签栏右侧留出余量,
  最后一个标签的关闭按钮不再被工具栏图标遮挡;仍然溢出的标签可滚动查看。

## [0.4.8] - 2026-06-18

### Added / 新增

- **Immersive frameless title bar.** On Windows/Linux the app draws its own
  themed title bar (app icon + name, minimize/maximize/close, draggable to move,
  double-click to maximize, edge/corner resize) instead of the OS chrome — so the
  top follows the light/dark theme instead of staying a mismatched native bar.
  macOS keeps its native decorations. (#119)
  **沉浸式无边框标题栏。** Windows/Linux 下自绘主题色标题栏(应用图标+名称、
  最小化/最大化/关闭、拖动移动、双击最大化、边角缩放),不再使用系统标题栏,顶部
  跟随明暗主题;macOS 保留原生标题栏。

### Fixed / 修复

- **htop/btop box-drawing and braille no longer render as tofu** on machines
  without Cascadia Mono installed (e.g. Win11 Home). The embedded font is now a
  uniquely-named family ("Meatshell Mono") so the OS can't substitute a
  glyph-poor fallback for it. (#114)
  **htop/btop 的线框和盲文字符不再显示为方块**(在未安装 Cascadia Mono 的机器上,
  如 Win11 家庭版)。内嵌字体改用独一无二的族名「Meatshell Mono」,系统无法再用
  缺字形的字体顶替它。
- **The injected setup line no longer leaks to the terminal on connect**, even
  when it wraps across the terminal width. Output is buffered until the hook's
  OSC sequence arrives, then everything up to it is discarded. (#98)
  **连接后不再出现注入的设置命令**,即使它按终端宽度换行也能正确隐藏。
- **Smooth scrollback across the live/scrolled boundary.** After shrinking then
  restoring the terminal (e.g. dragging the SFTP panel over it and back),
  scrolling back through history no longer jumps near the bottom. (#119)
  **回滚历史在实时/滚动边界处平滑。** 把 SFTP 面板拉上来盖住终端再放下后,往回翻
  历史时接近底部不再跳。
- **Fast drag-selection in the terminal works again.** A quick drag is no longer
  stolen by the Flickable, so selecting text by dragging fast still selects. (#119)
  **终端里快速拖动选择恢复正常。** 快速拖动不再被滚动容器抢走,快速拖选也能选中。
- **The Interface dialog's close button can't be dragged off-screen.** Its drag
  is clamped inside the window, so the modal dialog can no longer become
  unclosable. (#119)
  **「界面」设置对话框的关闭按钮不会被拖出屏幕。** 拖动被限制在窗口内,模态对话框
  不会再变得无法关闭。

## [0.4.7] - 2026-06-16

### Added / 新增

- **Host-key verification with a first-connect confirmation dialog.** On first
  contact a dialog shows the host, key type and SHA256 fingerprint; the key is
  remembered (a known_hosts file beside sessions.json) only after you trust it.
  A later key that differs is flagged as a possible MITM and needs re-confirming.
  Replaces the previous "accept any key" behaviour. (#109)
  **主机密钥校验 + 首次连接确认弹窗。** 首次连接会弹窗显示主机、密钥类型和 SHA256
  指纹,确认信任后才记住(known_hosts 文件,与 sessions.json 同目录);之后密钥若
  变化会作为疑似中间人攻击提示并要求重新确认。取代了原先「接受任意密钥」的行为。
- **Quick-connect login, Xshell-style.** New SSH/Telnet sessions now require a
  host. The username no longer defaults to `root`; if a session is missing its
  username and/or (password-auth) password, you're prompted for them on connect,
  with an optional "remember". Auto-naming uses `user@host`, or just the host
  when no username is given. (#110)
  **类 Xshell 的快速连接登录。** 新建 SSH/Telnet 会话需填主机;用户名不再默认
  `root`;会话缺用户名 和/或(密码认证)密码时,连接时弹窗补充,可勾选「记住」。
  自动命名用 `user@host`,无用户名时仅用主机名。
- **Commands typed in the terminal now join the command history.** Captured via
  the shell integration hook (bash/zsh), so the command box and ↑/↓ recall
  include what you ran in the terminal — passwords typed at prompts are never
  captured. (#113)
  **终端里直接敲的命令现在也进命令历史。** 通过 shell 集成钩子(bash/zsh)捕获,
  命令栏和 ↑/↓ 回溯都会包含;在提示符处输入的密码不会被捕获。

### Changed / 变更

- **Command history is de-duplicated, most-recent last.** Re-running a command
  moves it to the end instead of leaving duplicates; existing history is cleaned
  up on load. (#113)
  **命令历史全局去重,最近使用排在最后。** 重复执行只会把命令移到末尾而不再留重复
  项;已有历史在加载时清理一次。

### Fixed / 修复

- **The injected prompt-setup line no longer leaks to the terminal on connect.**
  When the echoed setup line was split across packets the matcher missed it,
  showing `test -z "$FISH_VERSION" && eval '…'`; output is now buffered until the
  line is complete so it's reliably stripped however it's chunked. (#98)
  **连接后不再出现注入的设置命令。** 该回显行被分包拆开时旧逻辑匹配不到,会显示
  `test -z "$FISH_VERSION" && eval '…'`;现在缓冲到该行完整再剥离,无论如何分块都能隐藏。
- **ZMODEM `sz a b c` now receives every file**, not just the first — ZEOF ends a
  file, not the session. (#109)
  **ZMODEM `sz a b c` 现在会接收每个文件**,而不只是第一个(ZEOF 表示单个文件结束,
  而非整个会话结束)。
- **A denied directory listing is handled gracefully.** Instead of spinning
  forever on a permission error, the panel stops loading and shows a clear
  "permission denied" message while keeping the current view. (#112)
  **目录无权限时优雅处理。** 不再卡在加载转圈,面板会停止加载并明确提示「权限不足」,
  同时保留当前视图。
- **IPv6 bind addresses are bracketed** for `-L`/`-D` port forwards
  (`[::1]:8080`). (#109/#105)
  **端口转发的 IPv6 绑定地址加方括号**(`[::1]:8080`),`-L`/`-D` 现在可用。

## [0.4.6] - 2026-06-14

### Fixed / 修复

- **Session-sync upload now works for drag-and-drop too.** Dropping a file onto
  the SFTP panel used a separate code path that skipped the session-sync mirror;
  now both the upload button and drag-and-drop mirror the file to every other
  online session, each into its own current SFTP directory. (Removed the
  temporary upload diagnostics added in 0.4.5.)
  **会话同步上传现在对「拖拽」也生效。** 拖文件到 SFTP 面板走的是另一条代码路径,
  之前漏掉了会话同步;现在上传按钮和拖拽都会把文件同步到其他在线会话(各进各自
  当前目录)。(移除了 0.4.5 加的临时上传诊断日志。)

## [0.4.5] - 2026-06-14

### Fixed / 修复

- **Session-sync upload now targets each session's own current directory.**
  Uploading from one session no longer reuses that session's path for the others
  (which failed when paths differed, e.g. /home/jeff vs /home/root); each session
  receives the file in its own current SFTP directory. (Includes temporary
  diagnostics to nail down a remaining report.)
  **会话同步上传改为各会话用自己的当前目录。** 从某会话上传不再把它的路径套用到
  其他会话(路径不同就会失败,如 /home/jeff 与 /home/root);每个会话都收到文件到
  它自己当前的 SFTP 目录。(含临时诊断日志以定位残留问题。)

## [0.4.4] - 2026-06-14

### Added / 新增

- **Session sync / broadcast input.** A new ⟳ toggle in the top-right bar
  mirrors keystrokes typed in any terminal to every online session
  (Xshell-style). Off by default, runtime-only. Settings → Session sync also
  adds "Sync file uploads during session sync": an upload is mirrored to the
  same path on each session (or that session's current SFTP dir if the path
  doesn't exist there).
  **会话同步 / 广播输入。** 右上角新增 ⟳ 开关,把任意终端里敲的键同步到所有在线
  会话(Xshell 风格);默认关闭、仅本次运行有效。设置 → 会话同步 还有「会话同步时
  文件上传同步」:上传会同步到各会话的相同路径(该路径不存在则用该会话当前 SFTP
  目录)。

- **Tooltips on the top-bar icons** (theme / download / settings / session sync).
  **右上角图标悬停提示**(切换主题 / 下载 / 设置 / 会话同步)。

### Fixed / 修复

- **Light-mode dialogs.** Inputs and buttons in the group / rename / quick-command
  dialogs no longer blend into the background under the light theme — Slint's
  std-widget palette now follows the app theme.
  **浅色模式对话框。** 分组 / 重命名 / 快捷命令等对话框里的输入框和按钮在浅色主题
  下不再与背景融为一体——std-widget 调色板现在跟随应用主题。

- **Empty session groups** now show a collapse chevron and can be expanded /
  collapsed, lining up with non-empty groups.
  **空会话分组** 现在也显示折叠箭头、可展开 / 收起,与非空分组对齐。

## [0.4.3] - 2026-06-14

### Fixed / 修复

- **Wide CJK glyphs are grid-aligned in the terminal.** With a Chinese path, the
  trailing `/` after `ll`, the cursor after `cd`, and the prompt `$` no longer
  overlap or drift away from the last CJK character — each wide character now
  occupies exactly its two terminal cells.
  **终端里的中文(宽字符)对齐到网格。** 中文路径下,`ll` 后目录名的 `/`、`cd`
  之后的光标、提示符 `$` 不再与中文末字重叠或拉开很远——每个宽字符现在正好
  占它的两个终端格。

## [0.4.1] - 2026-06-14

### Added / 新增

- **Run / copy / delete actions on command history (#96).** Each entry in the
  command-history dropdown now has run (▶), copy (⧉) and delete (🗑) buttons —
  run executes it immediately, copy puts it on the clipboard, delete removes it.
  **命令历史的运行 / 复制 / 删除 (#96)。** 历史下拉里每条记录新增 ▶ 运行、
  ⧉ 复制、🗑 删除按钮——运行即时执行,复制到剪贴板,删除移除该条。

- **Default-collapse settings for the sidebars (#78).** Settings → Interface →
  Sidebars adds two checkboxes to collapse the left resource panel and the bottom
  SFTP panel on startup — handy on low-spec jump hosts.
  **侧栏默认收起设置 (#78)。** 设置 → 界面 → 侧栏 新增两个复选框,可在启动时
  收起左侧资源面板和底部 SFTP 面板——适合低配跳板机。

## [0.4.0] - 2026-06-14

### Added / 新增

- **SSH port forwarding / tunnels (#56).** Per-session tunnels configured in the
  session dialog's Advanced section: local (-L), remote (-R) and dynamic
  (-D / SOCKS5). They auto-establish on connect and tear down on disconnect.
  **SSH 端口转发 / 隧道 (#56)。** 在会话对话框「高级」里按会话配置:本地 -L、
  远程 -R、动态 -D（SOCKS5）。连接时自动建立,断开时拆除。

- **Quick commands, command box & history (#55).** A command bar below the
  terminal: save named commands and click to run them, type into a command box
  (with an "all sessions" broadcast toggle), and recall history with ↑/↓.
  **快捷命令、命令输入框与历史 (#55)。** 终端下方的命令栏:保存命名命令点击即发、
  命令输入框（含「所有会话」群发开关）、↑/↓ 回溯历史。

- **Remote process monitor (#23).** The server-resource panel gains a "Processes"
  button that opens a read-only table (PID / user / CPU% / MEM% / command), sorted
  by CPU and refreshed live.
  **远端进程监控 (#23)。** 服务器资源面板新增「进程」按钮,打开只读进程表
  （PID / 用户 / CPU% / 内存% / 命令）,按 CPU 排序、实时刷新。

- **Encrypted private keys (#90).** Key auth now accepts a passphrase for
  encrypted private keys.
  **加密私钥 (#90)。** 私钥认证支持为加密私钥输入密码短语。

### Fixed / 修复

- **CJK rendering (#54).** Chinese (especially isolated punctuation like 、：（）)
  no longer renders as tofu in editable inputs or the terminal — editable fields
  and the window now use a CJK-capable font, and CJK terminal spans fall back
  correctly.
  **中文渲染 (#54)。** 输入框和终端里的中文（尤其「、：（）」这类孤立标点）不再
  显示为方块——可编辑控件与窗口改用支持 CJK 的字体,终端的 CJK 片段也正确回退。

- **SFTP cd-follow under zsh (#91).** The SFTP panel now follows `cd` under zsh
  (and other shells), not just bash — the cwd notification is registered via the
  shell's proper hook instead of bash's `PROMPT_COMMAND` only.
  **zsh 下 SFTP 跟随 cd (#91)。** SFTP 面板现在在 zsh（及其它 shell）下也能跟随
  `cd`,不再只支持 bash——按各 shell 正确的钩子注册 cwd 通知。

- **Compact, scrollable session dialog.** Proxy and port-forwarding settings are
  collapsed under an "Advanced" toggle, and the dialog scrolls instead of being
  clipped when it would exceed the window.
  **会话对话框更紧凑、可滚动。** 代理与端口转发收进「高级」折叠;对话框超出窗口
  时内部滚动而非被截断。

## [0.3.8] - 2026-06-12

### Added / 新增

- **Confirm before closing when there are active sessions (#88).** Double-clicking
  the title-bar icon (or X / Alt+F4) no longer silently drops live sessions — a
  confirm dialog appears; with no sessions the window closes as before.
  **有活动会话时关闭前先确认 (#88)。** 双击标题栏图标(或点 X / Alt+F4)不再静默
  断开正在进行的会话——会弹出确认框;没有会话时则照旧直接关闭。

- **"Always ask where to save" download option (#87).** Settings → Interface →
  Download adds a checkbox (default off); when on, every download prompts for the
  folder instead of using the preset.
  **「总是询问保存去何处」下载选项 (#87)。** 设置 → 界面 → 下载 新增复选框
  (默认关闭);勾选后每次下载都询问保存位置,而非直接用预设目录。

- **The transfers popup opens automatically when a download starts**, so progress
  is visible without opening it by hand.
  **下载开始时自动弹出传输面板**,无需手动打开即可看到进度。

- **Capped diagnostic log file (groundwork for #86).** Writes to
  `<config_dir>/error.log` at WARN and above — a single file capped at 5 MiB that
  auto-overwrites when full — so users can share what went wrong (e.g. a bastion
  disconnect reason) without setting RUST_LOG.
  **容量受限的诊断日志文件(为 #86 铺路)。** 写入 `<配置目录>/error.log`
  (WARN 及以上)——单文件、上限 5 MiB、满了自动覆盖——用户无需设置 RUST_LOG 即可
  把出错信息(如堡垒机断开原因)发来。

### Fixed / 修复

- **Settings checkboxes now persist visually after reopening the dialog (#87).**
  "Always ask where to save" and "SFTP follows cd" used a one-way binding, so
  reopening the settings dialog (without restarting) showed the stale state even
  though the value was saved; switched to a two-way binding.
  **设置里的复选框重新打开对话框后状态保持 (#87)。** 「总是询问保存去何处」和
  「SFTP 跟随 cd」原用单向绑定,不重启 app 时重开设置对话框会显示旧状态(尽管值
  已保存);改为双向绑定。

## [0.3.7] - 2026-06-12

### Added / 新增

- **Right-click anywhere in the SFTP file list (#84).** The list fills the panel
  height, so right-clicking the whitespace below the items works too; item
  actions grey out when nothing was hit, leaving new folder / new file / refresh.
  **SFTP 文件列表任意处可右键 (#84)。** 列表填满面板高度,条目下方空白也能右键;
  未点中条目时,条目相关操作置灰,仅保留 新建文件夹 / 新建文件 / 刷新。

- **Visual permissions dialog (#84).** Permissions opens a checkbox matrix
  (Owner/Group/Other × Read/Write/Execute) prefilled from the file's current
  mode, instead of typing an octal string.
  **可视化权限对话框 (#84)。** 「权限」打开勾选矩阵(所有者/组/其他 × 读取/写入/
  执行),按文件当前权限预填,不再手输八进制。

- **Open / Edit externally (#81).** New SFTP context-menu items hand the file to
  the OS default app (e.g. VS Code) for syntax highlighting / large files; edit
  mode watches the temp copy and re-uploads on change.
  **外部程序查看 / 编辑 (#81)。** SFTP 右键新增菜单项,把文件交给系统默认程序
  (如 VS Code)打开以获得语法高亮 / 处理大文件;编辑模式监听临时副本并自动重传。

- **Line numbers in the built-in editor (#81).**
  **内置编辑器加行号 (#81)。**

- **Upload a whole folder from the Upload button (#85).** The button now offers
  "Upload file" (multi-select) / "Upload folder".
  **上传按钮支持整个文件夹 (#85)。** 现在提供「上传文件」(可多选) /「上传文件夹」。

- **Linux ARM64 release build (#82)** and **AUR packaging scaffolding (#61).**
  **Linux ARM64 发布构建 (#82)** 与 **AUR 打包脚手架 (#61)。**

### Changed / 变更

- **Downloads default to the user's Downloads folder (#85)** instead of prompting
  every time; the settings button reads "Choose save path".
  **下载目录默认设为用户的「下载」文件夹 (#85)**,不再每次询问;设置按钮文案改为
  「选择保存路径」。

### Fixed / 修复

- **No more error under fish (#71).** The OSC 7 prompt injection is guarded with
  `test -z "$FISH_VERSION"`, so it's a no-op under fish (which emits OSC 7 on its
  own, keeping cd-follow working) and unchanged under bash/zsh/sh.
  **fish 下不再报错 (#71)。** OSC 7 提示符注入加了 `test -z "$FISH_VERSION"` 守卫,
  在 fish 下为空操作(fish 自带 OSC 7,cd 跟随照常),bash/zsh/sh 行为不变。

## [0.3.5] - 2026-06-12
- 我和claude都快冒烟了，不想写，让我摆烂一会吧。Claude and I are both about to explode with frustration. We don't want to write anymore. Let me just laze around for a while.

## [0.3.3] - 2026-06-11

### Added / 新增

- **In-app new-version notification (#48).** On startup a background thread
  checks the GitHub releases API; if a newer version exists, a dismissible
  top-centre banner offers a Download button (opens the release page). Purely
  informational — the app keeps working on the current version, never forced.
  **应用内新版本通知 (#48)。** 启动时后台线程查询 GitHub releases API,若有更
  新版本则在顶部居中显示一个可关闭的横幅,带"下载"按钮(打开 release 页)。纯
  提示性质——应用照常在当前版本运行,绝不强制更新。

- **Editable SFTP path bar with copy & paste-to-jump (#54).** The path bar is
  now an input: type or paste a path and press Enter to jump there, plus a copy
  button and a paste-and-jump button.
  **可编辑的 SFTP 路径栏,支持复制和粘贴跳转 (#54)。** 路径栏现在是输入框:输入
  或粘贴路径后回车即跳转,另有复制按钮和粘贴跳转按钮。

### Fixed / 修复

- **SFTP panel no longer gets stuck "loading" after manual navigation (#59).**
  The panel only follows a real cd now (cwd actually changed), not the OSC 7 that
  every prompt re-emits — so manual browsing isn't overridden and a later cd
  reloads correctly instead of hanging.
  **SFTP 面板手动导航后不再卡"加载中" (#59)。** 面板现在只跟随真正的 cd(cwd 确
  实变化),而非每个命令提示符都重发的 OSC 7——手动浏览不被覆盖,之后的 cd 也能
  正确重新加载而非卡住。

- **SFTP path bar renders Chinese instead of tofu (#54).** The embedded Cascadia
  Mono has no CJK glyphs and native TextInput doesn't glyph-fallback; editable
  inputs now use a CJK-capable system font.
  **SFTP 路径栏正常显示中文,不再是豆腐块 (#54)。** 嵌入的 Cascadia Mono 没有
  CJK 字形,而原生 TextInput 不做字形回退;可编辑输入现改用含 CJK 的系统字体。

## [0.3.2] - 2026-06-11

### Added / 新增

- **MSI installer for Windows (best-effort).** Built by cargo-wix with a
  WixUI_InstallDir wizard, so you can change the install location during setup.
  **Windows MSI 安装包(尽力而为)。** 由 cargo-wix 构建,带 WixUI_InstallDir
  向导,安装时可更改安装位置。

- **Explicit session folders (#41).** Groups are now first-class: create / rename
  / delete them, keep empty folders, and right-click a group header to manage it.
  Right-click a session to "move to" any group (incl. empty ones).
  **显式会话文件夹 (#41)。** 分组成为一等公民:可新建 / 重命名 / 删除,可保留空
  文件夹,右键分组标题进行管理;右键会话可"移动到"任意分组(含空文件夹)。

### Changed / 变更

- **Interface settings dialog** is now draggable (by its title bar), truly modal
  (background click no longer closes it), and its font controls no longer span
  the full pane.
  **「界面」设置对话框**现在可拖动(拖标题栏)、真模态(点背景不再关闭),字体控件
  也不再占满整个面板。

- **Session right-click menu reordered:** Edit / Duplicate / Delete above the
  divider, the "move to group" list below it with a header hint.
  **会话右键菜单重排:** 编辑 / 复制副本 / 删除在分割线上方,"移动到分组"列表带
  提示在下方。

### Fixed / 修复

- **Wide (CJK) characters no longer misalign the cursor (#60).** A wide glyph's
  blank continuation cell was being filled with a space, pushing the line and
  cursor one cell right per character; it now emits nothing.
  **宽(CJK)字符不再导致光标错位 (#60)。** 宽字形的空白延续格此前被补了空格,
  每个字符把行和光标右推一格;现在延续格不输出任何内容。

- **Download & settings popups close on click-outside.** A full-window backdrop
  under each popup closes it when you click outside.
  **下载/设置弹窗点击外部即关闭。** 每个弹窗下方铺一层全窗背景,点击外部即关闭。

- **Disk tooltip clears when the pointer leaves the panel**, and the OSC 7
  shell-integration command no longer leaves an extra blank prompt on connect.
  **磁盘 tooltip 在指针离开面板时消失**,OSC 7 shell 集成命令也不再在连接时留下
  多余的空提示符。

## [0.3.1] - 2026-06-10

### Security / 安全

- **Restrict sessions.json to owner-only on Unix (#34).** The config file holds
  (encrypted) credentials, so it is now written with mode 0600 — like
  secret.key — and other local accounts can't read it. Windows %APPDATA% is
  already owner-restricted by default ACLs.
  **将 sessions.json 限制为仅属主可读(Unix)(#34)。** 配置文件含(加密的)凭据,
  现在以 0600 权限写入(与 secret.key 一致),其它本地账户无法读取。Windows 的
  %APPDATA% 默认 ACL 已限制为属主。

### Build / 构建

- **Build macos-x86_64 by cross-compiling on Apple Silicon runners.** The
  dedicated Intel (macos-13) runners queue for ages and often time out, so the
  x86_64 Mac binary is now cross-compiled on a plentiful macos-14 runner.
  **在 Apple Silicon runner 上交叉编译 macos-x86_64。** 专用 Intel(macos-13)
  runner 排队极久且常超时,x86_64 Mac 二进制改为在充足的 macos-14 runner 上
  交叉编译。

## [0.3.0] - 2026-06-10

### Added / 新增

- **Interface settings — terminal font & size.** The gear menu's new "Interface"
  item opens a modal dialog (27% nav / 73% content) whose Font page lets you pick
  from the system's installed monospace fonts and set the size (8–32 px) with a
  live preview. Both apply immediately (cell size / cols / rows re-derive) and
  persist.
  **「界面」设置 —— 终端字体与字号。** 齿轮菜单新增「界面」项,打开模态对话框
  (27% 导航 / 73% 内容),「字体」页可从系统已安装的等宽字体中选择并设置字号
  (8–32 px),带实时预览。两者即时生效(cell 尺寸 / 列 / 行重新推导)并持久化。

- **Session folders / groups (#41).** Each session can belong to an optional
  group; Quick Connect shows folder headings (sorted; ungrouped under "default")
  that collapse when clicked. Right-click a session to move it to another group
  or duplicate it; right-click a group header to create a new group.
  **会话文件夹 / 分组 (#41)。** 每个会话可归入可选分组;「快速连接」按分组显示
  文件夹标题(排序;未分组归入「default」),点击标题可折叠。右键会话可移动到其它
  分组或复制副本;右键分组标题可新建分组。

- **Recursive SFTP folder transfer (#50).** Upload, download and delete whole
  directory trees: drag a folder onto the panel to upload, right-click a folder
  to download, and delete now removes non-empty directories too.
  **SFTP 文件夹递归传输 (#50)。** 可上传、下载、删除整个目录树:把文件夹拖到面板
  上传,右键文件夹下载,删除现在也能删非空目录。

- **Collapsible panels (#41).** Both the left sidebar and the SFTP panel can be
  minimized to reclaim screen space.
  **可折叠面板 (#41)。** 左侧栏与 SFTP 面板都可最小化以腾出屏幕空间。

- **Export / import connections (#46).** New "Export connections" / "Import
  connections" in the settings menu to migrate sessions between machines. The
  exported JSON keeps host/user/port in plaintext and obfuscates only the
  password with a built-in key, so it opens on any machine; key-auth sessions
  export the key path. Imports skip duplicates (host+user+port+kind).
  **导出 / 导入连接 (#46)。** 设置菜单新增「导出连接」「导入连接」,用于在多台
  机器间迁移会话。导出的 JSON 中 host/user/port 为明文,仅密码用内置 key 混淆,
  因此在任意机器都能打开;密钥认证的会话导出私钥路径。导入会跳过重复
  (host+user+port+kind)。

- **Pick SOCKS5 or HTTP proxy type in the session dialog (#46).** The proxy
  field is now a None / SOCKS5 / HTTP selector plus a `host:port` input. HTTP
  CONNECT was already supported by the backend but wasn't selectable in the UI.
  The stored proxy URL format is unchanged.
  **会话对话框选择 SOCKS5 或 HTTP 代理类型 (#46)。** 代理项改为 不使用 / SOCKS5 /
  HTTP 选择器加 `host:port` 输入框。HTTP CONNECT 后端早已支持,只是 UI 无法选择。
  存储的代理 URL 格式不变。

- **Confirmation prompt before deleting a remote file (#28).** SFTP delete is
  irreversible (there is no trash), so the context-menu *Delete* now asks for
  confirmation — showing the full path — before removing anything; a misclick
  no longer silently destroys a file.
  **删除远程文件前先确认 (#28)。** SFTP 删除不可撤销(没有回收站),右键菜单的
  「删除」现在会先弹出确认框(显示完整路径)再执行,误点不会再悄悄删掉文件。

- **Serial port sessions (#14, #17).** New session type for connecting to
  switches, routers and embedded devices over a serial console. Pick
  **Serial** in the session dialog and set the port (`COM3`, `/dev/ttyUSB0`),
  baud rate, data/stop bits, parity and flow control. The serial line reuses
  the full terminal pipeline (output, input, scrollback, copy/paste); SFTP and
  the resource monitor are not applicable and are hidden.
  **串口会话 (#14, #17)。** 新增串口会话类型,用于通过串口控制台连接交换机、
  路由器和嵌入式设备。在会话对话框选择 **串口**,填写串口号(`COM3`、
  `/dev/ttyUSB0`)、波特率、数据/停止位、校验位和流控。串口复用完整的终端管线
  (输出、输入、回滚、复制粘贴);SFTP 和资源监控不适用,已隐藏。

- **Telnet sessions (#17).** New session type for legacy gear that only speaks
  Telnet. Handles RFC 854 option negotiation (suppress-go-ahead / echo /
  window-size), strips IAC sequences from the stream, and tunnels through the
  same SOCKS5 / HTTP proxy as SSH when configured.
  **Telnet 会话 (#17)。** 新增 Telnet 会话类型,用于只支持 Telnet 的老旧设备。
  处理 RFC 854 选项协商(抑制 Go-Ahead / 回显 / 窗口大小),从数据流中剥离 IAC
  序列,并可经与 SSH 相同的 SOCKS5 / HTTP 代理隧道连接。

### Performance / 性能

- **Pipelined SFTP upload (#16).** Uploads now keep ~32 WRITE requests in flight
  on a dedicated SFTP channel instead of writing one chunk and waiting for each
  ack, hiding the round-trip latency that made transfers ~15x slower than `scp`.
  Out-of-order completion is safe (every chunk carries its absolute offset).
  **SFTP 上传流水线化 (#16)。** 上传改为在专用 SFTP 通道上保持约 32 个 WRITE 请求
  并发在途,而不是写一块等一块的 ack,消除了让传输比 `scp` 慢约 15 倍的往返延迟。
  乱序完成也安全(每块都带绝对偏移)。

### Fixed / 修复

- **Drag-select no longer auto-scrolls within the visible area (#41).** Selecting
  text now only scrolls once the drag leaves the viewport edge, so the view no
  longer jumps and the selection no longer snaps to an edge row.
  **拖动选择在可见区内不再自动滚动 (#41)。** 现在仅当拖动离开视口边缘才滚动,
  视图不再乱跳、选区也不再吸附到边缘行。

- **Alt no longer clears the typed command (#43).** Slint encodes a lone
  modifier key as a C0 code point (Alt=0x12); pressing Alt (e.g. to Alt+Tab
  away) sent ESC+0x12 to the PTY, which bash/readline treated as Meta and
  discarded the input line. Bare modifier codes are now dropped, with a guard
  that preserves a real Ctrl+P..Ctrl+X.
  **按 Alt 不再清空已输入命令 (#43)。** Slint 把单独的修饰键编码成 C0 码位
  (Alt=0x12);按 Alt(如 Alt+Tab 切换)会向 PTY 发送 ESC+0x12,被 bash/readline
  当作 Meta 而丢弃输入行。现在丢弃单独的修饰键码位,并保留真实的 Ctrl+P..Ctrl+X。

- **Multi-line / backslash-continued commands now paste intact.** Pasted text
  kept its CRLF/LF line breaks, but the terminal expects CR for Enter, so CRLF
  made the shell see two breaks per line and end a `\`-continued command early.
  Pasted line endings are normalised to a single CR.
  **多行 / 反斜杠续行命令现在能完整粘贴。** 粘贴文本保留了 CRLF/LF 换行,而终端
  回车应为 CR,CRLF 会让 shell 每行看到两个换行、提前结束 `\` 续行命令。现在把
  粘贴的换行统一规范为单个 CR。

- **Session dialog no longer mis-lays-out when switching connection type.** The
  card had a fixed height, so Telnet/Serial (with fewer fields) left slack space
  that stretched inputs apart. The card height now follows its content.
  **切换连接类型时会话对话框不再排版错乱。** 卡片此前固定高度,Telnet/串口
  (字段更少)会留出空白把输入框撑开。现在卡片高度跟随内容。

- **Copy/paste works on Wayland sessions (#47).** arboard's default Linux
  backend is X11, which fails on Wayland (Debian sid / KDE) without XWayland.
  Enabled arboard's native `wayland-data-control` backend, and copy now uses
  set().wait() so the selection survives after the clipboard handle is dropped.
  **Wayland 会话下复制粘贴恢复可用 (#47)。** arboard 默认 Linux 后端是 X11,在
  无 XWayland 的 Wayland(Debian sid / KDE)下失效。启用 arboard 原生
  `wayland-data-control` 后端,复制改用 set().wait() 使选区在剪贴板句柄 drop 后
  仍然有效。

- **Hide the shell-integration command from the terminal.** meatshell injects a
  one-line `PROMPT_COMMAND` (OSC 7) on connect so the SFTP panel can follow the
  terminal's working directory. Its echo used to show up on every connect (and
  pollute shell history); the line now carries a leading space (kept out of
  history) and its echo is stripped from the output before display.
  **隐藏 shell 集成注入命令。** meatshell 连接时会注入一行 `PROMPT_COMMAND`
  (OSC 7),让 SFTP 面板跟随终端当前目录。此前它的回显每次连接都显示在终端
  (并污染命令历史);现在该行带前导空格(不进历史),回显也会在显示前被剥离。

- **Dragging the SFTP panel up no longer clears terminal output (#18).** vt100's
  shrink truncated the grid from the bottom, dropping the most recent output;
  before shrinking we now save the top rows to scrollback and scroll so the
  bottom (recent) rows stay visible. Two follow-ups: (1) the shrink now only
  scrolls off as many rows as needed to keep the cursor visible, so rapid
  up/down dragging on a not-yet-full screen no longer pushes the prompt into
  scrollback and strands the cursor at the top (also reported as #24); (2) drag-selection is now stored
  in absolute scrollback coordinates, so selecting from the top of the history
  down through several screens copies every line instead of losing everything
  above the final window when the view auto-scrolls.
  **上拉 SFTP 面板不再清空终端输出 (#18)。** vt100 缩小时从底部截断,丢掉最近输出;
  现在缩小前把顶部行存入回滚区并滚动,使底部(最近)行保持可见。两处后续修复:
  (1) 缩小时只滚走"保持光标可见所需"的行数,疯狂上下拖动未填满的屏幕时不再把
  提示符推进回滚区、光标卡在顶部;(2) 拖选改用绝对回滚坐标存储,从历史顶部往下
  跨多屏选择时能复制到每一行,而不是在视图自动滚动后丢掉最后一屏以上的内容。

### Security / 安全

- **Redact proxy credentials and zero them in memory (#32).** The HTTP/SOCKS
  proxy password is now wrapped in `Secret` (zeroed on drop) and ProxyConfig has
  a manual Debug that redacts auth, so credentials can't leak via {:?}/tracing
  or linger in core dumps.
  **代理凭据脱敏并在内存清零 (#32)。** HTTP/SOCKS 代理密码改用 `Secret` 包装
  (drop 时清零),ProxyConfig 手写 Debug 对凭据脱敏,使其无法经 {:?}/tracing
  泄露或残留于 core dump。

- **Validate HostName when importing ~/.ssh/config (#33).** Imported HostName
  values are now checked — IP literals and DNS hostnames accepted; shell
  metacharacters, whitespace and scheme prefixes rejected — and invalid entries
  are skipped with a warning.
  **导入 ~/.ssh/config 时校验 HostName (#33)。** 现在校验导入的 HostName(接受
  IP 字面量与 DNS 域名,拒绝 shell 元字符、空白与协议前缀),非法条目跳过并告警。

- **Harden the remote resource monitor against a hostile server (#27).** The
  monitor runs a small loop over an SSH exec channel. It now (1) resets `PATH`
  to the standard system dirs so a server with a hijacked `PATH`/`BASH_ENV`
  can't shadow `awk`/`cat`/`df`/`sleep`; (2) caps the reassembly buffer at 1 MiB
  so a server that streams data without the sync marker can't exhaust memory;
  and (3) parses `/proc` and `df` output with saturating arithmetic and a
  64-row cap per sample, so crafted huge values or a flood of fake interfaces
  can't overflow-panic or swamp the sidebar.
  **加固远程资源监控以防恶意服务器 (#27)。** 监控通过 SSH exec 通道跑一个小循环。
  现在:(1) 重置 `PATH` 为标准系统目录,使被劫持 `PATH`/`BASH_ENV` 的服务器无法
  替换 `awk`/`cat`/`df`/`sleep`;(2) 重组缓冲上限 1 MiB,防止只发数据不发同步标记
  的服务器耗尽内存;(3) 解析 `/proc` 与 `df` 输出改用饱和运算并对每次采样限 64 行,
  使构造的超大数值或伪造网卡洪流无法触发溢出 panic 或拖垮侧栏。

- **Sanitize remote file names before saving downloads (#26).** SFTP downloads
  built the local path straight from the server-supplied name, so a malicious
  server could use path separators, shell-special characters or a Windows
  reserved device name (`CON`, `NUL`, `COM1`…) to write outside the chosen
  folder or hit a device. Downloads now run the name through `sanitize_filename`
  (already used by the open/edit flow), which also gained reserved-device-name
  and leading-whitespace handling.
  **保存下载前清洗远程文件名 (#26)。** SFTP 下载直接用服务器给的文件名拼本地路径,
  恶意服务器可借路径分隔符、shell 特殊字符或 Windows 保留设备名(`CON`、`NUL`、
  `COM1`…)写到目标目录之外或命中设备。现在下载会先经 `sanitize_filename`
  (查看/编辑流程已在用)清洗,并新增了保留设备名与前导空白的处理。

- **Stop logging raw keystroke bytes (#15).** Debug logs recorded the hex of SSH
  input, which could include passwords; now they record only the byte length.
  A follow-up found two more leak sites in the key handler: `send_key` logged
  the raw key string (`key={:?}`) at debug level, and the `[KEY_DIAG]` IME
  diagnostic logged each Shift-typed key's code point at **info** level (no
  `RUST_LOG` needed) — both could expose password characters. They now go
  through a `redact_key` helper that reveals only C0/C1 control codes (what the
  IME diagnostics actually need) and masks every printable character.
  **不再记录原始按键字节 (#15)。** debug 日志原本记录 SSH 输入的十六进制(可能含
  密码),现在只记录字节长度。后续又发现按键处理里还有两处泄露:`send_key` 以
  debug 级打印按键原文(`key={:?}`),`[KEY_DIAG]` IME 诊断更是以 **info 级**
  (无需 `RUST_LOG`)打印每个带 Shift 按键的码位——都可能暴露密码字符。现在统一
  经 `redact_key` 处理,只保留 C0/C1 控制码(IME 诊断真正需要的),可打印字符一律掩码。

## [0.2.3] - 2026-06-05

### Added / 新增

- **Proxy support for SSH / SFTP (#7).** Connections can tunnel through a
  **SOCKS5** (`socks5://`) or **HTTP CONNECT** (`http://`) proxy, with optional
  `user:pass@` credentials. Set it per session in the dialog, or leave it blank
  to use the `$ALL_PROXY` environment variable; empty = direct.
  **SSH / SFTP 代理支持 (#7)。** 连接可经 **SOCKS5**(`socks5://`)或
  **HTTP CONNECT**(`http://`)代理(支持 `user:pass@` 认证)。会话对话框里按需
  填写,留空则用 `$ALL_PROXY` 环境变量,再空则直连。

- **Import hosts from `~/.ssh/config` (#1).** The "Import ~/.ssh/config" action
  (in the settings menu) parses the standard SSH config (`Host` / `HostName` /
  `User` / `Port` / `IdentityFile`, wildcard `Host *` blocks skipped) and adds
  each host as a session, skipping duplicates. Hosts with an `IdentityFile`
  default to key auth.
  **从 `~/.ssh/config` 导入主机 (#1)。** 设置菜单里的「导入 ~/.ssh/config」解析
  标准 SSH 配置(`Host` / `HostName` / `User` / `Port` / `IdentityFile`,跳过
  `Host *` 通配块),将每个主机加为会话并跳过重复;带 `IdentityFile` 的默认用密钥。

- **GitHub Actions release workflow** building native binaries for Windows /
  Linux / macOS (arm64 + x86_64) on each `v*` tag.
  **GitHub Actions 发布工作流**,每个 `v*` 标签自动构建 Windows / Linux /
  macOS(arm64 + x86_64)三平台二进制。

### Fixed / 修复

- The full-width `＋` before "New session" rendered as a tofu box in English;
  switched to an ASCII `+`.
  英文下「New session」前的全角 `＋` 显示为豆腐块,改用 ASCII `+`。

- `install-linux.sh` now auto-detects the `meatshell` binary sitting next to it
  in a release package, so it works with no arguments (it previously defaulted to
  the source-tree `./target/release` path and failed for end users).
  `install-linux.sh` 现在自动识别发布包里同目录的 `meatshell`,无需传参即可使用
  (之前默认指向源码树的 `./target/release`,普通用户直接跑会报错)。

## [0.2.2] - 2026-06-05

### Security / 安全

- **Fix Windows command injection (#12)** — `open_with_os` no longer shells out
  via `cmd /C start`; it calls `ShellExecuteW` directly so a malicious remote
  file name (e.g. `foo&calc.exe`) can't inject commands. Added `sanitize_filename`
  as defence-in-depth.
  **修复 Windows 命令注入 (#12)** —— 打开文件不再经 `cmd /C start`，改用
  `ShellExecuteW` 直接打开，恶意远程文件名（如 `foo&calc.exe`）无法注入命令；
  并新增 `sanitize_filename` 清洗作为纵深防御。

- **Stop echoing the saved password when editing a session (#10)** — the field
  is left blank with a "leave blank to keep" hint; an empty field on save keeps
  the existing password.
  **编辑会话时不再回显已保存密码 (#10)** —— 密码框留空并提示「留空则不修改」，
  保存时为空则保留原密码。

- **Zero passwords in memory on drop (#8)** — passwords now use a `Secret` type
  (`zeroize`) that wipes its heap buffer on drop and redacts itself in logs; the
  on-disk JSON format is unchanged.
  **密码内存清零 (#8)** —— 密码改用 `Secret` 类型（`zeroize`），Drop 时清零堆
  内存、日志中脱敏；磁盘 JSON 格式不变。

### Added / 新增

- **Internationalization — Chinese / English with runtime switching (#9).**
  Static UI uses Slint `@tr` + bundled `.po`; dynamic Rust strings use a `t()`
  helper. Switch via the gear menu; the choice is persisted and the default
  follows the system locale.
  **国际化 —— 中 / 英双语，运行时实时切换 (#9)。** 静态界面用 Slint `@tr` +
  bundled `.po`；Rust 动态文本用 `t()`。设置菜单里切换，选择会持久化，首次启动
  跟随系统语言。

- **Private-key file picker** in the session dialog, plus `.pub` fallback (auto
  strips the suffix to load the matching private key) and uniform `/` path
  separators across platforms.
  **会话弹窗的私钥文件选择器**，并支持 `.pub` 容错（自动去后缀加载对应私钥）、
  路径分隔符统一为 `/`。

- **Linux desktop integration** — `assets/meatshell.desktop` + `install-linux.sh`
  and an `xdg_app_id` so the GNOME/Ubuntu dock shows the app icon on Wayland.
  **Linux 桌面集成** —— `assets/meatshell.desktop` + `install-linux.sh`，并设置
  `xdg_app_id`，使 Wayland 下 GNOME/Ubuntu 任务栏显示应用图标。

- **Screenshots in the README** (`docs/screenshots/`, sensitive info redacted).
  **README 增加截图**（`docs/screenshots/`，敏感信息已打码）。

[0.3.8]: https://github.com/jeff141/meatshell/releases/tag/v0.3.8
[0.3.7]: https://github.com/jeff141/meatshell/releases/tag/v0.3.7
[0.3.3]: https://github.com/jeff141/meatshell/releases/tag/v0.3.3
[0.3.2]: https://github.com/jeff141/meatshell/releases/tag/v0.3.2
[0.3.1]: https://github.com/jeff141/meatshell/releases/tag/v0.3.1
[0.3.0]: https://github.com/jeff141/meatshell/releases/tag/v0.3.0
[0.2.2]: https://github.com/jeff141/meatshell/releases/tag/v0.2.2
