//! 运行时偏好设置与窗口位置持久化
//!
//! 使用 Rune 的 `prefs::Prefs`（`%APPDATA%/Termax/prefs.json`，headless 时仅内存），
//! 与原版设置字段保持语义一致，同时保存窗口位置/尺寸。

use std::sync::{Arc, Mutex};

use rune::WindowPlacement;
use rune::prefs::Prefs;

/// `WindowPlacement` 的紧凑可序列化表示（Prefs 元组）
pub type SavedPlacement = (
    (i32, i32),
    (u32, u32),
    f64,
    bool,
    bool,
    Option<((i32, i32), (u32, u32))>,
);

pub const PLACEMENT_KEY: &str = "window.main";

pub fn encode_placement(p: WindowPlacement) -> SavedPlacement {
    (
        p.position,
        p.content_size,
        p.scale,
        p.maximized,
        p.full_screen,
        p.restore,
    )
}

pub fn decode_placement(s: SavedPlacement) -> WindowPlacement {
    WindowPlacement {
        position: s.0,
        content_size: s.1,
        scale: s.2,
        maximized: s.3,
        full_screen: s.4,
        restore: s.5,
        ..WindowPlacement::default()
    }
}

pub fn open_prefs() -> Arc<Mutex<Prefs>> {
    let prefs = if rune::is_headless() {
        Prefs::memory()
    } else {
        Prefs::open("Termax")
    };
    Arc::new(Mutex::new(prefs))
}

pub fn load_placement(prefs: &Prefs) -> Option<WindowPlacement> {
    prefs
        .get::<SavedPlacement>(PLACEMENT_KEY)
        .map(decode_placement)
}

/// 后台写入窗口位置，避免在 UI 帧循环里做磁盘 I/O
pub fn save_placement_async(prefs: Arc<Mutex<Prefs>>, placement: WindowPlacement) {
    let encoded = encode_placement(placement);
    let _ = rune::task::spawn("termax save placement", move || {
        let mut guard = prefs.lock().unwrap_or_else(|e| e.into_inner());
        if guard.is_persistent() {
            let _ = guard.set(PLACEMENT_KEY, &encoded);
        }
    });
}

/// 应用设置（持久化于 `prefs.json` 的 `settings.*` 键）
#[derive(Clone, Debug, PartialEq)]
pub struct AppSettings {
    // 通用
    pub locale: String,              // zh-CN / en-US
    pub ui_font_family: String,      // 空=默认 Inter
    pub app_theme: String,           // system / dark / light
    pub terminal_theme_dark: String, // termax / one-dark / dracula
    pub terminal_theme_light: String,
    pub remember_window_size: bool,
    pub confirm_tab_close: bool,
    pub debug_mode: bool,
    /// 侧栏宽度（140..400，原版 settingsStore.sidebarWidth）
    pub sidebar_width: f32,
    // 终端
    pub font_size: f32,                 // 10..24
    pub font_family: String,            // 空=默认等宽
    pub terminal_font_fallback: String, // 备用字体，空=无
    pub scrollback_lines: u32,          // 回滚缓冲区行数 500..50000
    pub scrollbar_style: String,        // visible / hidden / auto
    pub cursor_style: String,           // block / underline / bar
    pub cursor_blink: bool,
    pub copy_on_select: bool,
    pub right_click_action: String, // paste / copyPaste / none
    pub enable_web_links: bool,
    pub web_links_modifier: String, // none / ctrl
    pub local_shell_path: String,
    // 其它
    pub editor_command: String,
    pub download_path: String,
    pub auto_check_update: bool,
    // 自定义终端配色（主题选择「Custom」时生效，留空回退主题默认）
    pub custom_terminal_bg: String,
    pub custom_terminal_fg: String,
    pub custom_terminal_accent: String,
    pub custom_terminal_cursor: String,
    // 自定义 16 色 ANSI 调色板（逗号分隔的 16 个十六进制颜色，留空使用主题默认）
    pub custom_terminal_ansi: String,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            locale: "zh-CN".into(),
            ui_font_family: String::new(),
            app_theme: "dark".into(),
            terminal_theme_dark: "termax".into(),
            terminal_theme_light: "termax".into(),
            remember_window_size: true,
            confirm_tab_close: false,
            debug_mode: false,
            sidebar_width: 220.0,
            font_size: 14.0,
            font_family: String::new(),
            terminal_font_fallback: String::new(),
            scrollback_lines: 5000,
            scrollbar_style: "auto".into(),
            cursor_style: "block".into(),
            cursor_blink: true,
            copy_on_select: false,
            right_click_action: "paste".into(),
            enable_web_links: true,
            web_links_modifier: "ctrl".into(),
            local_shell_path: String::new(),
            editor_command: String::new(),
            download_path: String::new(),
            auto_check_update: false,
            custom_terminal_bg: String::new(),
            custom_terminal_fg: String::new(),
            custom_terminal_accent: String::new(),
            custom_terminal_cursor: String::new(),
            custom_terminal_ansi: String::new(),
        }
    }
}

const K_LOCALE: &str = "settings.locale";
const K_UI_FONT: &str = "settings.uiFontFamily";
const K_APP_THEME: &str = "settings.appTheme";
const K_THEME_DARK: &str = "settings.terminalThemeDark";
const K_THEME_LIGHT: &str = "settings.terminalThemeLight";
const K_REMEMBER: &str = "settings.rememberWindowSize";
const K_CONFIRM_CLOSE: &str = "settings.confirmTabClose";
const K_DEBUG: &str = "settings.debugMode";
const K_SIDEBAR_WIDTH: &str = "settings.sidebarWidth";
const K_FONT_SIZE: &str = "settings.fontSize";
const K_FONT_FAMILY: &str = "settings.terminalFont";
const K_FONT_FALLBACK: &str = "settings.terminalFontFallback";
const K_SCROLLBACK: &str = "settings.scrollbackLines";
const K_SCROLLBAR: &str = "settings.scrollbarStyle";
const K_CURSOR_STYLE: &str = "settings.cursorStyle";
const K_CURSOR_BLINK: &str = "settings.cursorBlink";
const K_COPY_ON_SELECT: &str = "settings.copyOnSelect";
const K_RIGHT_CLICK: &str = "settings.rightClickAction";
const K_WEB_LINKS: &str = "settings.enableWebLinks";
const K_WEB_LINKS_MOD: &str = "settings.webLinksModifier";
const K_LOCAL_SHELL: &str = "settings.localShellPath";
const K_EDITOR: &str = "settings.editorCommand";
const K_DOWNLOAD: &str = "settings.downloadPath";
const K_AUTO_UPDATE: &str = "settings.autoCheckUpdate";
const K_CUSTOM_BG: &str = "settings.customTerminalBg";
const K_CUSTOM_FG: &str = "settings.customTerminalFg";
const K_CUSTOM_ACCENT: &str = "settings.customTerminalAccent";
const K_CUSTOM_CURSOR: &str = "settings.customTerminalCursor";
const K_CUSTOM_ANSI: &str = "settings.customTerminalAnsi";

impl AppSettings {
    pub fn load(prefs: &Prefs) -> Self {
        let d = Self::default();
        Self {
            locale: prefs.get::<String>(K_LOCALE).unwrap_or(d.locale),
            ui_font_family: prefs.get::<String>(K_UI_FONT).unwrap_or(d.ui_font_family),
            app_theme: prefs.get::<String>(K_APP_THEME).unwrap_or(d.app_theme),
            terminal_theme_dark: prefs
                .get::<String>(K_THEME_DARK)
                .unwrap_or(d.terminal_theme_dark),
            terminal_theme_light: prefs
                .get::<String>(K_THEME_LIGHT)
                .unwrap_or(d.terminal_theme_light),
            remember_window_size: prefs
                .get::<bool>(K_REMEMBER)
                .unwrap_or(d.remember_window_size),
            confirm_tab_close: prefs
                .get::<bool>(K_CONFIRM_CLOSE)
                .unwrap_or(d.confirm_tab_close),
            debug_mode: prefs.get::<bool>(K_DEBUG).unwrap_or(d.debug_mode),
            sidebar_width: prefs
                .get::<f32>(K_SIDEBAR_WIDTH)
                .unwrap_or(d.sidebar_width)
                .clamp(140.0, 400.0),
            font_size: prefs
                .get::<f32>(K_FONT_SIZE)
                .unwrap_or(d.font_size)
                .clamp(10.0, 24.0),
            font_family: prefs.get::<String>(K_FONT_FAMILY).unwrap_or(d.font_family),
            terminal_font_fallback: prefs
                .get::<String>(K_FONT_FALLBACK)
                .unwrap_or(d.terminal_font_fallback),
            scrollback_lines: prefs
                .get::<u32>(K_SCROLLBACK)
                .unwrap_or(d.scrollback_lines)
                .clamp(500, 50000),
            scrollbar_style: prefs
                .get::<String>(K_SCROLLBAR)
                .unwrap_or(d.scrollbar_style),
            cursor_style: prefs
                .get::<String>(K_CURSOR_STYLE)
                .unwrap_or(d.cursor_style),
            cursor_blink: prefs.get::<bool>(K_CURSOR_BLINK).unwrap_or(d.cursor_blink),
            copy_on_select: prefs
                .get::<bool>(K_COPY_ON_SELECT)
                .unwrap_or(d.copy_on_select),
            right_click_action: prefs
                .get::<String>(K_RIGHT_CLICK)
                .unwrap_or(d.right_click_action),
            enable_web_links: prefs.get::<bool>(K_WEB_LINKS).unwrap_or(d.enable_web_links),
            web_links_modifier: prefs
                .get::<String>(K_WEB_LINKS_MOD)
                .unwrap_or(d.web_links_modifier),
            local_shell_path: prefs
                .get::<String>(K_LOCAL_SHELL)
                .unwrap_or(d.local_shell_path),
            editor_command: prefs.get::<String>(K_EDITOR).unwrap_or(d.editor_command),
            download_path: prefs.get::<String>(K_DOWNLOAD).unwrap_or(d.download_path),
            auto_check_update: prefs
                .get::<bool>(K_AUTO_UPDATE)
                .unwrap_or(d.auto_check_update),
            custom_terminal_bg: prefs
                .get::<String>(K_CUSTOM_BG)
                .unwrap_or(d.custom_terminal_bg),
            custom_terminal_fg: prefs
                .get::<String>(K_CUSTOM_FG)
                .unwrap_or(d.custom_terminal_fg),
            custom_terminal_accent: prefs
                .get::<String>(K_CUSTOM_ACCENT)
                .unwrap_or(d.custom_terminal_accent),
            custom_terminal_cursor: prefs
                .get::<String>(K_CUSTOM_CURSOR)
                .unwrap_or(d.custom_terminal_cursor),
            custom_terminal_ansi: prefs
                .get::<String>(K_CUSTOM_ANSI)
                .unwrap_or(d.custom_terminal_ansi),
        }
    }

    pub fn save(&self, prefs: &Arc<Mutex<Prefs>>) {
        let mut guard = prefs.lock().unwrap_or_else(|e| e.into_inner());
        let set = |key: &str, result: Result<(), rune::prefs::PrefsError>| {
            if let Err(e) = result {
                log::warn!("[prefs] 保存 {key} 失败: {e}");
            }
        };
        set(K_LOCALE, guard.set(K_LOCALE, &self.locale));
        set(K_UI_FONT, guard.set(K_UI_FONT, &self.ui_font_family));
        set(K_APP_THEME, guard.set(K_APP_THEME, &self.app_theme));
        set(
            K_THEME_DARK,
            guard.set(K_THEME_DARK, &self.terminal_theme_dark),
        );
        set(
            K_THEME_LIGHT,
            guard.set(K_THEME_LIGHT, &self.terminal_theme_light),
        );
        set(
            K_REMEMBER,
            guard.set(K_REMEMBER, &self.remember_window_size),
        );
        set(
            K_CONFIRM_CLOSE,
            guard.set(K_CONFIRM_CLOSE, &self.confirm_tab_close),
        );
        set(K_DEBUG, guard.set(K_DEBUG, &self.debug_mode));
        set(
            K_SIDEBAR_WIDTH,
            guard.set(K_SIDEBAR_WIDTH, &self.sidebar_width),
        );
        set(K_FONT_SIZE, guard.set(K_FONT_SIZE, &self.font_size));
        set(K_FONT_FAMILY, guard.set(K_FONT_FAMILY, &self.font_family));
        set(
            K_FONT_FALLBACK,
            guard.set(K_FONT_FALLBACK, &self.terminal_font_fallback),
        );
        set(
            K_SCROLLBACK,
            guard.set(K_SCROLLBACK, &self.scrollback_lines),
        );
        set(K_SCROLLBAR, guard.set(K_SCROLLBAR, &self.scrollbar_style));
        set(
            K_CURSOR_STYLE,
            guard.set(K_CURSOR_STYLE, &self.cursor_style),
        );
        set(
            K_CURSOR_BLINK,
            guard.set(K_CURSOR_BLINK, &self.cursor_blink),
        );
        set(
            K_COPY_ON_SELECT,
            guard.set(K_COPY_ON_SELECT, &self.copy_on_select),
        );
        set(
            K_RIGHT_CLICK,
            guard.set(K_RIGHT_CLICK, &self.right_click_action),
        );
        set(K_WEB_LINKS, guard.set(K_WEB_LINKS, &self.enable_web_links));
        set(
            K_WEB_LINKS_MOD,
            guard.set(K_WEB_LINKS_MOD, &self.web_links_modifier),
        );
        set(
            K_LOCAL_SHELL,
            guard.set(K_LOCAL_SHELL, &self.local_shell_path),
        );
        set(K_EDITOR, guard.set(K_EDITOR, &self.editor_command));
        set(K_DOWNLOAD, guard.set(K_DOWNLOAD, &self.download_path));
        set(
            K_AUTO_UPDATE,
            guard.set(K_AUTO_UPDATE, &self.auto_check_update),
        );
        set(
            K_CUSTOM_BG,
            guard.set(K_CUSTOM_BG, &self.custom_terminal_bg),
        );
        set(
            K_CUSTOM_FG,
            guard.set(K_CUSTOM_FG, &self.custom_terminal_fg),
        );
        set(
            K_CUSTOM_ACCENT,
            guard.set(K_CUSTOM_ACCENT, &self.custom_terminal_accent),
        );
        set(
            K_CUSTOM_CURSOR,
            guard.set(K_CUSTOM_CURSOR, &self.custom_terminal_cursor),
        );
        set(
            K_CUSTOM_ANSI,
            guard.set(K_CUSTOM_ANSI, &self.custom_terminal_ansi),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settings_roundtrip_through_memory_prefs() {
        let settings = AppSettings {
            locale: "en-US".into(),
            font_size: 18.0,
            terminal_theme_dark: "dracula".into(),
            copy_on_select: true,
            local_shell_path: "/bin/zsh".into(),
            terminal_font_fallback: "Cascadia Mono".into(),
            ui_font_family: "Inter".into(),
            scrollback_lines: 8000,
            scrollbar_style: "visible".into(),
            custom_terminal_bg: "#101010".into(),
            custom_terminal_fg: "#e0e0e0".into(),
            custom_terminal_accent: "#00aa88".into(),
            custom_terminal_cursor: "#ffcc00".into(),
            custom_terminal_ansi: "#000000,#ff0000".into(),
            ..AppSettings::default()
        };
        let prefs = Arc::new(Mutex::new(Prefs::memory()));
        settings.save(&prefs);
        let loaded = AppSettings::load(&prefs.lock().unwrap());
        assert_eq!(loaded.locale, "en-US");
        assert_eq!(loaded.font_size, 18.0);
        assert_eq!(loaded.terminal_theme_dark, "dracula");
        assert!(loaded.copy_on_select);
        assert_eq!(loaded.local_shell_path, "/bin/zsh");
        assert_eq!(loaded.terminal_font_fallback, "Cascadia Mono");
        assert_eq!(loaded.ui_font_family, "Inter");
        assert_eq!(loaded.scrollback_lines, 8000);
        assert_eq!(loaded.scrollbar_style, "visible");
        assert_eq!(loaded.custom_terminal_bg, "#101010");
        assert_eq!(loaded.custom_terminal_fg, "#e0e0e0");
        assert_eq!(loaded.custom_terminal_accent, "#00aa88");
        assert_eq!(loaded.custom_terminal_cursor, "#ffcc00");
        assert_eq!(loaded.custom_terminal_ansi, "#000000,#ff0000");
    }

    #[test]
    fn placement_roundtrip_preserves_geometry() {
        let p = WindowPlacement {
            position: (120, 80),
            content_size: (1100, 720),
            scale: 1.5,
            maximized: true,
            full_screen: false,
            restore: Some(((10, 20), (900, 600))),
            ..WindowPlacement::default()
        };
        let decoded = decode_placement(encode_placement(p));
        assert_eq!(decoded.position, (120, 80));
        assert_eq!(decoded.content_size, (1100, 720));
        assert!((decoded.scale - 1.5).abs() < 1e-9);
        assert!(decoded.maximized);
        assert_eq!(decoded.restore, Some(((10, 20), (900, 600))));
    }
}
