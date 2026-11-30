//! 设置窗口（独立 root 窗口）的接线。
//!
//! 为什么需要这个模块（两条都是 Slint 的行为，不是我们的选择）：
//! * `Theme` global **按窗口各自实例化** —— 独立窗口拿不到主窗口那份，必须逐项同步
//!   （`ProcWindow` / `SystemInfoWindow` 也是这么干的，见 `sync_proc_theme`）；
//! * macOS 上新映射的第二个窗口**不会自动产生首帧** —— 表现是"只有标题栏、没有内容，
//!   拉伸一下才出来"，所以 `show()` 之后要按 0 / 50 / 200ms 请求三次重绘。
//!
//! 回调全部**一行转发**给主窗口：那边已经有 49 套验过的实现（持久化 + 应用到主窗口），
//! 这里不复制任何业务逻辑。开窗时把主窗口的当前值整份拷过去（57 项），所以不需要再
//! 从配置重新推导标签 / 模型。

use std::time::Duration;

use i_slint_backend_winit::WinitWindowAccessor as _;
use slint::{ComponentHandle, Timer};

use super::resource_ui::request_first_frame;
use crate::ui::{AnimationSettings, AppWindow, SettingsWindow, Theme};

thread_local! {
    /// 设置窗口句柄（`wire_settings_window` 里登记一次）。用来支持"外面改了主题顺手回灌"。
    static SETTINGS_WEAK: std::cell::RefCell<Option<slint::Weak<SettingsWindow>>> =
        const { std::cell::RefCell::new(None) };
}

/// 主题在**设置窗口之外**被改动时，顺手把设置窗口也刷一遍。
///
/// 为什么需要：设置窗口是独立窗口，用户完全可能开着它去点主窗口的深浅开关（或等
/// "跟随系统"每 5 秒自动跟随）—— 那条路径不经过设置窗口的回调，不回灌就会看到
/// "主窗口已经变浅、设置窗口还黑着"。调用点都是本来就在同步 `ProcWindow` 主题的地方。
/// 壁纸淡化期间只推壁纸派生色（wp-accent / wp-tint / wp-base），
/// 让设置窗口和主窗口一起变，而不是等主窗口淡完再跳一次。
pub(super) fn sync_wallpaper_ramp(main: &AppWindow) {
    if !is_open() {
        return;
    }
    SETTINGS_WEAK.with(|s| {
        let weak = s.borrow().clone();
        if let Some(sw) = weak.and_then(|w| w.upgrade()) {
            let t = main.global::<Theme>();
            sw.set_wp_accent(t.get_wp_accent());
            sw.set_wp_tint(t.get_wp_tint());
            sw.set_wp_base(t.get_wp_base());
        }
    });
}

/// 设置窗口是否真的可见。
///
/// 判可见性：hide 后对象仍在，跳过后台 1 Hz 的重活。
pub(super) fn is_open() -> bool {
    SETTINGS_WEAK.with(|s| {
        s.borrow()
            .clone()
            .and_then(|w| w.upgrade())
            .is_some_and(|w| w.window().is_visible())
    })
}

pub(super) fn resync_if_open(main: &AppWindow) {
    if !is_open() {
        return;
    }
    SETTINGS_WEAK.with(|s| {
        let weak = s.borrow().clone();
        if let Some(sw) = weak.and_then(|w| w.upgrade()) {
            sync_settings_theme(main, &sw);
            // 主题全局同步后，回显类属性（光标色、主题色 hex/名称/预设）也要跟着刷 ——
            // 否则换壁纸后设置页的光标框、主题色行仍停在旧值。
            sync_settings_reflected(main, &sw);
        }
    });
}

/// 与主窗口的 `Theme` global 同步（Slint 的 global 是每个窗口一份实例）。
///
/// 10 个值：前 8 个抄 `sync_proc_theme` 的口径（含 `is-mac` —— `proc_window.slint:175`
/// 留着一条血泪注释：子窗口里 `Theme.is-mac` 恒为 false，而设置页的更新频道文案与圆角
/// 尺寸都依赖它）；后 2 个是主题色，不同步的话这个窗口的按钮 / 选中态会退回默认蓝。
pub(super) fn sync_settings_theme(m: &AppWindow, sw: &SettingsWindow) {
    let t = m.global::<Theme>();
    sw.set_dark_mode(t.get_dark());
    sw.set_ui_scale(t.get_ui_scale());
    sw.set_ui_font_family(t.get_ui_font_family());
    sw.set_is_mac(t.get_is_mac());
    sw.set_wallpaper_img(t.get_wallpaper());
    sw.set_wallpaper_active(t.get_wallpaper_active());
    sw.set_wp_accent(t.get_wp_accent());
    sw.set_wp_tint(t.get_wp_tint());
    sw.set_wp_base(t.get_wp_base());
    sw.set_accent_overridden(t.get_accent_overridden());
    sw.set_accent_seed(t.get_accent_seed());
    // 自定义色（非预设两档）在浅色档要现算压深（theme.slint 的 accent-solid）；不同步这一位，
    // 设置窗口的 accent-solid 会比主窗口亮一档。
    sw.set_accent_custom(t.get_accent_custom());
    sw.set_panel_alpha(t.get_panel_alpha());
    // 设置页里的「终端字体预览」直接读**这个窗口自己的** `Theme` 实例（Slint 的 global
    // 每个窗口一份）—— 不把这三项抄过来，预览永远显示默认的 JetBrains Mono / 13px，
    // 用户在设置页里换字体时预览纹丝不动。
    let swt = sw.global::<Theme>();
    swt.set_term_font_family(t.get_term_font_family());
    swt.set_term_font_size(t.get_term_font_size());
    swt.set_term_font_bold(t.get_term_font_bold());
    // 界面字号：设置窗的窗口尺寸与全部正文都乘它，不同步的话调字号时设置窗自己不变。
    swt.set_ui_font_px(t.get_ui_font_px());
}

/// 只留一个原生关闭按钮：隐藏 macOS 的「最小化(黄)」与「缩放(绿)」，保留「关闭(红)」。
///
/// 为什么只能这么干：Slint 没暴露这个开关，winit 0.30 也没有 —— `maximizable` 在 winit
/// 里只是 X11 内部按 `resizable` 派生出来的，Windows/macOS 都没有公开 API。所以拿到底层
/// `NSWindow` 直接调 AppKit（`standardWindowButton:` 取按钮、`setHidden:` 藏起来）。
/// 非 macOS 是空实现：那边的标题栏按钮归窗口管理器管，程序改不了。
#[cfg(target_os = "macos")]
fn keep_only_close_button(w: &slint::Window) {
    use objc2::msg_send;
    use objc2::runtime::AnyObject;
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};

    // `WindowHandle` 借用 winit 窗口，不能从闭包里带出来 → 只取指针（`usize` 是 'static）。
    let view_ptr = w
        .with_winit_window(|ww| {
            let handle = ww.window_handle().ok()?;
            match handle.as_raw() {
                RawWindowHandle::AppKit(a) => Some(a.ns_view.as_ptr() as usize),
                _ => None,
            }
        })
        .flatten();
    let Some(view_ptr) = view_ptr else { return };
    let Some(view_ptr) = std::ptr::NonNull::new(view_ptr as *mut std::ffi::c_void) else {
        return;
    };
    let ns_view = view_ptr.as_ptr() as *mut AnyObject;

    // SAFETY: 指针来自 winit 的 raw window handle，指向本窗口自己的 `NSView`，只在 UI 线程用；
    // `window` / `standardWindowButton:` / `setHidden:` 都是 AppKit 的常规操作，按钮对象由
    // 窗口持有，生命周期覆盖本函数。
    unsafe {
        let ns_window: *mut AnyObject = msg_send![ns_view, window];
        if ns_window.is_null() {
            return;
        }
        // NSWindowButton：0 = close(红) / 1 = miniaturize(黄) / 2 = zoom(绿)。
        for idx in [1usize, 2usize] {
            let button: *mut AnyObject = msg_send![ns_window, standardWindowButton: idx];
            if !button.is_null() {
                let _: () = msg_send![button, setHidden: true];
            }
        }
    }
}

#[cfg(not(target_os = "macos"))]
fn keep_only_close_button(_w: &slint::Window) {}

/// 把「主窗口可能改过、而设置窗口需要显示」的那批值灌回去。
///
/// 为什么需要：设置窗口的属性只是**开窗时拷来的一份副本**（不像旧覆盖层那样是 `<=>` 双向
/// 直连主窗口）。所以会出现"点了推荐色 → 主窗口确实改了 `term-cursor-choice`，但设置窗口
/// 那份没变 → 色块的 `selected` 永远不高亮"，看起来就是"点了没反应、选不中"（用户报的现象）。
/// 每次转发回调之后把这类**回显型**属性灌一遍即可；刻意**不**包含输入框类（webdav-url /
/// username / password 等），免得把用户正在输入、还没提交的内容冲掉。
fn sync_settings_reflected(m: &AppWindow, sw: &SettingsWindow) {
    // 光标颜色（「终端设置」那一栏的推荐色块 / 取色框靠这几个回显）
    sw.set_term_cursor_choice(m.get_term_cursor_choice());
    sw.set_term_cursor_color(m.get_term_cursor_color());
    sw.set_term_cursor_color_hex(m.get_term_cursor_color_hex());
    // 主题色（「配色」分区：预设高亮、当前方案名、自定义色回填）
    sw.set_accent_choice(m.get_accent_choice());
    sw.set_accent_hex(m.get_accent_hex());
    sw.set_accent_name(m.get_accent_name());
    sw.set_accent_presets(m.get_accent_presets());
    sw.set_accent_mode(m.get_accent_mode());
    // 更新通道：分段控件按这个值高亮。点击只改主窗口那份属性，不回灌的话设置窗口停在开窗时的旧值。
    sw.set_update_channel(m.get_update_channel());
    // AI / MCP：状态、地址、令牌都会被后台服务改写，必须跟着主窗口刷。
    sw.set_mcp_status(m.get_mcp_status());
    sw.set_mcp_status_error(m.get_mcp_status_error());
    sw.set_mcp_urls(m.get_mcp_urls());
    sw.set_mcp_token_masked(m.get_mcp_token_masked());
    sw.set_mcp_token_plain(m.get_mcp_token_plain());
    sw.set_mcp_json(m.get_mcp_json());
    sw.set_mcp_json_masked(m.get_mcp_json_masked());
    sw.set_mcp_ifaces(m.get_mcp_ifaces());
    sw.set_mcp_clients(m.get_mcp_clients());
    sw.set_mcp_grants(m.get_mcp_grants());
    // 字体 / 壁纸 / 渲染器（其余可能被 Rust 侧规范化或回落的值）
    sw.set_term_font_index(m.get_term_font_index());
    sw.set_ui_font_index(m.get_ui_font_index());
    sw.set_current_wallpaper(m.get_current_wallpaper());
    sw.set_custom_wallpaper_name(m.get_custom_wallpaper_name());
    sw.set_wallpaper_index(m.get_wallpaper_index());
    // 快捷命令侧栏（工具栏按钮也能切换，设置页开关要跟着变）
    sw.set_quick_commands_as_sidebar(m.get_quick_commands_as_sidebar());
    sw.set_quick_panel_open(m.get_quick_panel_open());
    sw.set_quick_panel_collapsed(m.get_quick_panel_collapsed());
    sw.set_wallpaper_labels(m.get_wallpaper_labels());
    sw.set_renderer_mode(m.get_renderer_mode());
    sw.set_aggressive_memory_reclaim(m.get_aggressive_memory_reclaim());
    // 开关类：这些值既可能被设置页自己改（改完回调会回写主窗口），也可能被 MCP
    // 从外部改。不灌回去的话，设置窗开着时看到的仍是开窗那一刻的旧状态。
    sw.set_convert_eol(m.get_convert_eol());
    sw.set_osc52_clipboard(m.get_osc52_clipboard());
    sw.set_json_format_output(m.get_json_format_output());
    sw.set_collapse_sidebar_default(m.get_collapse_sidebar_default());
    sw.set_collapse_overview_default(m.get_collapse_overview_default());
    sw.set_show_cmd_bar(m.get_show_cmd_bar());
    sw.set_sftp_follow_cd(m.get_sftp_follow_cd());
    sw.set_docker_auto_discover(m.get_docker_auto_discover());
    sw.set_docker_use_sudo(m.get_docker_use_sudo());
    sw.set_docker_export_meta(m.get_docker_export_meta());
    sw.set_download_always_ask(m.get_download_always_ask());
    sw.set_update_check_enabled(m.get_update_check_enabled());
    sw.set_update_freq_index(m.get_update_freq_index());
    sw.set_sync_upload_enabled(m.get_sync_upload_enabled());
    sw.set_output_highlight_enabled(m.get_output_highlight_enabled());
    sw.set_output_highlight_preset(m.get_output_highlight_preset());
    sw.set_hide_special_partitions(m.get_hide_special_partitions());
    sw.set_webdav_accept_invalid_certs(m.get_webdav_accept_invalid_certs());
    // 会话卡与审计：状态由主窗口 1 Hz 维护，这里同步一份给独立窗。
    sw.set_mcp_pty_commands(m.get_mcp_pty_commands());
    sw.set_mcp_audit_enabled(m.get_mcp_audit_enabled());
    // `mcp-audit-retention` 同理是输入框，不回灌；只同步它的校验结果。
    sw.set_mcp_audit_retention_valid(m.get_mcp_audit_retention_valid());
    sw.set_mcp_audit_degraded(m.get_mcp_audit_degraded());
    sw.set_mcp_recent_calls(m.get_mcp_recent_calls());
    sw.set_mcp_recent_closes(m.get_mcp_recent_closes());
    // 异步状态（上传 / 下载 / 更新检查 / 输出高亮规则校验）
    sw.set_webdav_status(m.get_webdav_status());
    sw.set_update_check_status(m.get_update_check_status());
    sw.set_update_check_error(m.get_update_check_error());
    sw.set_update_checking(m.get_update_checking());
    sw.set_update_last_check(m.get_update_last_check());
    // 更新器网络：代理开关 / 地址由 Rust 侧规范化后回写，界面跟着刷。
    sw.set_update_proxy(m.get_update_proxy());
    sw.set_update_proxy_enabled(m.get_update_proxy_enabled());
    sw.set_output_highlight_rule_status(m.get_output_highlight_rule_status());
    sw.set_output_highlight_rules(m.get_output_highlight_rules());
    sw.set_wsl_profiles(m.get_wsl_profiles());
    // AI / MCP：只补第一批漏掉的几项。`mcp-port` 与 `mcp-token-visible` 故意不回灌：
    // 前者是正在编辑的输入框（每秒写回会把没提交的中间值打回），后者是设置窗的本地
    // UI 状态（由用户控制，服务关闭时才强制复位）。
    sw.set_mcp_enabled(m.get_mcp_enabled());
    sw.set_mcp_port_valid(m.get_mcp_port_valid());
    sw.set_mcp_lan_enabled(m.get_mcp_lan_enabled());
    if !m.get_mcp_enabled() {
        // 服务关着还挂着明文令牌没有意义，复位成掩码。
        sw.set_mcp_token_visible(false);
    }
}

/// 打开设置窗口：播种主窗口当前值 → 同步主题 → `show()` → 首帧补救三连。
pub(super) fn open_settings_window(m: &AppWindow, sw: &SettingsWindow) {
    // 开窗算一次活动，作废已排期的归还工作集。
    super::mem::note_activity();
    // 字体选择器列表首次打开才构建：`fontdb` 要扫描全部系统字体，启动期不需要。
    // 必须在 `seed_settings_window` 之前，后者从主窗口拷贝这批属性。
    super::settings_ui::ensure_font_pickers(m);
    // `AnimationSettings` 是每个窗口一份的全局：设置窗那份不会自动跟主窗口同步，
    // 不同步的话「动画」开关每次开窗都显示出厂默认（true），与配置不符。
    sw.global::<AnimationSettings>()
        .set_enabled(m.global::<AnimationSettings>().get_enabled());
    // 每次打开都重新播种：设置窗口的属性是**独立副本**（不像旧覆盖层那样双向绑定），
    // 期间主窗口可能被别处改过（例如「还原本页默认」），重播一次就不会滞后。
    // 值全部从主窗口现成属性拷过来，不需要再从配置重新推导标签 / 模型。
    seed_settings_window(m, sw);
    // `seed` 只覆盖基础项；AI/MCP 区（令牌、会话卡、审计状态）由后台 1 Hz 改写，
    // 全在 `sync_settings_reflected` 里。不在这里补一次，开窗首帧会显示
    // "没有客户端连接 / 权限全关"，最长滞后 1 秒。
    sync_settings_reflected(m, sw);
    // `sync_settings_reflected` 故意不回灌三项（两个输入框 + 令牌显隐，原因见该函数），
    // 开窗时在这里补一次初值，否则会停在 Slint 默认值。
    sw.set_mcp_port(m.get_mcp_port());
    sw.set_mcp_audit_retention(m.get_mcp_audit_retention());
    sw.set_mcp_token_visible(false);
    sync_settings_theme(m, sw);
    clamp_settings_size_before_show(m, sw);
    let _ = sw.show();
    // 摆到主窗口正中；必须 `show()` 之后，那时才有 `outer_size`。
    super::resource_ui::place_settings_window(m, sw);
    sw.window().with_winit_window(|ww| ww.focus_window());
    // 首帧：0 / 50 / 200ms 各请求一次（首次可能早于窗口映射完成而被 winit 丢弃）。
    request_first_frame(sw.window());
    keep_only_close_button(sw.window());
    let f1 = sw.as_weak();
    let m1 = m.as_weak();
    Timer::single_shot(Duration::from_millis(50), move || {
        if let Some(w) = f1.upgrade() {
            // 再校一次：`show()` 当下的 `outer_size` 可能还是请求值。
            if let Some(m) = m1.upgrade() {
                super::resource_ui::place_settings_window(&m, &w);
            }
            request_first_frame(w.window());
            // 首帧补救的同时再藏一次：`show()` 当下窗口可能还没映射完，
            // 那一刻取不到 `NSWindow`（取不到就跳过，所以这里补两轮）。
            keep_only_close_button(w.window());
        }
    });
    let f2 = sw.as_weak();
    Timer::single_shot(Duration::from_millis(200), move || {
        if let Some(w) = f2.upgrade() {
            request_first_frame(w.window());
            keep_only_close_button(w.window());
        }
    });
}

/// 开窗前按界面倍率预估尺寸，并夹到主窗口所在显示器。
///
/// `preferred-*` 只在 show 时用一次，而且 Slint 不知道屏幕大小；200% 时
/// `560px × 倍率` 会高过 1080p 的逻辑工作区，底部按钮因此不可达。
fn clamp_settings_size_before_show(m: &AppWindow, sw: &SettingsWindow) {
    // 面板倍率已含界面字号与总缩放（`Theme.panel-font` 是计算值）。
    let scale = m.global::<Theme>().get_panel_font().max(1.0);
    let want = (760.0 * scale, 560.0 * scale);
    let dpr = m.window().scale_factor().max(0.01);
    let monitor = m.window().with_winit_window(|ww| {
        ww.current_monitor().map(|mo| {
            let s = mo.size();
            (s.width as f32 / dpr, s.height as f32 / dpr)
        })
    });
    let (mon_w, mon_h) = monitor.flatten().unwrap_or((1440.0, 900.0));
    // 横向留 32px、纵向留 80px（标题栏与任务栏）。
    let w = want.0.clamp(640.0, (mon_w - 32.0).max(640.0));
    let h = want.1.clamp(460.0, (mon_h - 80.0).max(460.0));
    sw.window().set_size(slint::LogicalSize::new(w, h));
}

/// 关闭设置窗口。销毁由 `sub_windows::release_settings` 完成。
pub(super) fn close_settings_window(sw: &SettingsWindow) {
    let _ = sw.hide();
}

/// 清掉登记表里的弱引用。
pub(super) fn forget_handle() {
    SETTINGS_WEAK.with(|slot| *slot.borrow_mut() = None);
}

/// 重新登记弱引用：延迟销毁槽被取回复用时，登记表已被 `forget_handle` 清空。
pub(super) fn remember_handle(sw: &SettingsWindow) {
    SETTINGS_WEAK.with(|slot| *slot.borrow_mut() = Some(sw.as_weak()));
}

/// 主窗口关闭 / 退出时，把设置窗口一起收掉（不需要持有句柄，走登记表）。
///
/// 为什么需要：设置窗口是**独立 root 窗口**，它自己就足以让事件循环继续活着 —— 主窗口关掉
/// 之后如果它还开着，用户看到的就是"程序关了、设置还挂在桌面上"。
pub(super) fn close_if_open() {
    SETTINGS_WEAK.with(|s| {
        let weak = s.borrow().clone();
        if let Some(sw) = weak.and_then(|w| w.upgrade()) {
            close_settings_window(&sw);
        }
    });
}

/// 开窗播种：把主窗口的当前值整份拷过来（57 项，全部由脚本生成核对过）。
fn seed_settings_window(m: &AppWindow, sw: &SettingsWindow) {
    sw.set_accent_mode(m.get_accent_mode());
    sw.set_accent_choice(m.get_accent_choice());
    sw.set_accent_presets(m.get_accent_presets());
    sw.set_accent_hex(m.get_accent_hex());
    sw.set_accent_name(m.get_accent_name());
    sw.set_collapse_overview_default(m.get_collapse_overview_default());
    sw.set_collapse_sidebar_default(m.get_collapse_sidebar_default());
    sw.set_convert_eol(m.get_convert_eol());
    sw.set_current_wallpaper(m.get_current_wallpaper());
    sw.set_custom_wallpaper_name(m.get_custom_wallpaper_name());
    sw.set_wallpaper_labels(m.get_wallpaper_labels());
    sw.set_wallpaper_index(m.get_wallpaper_index());
    sw.set_download_always_ask(m.get_download_always_ask());
    sw.set_hide_special_partitions(m.get_hide_special_partitions());
    sw.set_is_windows(m.get_is_windows());
    sw.set_json_format_output(m.get_json_format_output());
    sw.set_lang_en(m.get_lang_en());
    sw.set_large_scrollback(m.get_large_scrollback());
    sw.set_mount_filter(m.get_mount_filter());
    sw.set_osc52_clipboard(m.get_osc52_clipboard());
    sw.set_output_highlight_enabled(m.get_output_highlight_enabled());
    sw.set_output_highlight_preset(m.get_output_highlight_preset());
    sw.set_output_highlight_rule_status(m.get_output_highlight_rule_status());
    sw.set_output_highlight_rules(m.get_output_highlight_rules());
    sw.set_quick_commands_as_sidebar(m.get_quick_commands_as_sidebar());
    sw.set_quick_panel_collapsed(m.get_quick_panel_collapsed());
    sw.set_quick_panel_open(m.get_quick_panel_open());
    sw.set_renderer_mode(m.get_renderer_mode());
    sw.set_aggressive_memory_reclaim(m.get_aggressive_memory_reclaim());
    sw.set_scrollback_lines(m.get_scrollback_lines());
    sw.set_sftp_follow_cd(m.get_sftp_follow_cd());
    sw.set_docker_auto_discover(m.get_docker_auto_discover());
    sw.set_docker_use_sudo(m.get_docker_use_sudo());
    sw.set_docker_export_meta(m.get_docker_export_meta());
    sw.set_show_cmd_bar(m.get_show_cmd_bar());
    sw.set_sync_upload_enabled(m.get_sync_upload_enabled());
    sw.set_term_cursor_color(m.get_term_cursor_color());
    sw.set_term_cursor_choice(m.get_term_cursor_choice());
    sw.set_term_cursor_color_hex(m.get_term_cursor_color_hex());
    sw.set_term_cursor_style(m.get_term_cursor_style());
    sw.set_term_font_index(m.get_term_font_index());
    sw.set_term_fonts(m.get_term_fonts());
    sw.set_ui_font_index(m.get_ui_font_index());
    sw.set_ui_fonts(m.get_ui_fonts());
    sw.set_update_check_enabled(m.get_update_check_enabled());
    sw.set_update_check_status(m.get_update_check_status());
    sw.set_update_check_error(m.get_update_check_error());
    sw.set_update_checking(m.get_update_checking());
    sw.set_update_channel(m.get_update_channel());
    sw.set_update_freq_labels(m.get_update_freq_labels());
    sw.set_update_freq_index(m.get_update_freq_index());
    sw.set_update_last_check(m.get_update_last_check());
    sw.set_update_proxy(m.get_update_proxy());
    sw.set_update_proxy_enabled(m.get_update_proxy_enabled());
    sw.set_webdav_accept_invalid_certs(m.get_webdav_accept_invalid_certs());
    sw.set_webdav_enabled(m.get_webdav_enabled());
    sw.set_webdav_password(m.get_webdav_password());
    sw.set_webdav_remote_path(m.get_webdav_remote_path());
    sw.set_webdav_status(m.get_webdav_status());
    sw.set_webdav_url(m.get_webdav_url());
    sw.set_webdav_username(m.get_webdav_username());
    sw.set_wsl_new_directory(m.get_wsl_new_directory());
    sw.set_wsl_profiles(m.get_wsl_profiles());
}

/// 设置窗口那 50 个"一行转发"回调的展开体。
///
/// 形状只有两种：`=>`（无返回值，44 个）与 `->`（把 `bool` 结果透传，6 个）。
/// 展开与原先手写的块逐块一致：闭包**外**克隆 weak（闭包不能捕获 `&SettingsWindow`）
/// → 升级失败早退 → `invoke_*` → 回灌 `Theme` / `Palette` 与回显型属性。
///
/// 两种形状不能互换，且都会在编译期暴露：`=>` 臂用在 `-> bool` 回调上是类型不匹配，
/// `->` 臂用在无返回值回调上会触发 `clippy::let_unit_value`（仓库是 `-D warnings`）。
macro_rules! forward {
    ($sw:ident, $m:ident, $s:ident, $on:ident => $invoke:ident, ($($a:ident),*)) => {{
        let $m = $m.clone();
        let $s = $sw.as_weak();
        $sw.$on(move |$($a),*| {
            let (Some($m), Some(sw)) = ($m.upgrade(), $s.upgrade()) else {
                return Default::default();
            };
            $m.$invoke($($a),*);
            sync_settings_theme(&$m, &sw);
            sync_settings_reflected(&$m, &sw);
        });
    }};
    ($sw:ident, $m:ident, $s:ident, $on:ident -> $invoke:ident, ($($a:ident),*)) => {{
        let $m = $m.clone();
        let $s = $sw.as_weak();
        $sw.$on(move |$($a),*| {
            let (Some($m), Some(sw)) = ($m.upgrade(), $s.upgrade()) else {
                return Default::default();
            };
            let out = $m.$invoke($($a),*);
            sync_settings_theme(&$m, &sw);
            sync_settings_reflected(&$m, &sw);
            out
        });
    }};
}

/// 50 个回调一行转发给主窗口（`invoke_*` 是 Slint 为回调生成的调用入口）。
///
/// 转发之后一律做两件事：① 回灌 `Theme` / `Palette`（按窗口各自实例，见 `sync_settings_theme`）；
/// ② 回灌**回显型**属性（`sync_settings_reflected`，例如光标色/主题色的选中态与当前方案名）——
/// 否则设置窗口里那些 `selected` / 回显绑定会一直停在开窗时的旧值（用户报的「推荐色点不中」）。
///
/// 有返回值的回调把结果透传；无返回值的**直接调用** —— `let` 绑 unit 会被 clippy 的
/// `let_unit_value` 拦下（仓库是 `-D warnings`）。
pub(super) fn wire_settings_window(m: &slint::Weak<AppWindow>, sw: &SettingsWindow) {
    SETTINGS_WEAK.with(|s| *s.borrow_mut() = Some(sw.as_weak()));
    forward!(sw, m, s, on_add_output_highlight_rule -> invoke_add_output_highlight_rule, (a0, a1, a2, a3, a4));
    forward!(sw, m, s, on_add_wsl_profile => invoke_add_wsl_profile, (a0, a1, a2));
    forward!(sw, m, s, on_check_update_now => invoke_check_update_now, ());
    forward!(sw, m, s, on_persist_wallpaper_overlay => invoke_persist_wallpaper_overlay, (a0));
    forward!(sw, m, s, on_preview_wallpaper_overlay => invoke_preview_wallpaper_overlay, (a0));
    forward!(sw, m, s, on_pick_wallpaper_file => invoke_pick_wallpaper_file, ());
    forward!(sw, m, s, on_pick_wsl_directory => invoke_pick_wsl_directory, ());
    forward!(sw, m, s, on_remove_output_highlight_rule => invoke_remove_output_highlight_rule, (a0));
    forward!(sw, m, s, on_remove_wsl_profile => invoke_remove_wsl_profile, (a0));
    forward!(sw, m, s, on_reset_page => invoke_reset_page, (a0));
    forward!(sw, m, s, on_save_webdav_settings => invoke_save_webdav_settings, (a0, a1, a2, a3, a4, a5));
    forward!(sw, m, s, on_set_animations_enabled => invoke_set_animations_enabled, (a0));
    forward!(sw, m, s, on_set_collapse_overview_default => invoke_set_collapse_overview_default, (a0));
    forward!(sw, m, s, on_set_collapse_sidebar_default => invoke_set_collapse_sidebar_default, (a0));
    forward!(sw, m, s, on_set_convert_eol => invoke_set_convert_eol, (a0));
    forward!(sw, m, s, on_set_download_always_ask => invoke_set_download_always_ask, (a0));
    forward!(sw, m, s, on_set_hide_special_partitions => invoke_set_hide_special_partitions, (a0));
    forward!(sw, m, s, on_set_json_format_output => invoke_set_json_format_output, (a0));
    forward!(sw, m, s, on_set_large_scrollback => invoke_set_large_scrollback, (a0));
    forward!(sw, m, s, on_set_mount_filter => invoke_set_mount_filter, (a0));
    forward!(sw, m, s, on_set_osc52_clipboard => invoke_set_osc52_clipboard, (a0));
    forward!(sw, m, s, on_set_output_highlight => invoke_set_output_highlight, (a0, a1));
    forward!(sw, m, s, on_set_output_highlight_rule_enabled => invoke_set_output_highlight_rule_enabled, (a0, a1));
    forward!(sw, m, s, on_set_ui_font_px => invoke_set_ui_font_px, (a0));
    forward!(sw, m, s, on_set_quick_commands_as_sidebar => invoke_set_quick_commands_as_sidebar, (a0));
    forward!(sw, m, s, on_set_renderer_mode => invoke_set_renderer_mode, (a0));
    forward!(sw, m, s, on_set_aggressive_memory_reclaim => invoke_set_aggressive_memory_reclaim, (a0));
    forward!(sw, m, s, on_set_scrollback_lines -> invoke_set_scrollback_lines, (a0));
    forward!(sw, m, s, on_set_sftp_follow_cd => invoke_set_sftp_follow_cd, (a0));
    forward!(sw, m, s, on_set_docker_auto_discover => invoke_set_docker_auto_discover, (a0));
    forward!(sw, m, s, on_set_docker_use_sudo => invoke_set_docker_use_sudo, (a0));
    forward!(sw, m, s, on_set_docker_export_meta => invoke_set_docker_export_meta, (a0));
    forward!(sw, m, s, on_set_show_cmd_bar => invoke_set_show_cmd_bar, (a0));
    forward!(sw, m, s, on_set_sync_upload_enabled => invoke_set_sync_upload_enabled, (a0));
    forward!(sw, m, s, on_set_term_cursor_color -> invoke_set_term_cursor_color, (a0));
    forward!(sw, m, s, on_set_term_cursor_preset => invoke_set_term_cursor_preset, (a0));
    forward!(sw, m, s, on_set_term_cursor_color_rgb -> invoke_set_term_cursor_color_rgb, (a0, a1, a2));
    forward!(sw, m, s, on_set_term_cursor_style => invoke_set_term_cursor_style, (a0));
    forward!(sw, m, s, on_set_term_font => invoke_set_term_font, (a0));
    forward!(sw, m, s, on_set_term_font_bold => invoke_set_term_font_bold, (a0));
    forward!(sw, m, s, on_set_term_font_size => invoke_set_term_font_size, (a0));
    forward!(sw, m, s, on_set_ui_font => invoke_set_ui_font, (a0));
    forward!(sw, m, s, on_upload_ui_font => invoke_upload_ui_font, ());
    forward!(sw, m, s, on_set_ui_scale => invoke_set_ui_scale, (a0));
    forward!(sw, m, s, on_set_accent -> invoke_set_accent, (a0));
    forward!(sw, m, s, on_set_accent_rgb -> invoke_set_accent_rgb, (a0, a1, a2));
    forward!(sw, m, s, on_set_appearance_mode => invoke_set_appearance_mode, (a0));
    forward!(sw, m, s, on_set_update_check_enabled => invoke_set_update_check_enabled, (a0));
    forward!(sw, m, s, on_set_update_channel => invoke_set_update_channel, (a0));
    forward!(sw, m, s, on_set_update_freq => invoke_set_update_freq, (a0));
    forward!(sw, m, s, on_set_update_proxy => invoke_set_update_proxy, (a0));
    forward!(sw, m, s, on_set_update_proxy_enabled => invoke_set_update_proxy_enabled, (a0));
    forward!(sw, m, s, on_set_wallpaper => invoke_set_wallpaper, (a0));
    forward!(sw, m, s, on_webdav_download => invoke_webdav_download, ());
    forward!(sw, m, s, on_webdav_upload => invoke_webdav_upload, ());
    // AI / MCP
    forward!(sw, m, s, on_set_mcp_enabled => invoke_set_mcp_enabled, (a0));
    forward!(sw, m, s, on_set_mcp_port -> invoke_set_mcp_port, (a0));
    forward!(sw, m, s, on_set_mcp_lan => invoke_set_mcp_lan, (a0));
    forward!(sw, m, s, on_toggle_mcp_iface => invoke_toggle_mcp_iface, (a0));
    forward!(sw, m, s, on_toggle_mcp_client_permission => invoke_toggle_mcp_client_permission, (a0, a1, a2));
    forward!(sw, m, s, on_copy_mcp_token => invoke_copy_mcp_token, ());
    forward!(sw, m, s, on_copy_mcp_json => invoke_copy_mcp_json, ());
    forward!(sw, m, s, on_regenerate_mcp_token => invoke_regenerate_mcp_token, ());
    forward!(sw, m, s, on_disconnect_mcp_client => invoke_disconnect_mcp_client, (a0));
    forward!(sw, m, s, on_set_mcp_pty_commands => invoke_set_mcp_pty_commands, (a0));
    forward!(sw, m, s, on_set_mcp_client_trusted => invoke_set_mcp_client_trusted, (a0, a1));
    forward!(sw, m, s, on_toggle_mcp_client_expanded => invoke_toggle_mcp_client_expanded, (a0));
    forward!(sw, m, s, on_forget_mcp_grant => invoke_forget_mcp_grant, (a0));
    forward!(sw, m, s, on_set_mcp_audit_enabled => invoke_set_mcp_audit_enabled, (a0));
    forward!(sw, m, s, on_set_mcp_audit_retention -> invoke_set_mcp_audit_retention, (a0));
    forward!(sw, m, s, on_open_mcp_log_dir => invoke_open_mcp_log_dir, ());
}

#[cfg(test)]
mod sync_guard_tests {
    use crate::app::contract_sources::{SETTINGS_WINDOW_RS, fn_body_in, mutable_theme_props};

    /// `Theme` 是**按窗口一份实例**，设置窗口靠 `sync_settings_theme` 逐项拷贝。
    /// 这份清单漏过两次（`accent-custom`、`panel-font`），所以用测试盯住：
    /// theme.slint 里每个 `in-out property` 都必须有对应的 setter，或在白名单里说明原因。
    #[test]
    fn settings_window_syncs_every_mutable_theme_property() {
        const ALLOWED_MISSING: &[&str] = &[
            // 终端专用 / 设置窗不做壁纸交叉淡化 / 阴影与焦点按窗口各自算
            "term-font-cjk",
            "wallpaper-prev",
            "wallpaper-fading",
            "wallpaper-fade-opacity",
            "spec-elev-root",
            "spec-elev-card",
            "spec-elev-pop",
            "window-focused",
        ];

        let body = fn_body_in(SETTINGS_WINDOW_RS, "sync_settings_theme");

        for prop in mutable_theme_props() {
            if ALLOWED_MISSING.contains(&prop.as_str()) {
                continue;
            }
            let setter = setter_name(&prop);
            assert!(
                body.contains(&format!("{setter}(")),
                "Theme 属性 {prop} 没有同步到设置窗口：在 sync_settings_theme 里补 {setter}(..)"
            );
        }
    }

    /// kebab-case → setter 名；两处根属性与 Theme 里同名属性不同名，单独映射。
    fn setter_name(prop: &str) -> String {
        match prop {
            "dark" => "set_dark_mode".to_string(),
            "wallpaper" => "set_wallpaper_img".to_string(),
            _ => format!("set_{}", prop.replace('-', "_")),
        }
    }
}
