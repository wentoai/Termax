//! 主题系统：应用 UI 配色 + 终端 ANSI 调色板
//!
//! 1:1 对齐原版主题的 CSS 变量 token
//! （含 rgba 半透明 hover/active/muted 值），终端调色板由这些 token 派生。

use crate::terminal::TermPalette;

pub const THEMES: [(&str, &str); 4] = [
    ("termax", "Termax"),
    ("one-dark", "One Dark"),
    ("dracula", "Dracula"),
    ("custom", "Custom"),
];

pub fn hex(s: &str) -> rune::Color {
    rune::hex(s).unwrap_or(rune::Color::WHITE)
}

/// 解析原版 CSS 颜色 token（`#rrggbb` 或 `rgba(r,g,b,a)`）
pub fn token_color(s: &str) -> rune::Color {
    let s = s.trim();
    if let Some(inner) = s.strip_prefix("rgba(").and_then(|v| v.strip_suffix(')')) {
        let parts: Vec<&str> = inner.split(',').map(|p| p.trim()).collect();
        if parts.len() == 4 {
            let r = parts[0].parse::<u8>().unwrap_or(0);
            let g = parts[1].parse::<u8>().unwrap_or(0);
            let b = parts[2].parse::<u8>().unwrap_or(0);
            let a = parts[3].parse::<f32>().unwrap_or(1.0);
            return rune::Color::srgb_u8(r, g, b).alpha(a);
        }
    }
    hex(s)
}

/// 根据 `app_theme`（system/dark/light）与系统偏好解析是否使用深色
pub fn resolve_dark(mode: &str, system_dark: bool) -> bool {
    match mode {
        "dark" => true,
        "light" => false,
        _ => system_dark,
    }
}

/// 当前生效的终端主题 id
pub fn effective_theme_id<'a>(
    app_theme: &str,
    terminal_dark: &'a str,
    terminal_light: &'a str,
    system_dark: bool,
) -> &'a str {
    if resolve_dark(app_theme, system_dark) {
        terminal_dark
    } else {
        terminal_light
    }
}

#[derive(Clone, Copy)]
pub struct UiColors {
    pub bg_base: rune::Color,
    pub bg_surface: rune::Color,
    pub bg_elevated: rune::Color,
    pub bg_hover: rune::Color,
    pub bg_active: rune::Color,
    pub bg_overlay: rune::Color,
    pub text: rune::Color,
    pub text_secondary: rune::Color,
    pub text_tertiary: rune::Color,
    pub text_link: rune::Color,
    pub accent: rune::Color,
    pub accent_hover: rune::Color,
    pub accent_muted: rune::Color,
    /// 原版 `--tx-border-light`（浅边框）
    pub border: rune::Color,
    /// 原版 `--tx-border-default`
    pub border_default: rune::Color,
    /// 原版 `--tx-border-focus`
    pub border_focus: rune::Color,
    pub green: rune::Color,
    pub red: rune::Color,
    pub yellow: rune::Color,
    pub magenta: rune::Color,
    pub cyan: rune::Color,
    pub orange: rune::Color,
    /// 阴影颜色 token（偏移/模糊见 `tokens::shadow`）
    pub shadow_sm: rune::Color,
    pub shadow_md: rune::Color,
    pub shadow_lg: rune::Color,
    /// 终端光标颜色（自定义配色可覆盖）
    pub term_cursor: Option<rune::Color>,
    /// 自定义 16 色 ANSI 覆盖（None 使用主题默认）
    pub term_ansi_override: [Option<rune::Color>; 16],
}

fn shadow_alphas(theme: &str, dark: bool) -> (f32, f32, f32) {
    if !dark {
        (0.04, 0.06, 0.10)
    } else {
        match theme {
            "one-dark" | "dracula" => (0.30, 0.35, 0.45),
            _ => (0.20, 0.25, 0.30),
        }
    }
}

struct Raw {
    bg_base: &'static str,
    bg_surface: &'static str,
    bg_elevated: &'static str,
    bg_hover: &'static str,
    bg_active: &'static str,
    bg_overlay: &'static str,
    text: &'static str,
    text_secondary: &'static str,
    text_tertiary: &'static str,
    text_link: &'static str,
    accent: &'static str,
    accent_hover: &'static str,
    accent_muted: &'static str,
    border_light: &'static str,
    border_default: &'static str,
    border_focus: &'static str,
    green: &'static str,
    red: &'static str,
    yellow: &'static str,
    magenta: &'static str,
    cyan: &'static str,
    orange: &'static str,
}

fn raw(theme: &str, dark: bool) -> Raw {
    match (theme, dark) {
        ("one-dark", false) => Raw {
            bg_base: "#fafafa",
            bg_surface: "#f0f0f0",
            bg_elevated: "#ffffff",
            bg_hover: "rgba(0,0,0,0.04)",
            bg_active: "rgba(0,0,0,0.08)",
            bg_overlay: "rgba(0,0,0,0.5)",
            text: "#383a42",
            text_secondary: "#696c77",
            text_tertiary: "#9d9d9f",
            text_link: "#4078f2",
            accent: "#4078f2",
            accent_hover: "#2a5db0",
            accent_muted: "rgba(64,120,242,0.10)",
            border_light: "#e0e0e0",
            border_default: "#c0c0c0",
            border_focus: "#4078f2",
            green: "#50a14f",
            red: "#e45649",
            yellow: "#c18401",
            magenta: "#a626a4",
            cyan: "#0184bc",
            orange: "#d75f00",
        },
        ("one-dark", true) => Raw {
            bg_base: "#1e2229",
            bg_surface: "#282c34",
            bg_elevated: "#2c313a",
            bg_hover: "rgba(255,255,255,0.06)",
            bg_active: "rgba(255,255,255,0.10)",
            bg_overlay: "rgba(0,0,0,0.65)",
            text: "#abb2bf",
            text_secondary: "#828997",
            text_tertiary: "#5c6370",
            text_link: "#528bff",
            accent: "#528bff",
            accent_hover: "#78a4ff",
            accent_muted: "rgba(82,139,255,0.12)",
            border_light: "#3a3f4b",
            border_default: "#4b5263",
            border_focus: "#528bff",
            green: "#98c379",
            red: "#e06c75",
            yellow: "#d19a66",
            magenta: "#c678dd",
            cyan: "#56b6c2",
            orange: "#d19a66",
        },
        ("dracula", false) => Raw {
            bg_base: "#faf8f5",
            bg_surface: "#f0ece4",
            bg_elevated: "#ffffff",
            bg_hover: "rgba(0,0,0,0.04)",
            bg_active: "rgba(0,0,0,0.08)",
            bg_overlay: "rgba(0,0,0,0.5)",
            text: "#3d3c40",
            text_secondary: "#6c6b70",
            text_tertiary: "#9a99a0",
            text_link: "#6272a4",
            accent: "#bd93f9",
            accent_hover: "#a679f0",
            accent_muted: "rgba(189,147,249,0.12)",
            border_light: "#e2ddd0",
            border_default: "#cbc6b8",
            border_focus: "#bd93f9",
            green: "#50fa7b",
            red: "#ff5555",
            yellow: "#f1fa8c",
            magenta: "#ff79c6",
            cyan: "#8be9fd",
            orange: "#ffb86c",
        },
        ("dracula", true) => Raw {
            bg_base: "#282a36",
            bg_surface: "#21222c",
            bg_elevated: "#2c2e3e",
            bg_hover: "rgba(255,255,255,0.06)",
            bg_active: "rgba(255,255,255,0.10)",
            bg_overlay: "rgba(0,0,0,0.65)",
            text: "#f8f8f2",
            text_secondary: "#c2c2b8",
            text_tertiary: "#8c8c82",
            text_link: "#bd93f9",
            accent: "#bd93f9",
            accent_hover: "#d6acff",
            accent_muted: "rgba(189,147,249,0.12)",
            border_light: "#3e4050",
            border_default: "#525468",
            border_focus: "#bd93f9",
            green: "#50fa7b",
            red: "#ff5555",
            yellow: "#f1fa8c",
            magenta: "#ff79c6",
            cyan: "#8be9fd",
            orange: "#ffb86c",
        },
        (_, false) => Raw {
            bg_base: "#FFFFFF",
            bg_surface: "#FAFAFD",
            bg_elevated: "#FFFFFF",
            bg_hover: "rgba(0,0,0,0.04)",
            bg_active: "rgba(9,105,218,0.10)",
            bg_overlay: "rgba(0,0,0,0.4)",
            text: "#202020",
            text_secondary: "#606060",
            text_tertiary: "#999999",
            text_link: "#0969da",
            accent: "#0969da",
            accent_hover: "#0550ae",
            accent_muted: "rgba(9,105,218,0.10)",
            border_light: "#E4E5E6",
            border_default: "#D8D8D8",
            border_focus: "#0969da",
            green: "#587C0C",
            red: "#AD0707",
            yellow: "#667309",
            magenta: "#8250DF",
            cyan: "#0A3069",
            orange: "#953800",
        },
        (_, true) => Raw {
            bg_base: "#121314",
            bg_surface: "#191A1B",
            bg_elevated: "#202122",
            bg_hover: "rgba(255,255,255,0.05)",
            bg_active: "rgba(47,129,247,0.15)",
            bg_overlay: "rgba(0,0,0,0.6)",
            text: "#BFBFBF",
            text_secondary: "#8C8C8C",
            text_tertiary: "#555555",
            text_link: "#2f81f7",
            accent: "#2f81f7",
            accent_hover: "#58a6ff",
            accent_muted: "rgba(47,129,247,0.12)",
            border_light: "#2A2B2C",
            border_default: "#333536",
            border_focus: "#2f81f7",
            green: "#73C991",
            red: "#F48771",
            yellow: "#E5BA7D",
            magenta: "#D2A8FF",
            cyan: "#A5D6FF",
            orange: "#FFA657",
        },
    }
}

impl UiColors {
    pub fn new(theme: &str, dark: bool) -> Self {
        let r = raw(theme, dark);
        let (s_sm, s_md, s_lg) = shadow_alphas(theme, dark);
        Self {
            bg_base: token_color(r.bg_base),
            bg_surface: token_color(r.bg_surface),
            bg_elevated: token_color(r.bg_elevated),
            bg_hover: token_color(r.bg_hover),
            bg_active: token_color(r.bg_active),
            bg_overlay: token_color(r.bg_overlay),
            text: token_color(r.text),
            text_secondary: token_color(r.text_secondary),
            text_tertiary: token_color(r.text_tertiary),
            text_link: token_color(r.text_link),
            accent: token_color(r.accent),
            accent_hover: token_color(r.accent_hover),
            accent_muted: token_color(r.accent_muted),
            border: token_color(r.border_light),
            border_default: token_color(r.border_default),
            border_focus: token_color(r.border_focus),
            green: token_color(r.green),
            red: token_color(r.red),
            yellow: token_color(r.yellow),
            magenta: token_color(r.magenta),
            cyan: token_color(r.cyan),
            orange: token_color(r.orange),
            shadow_sm: rune::Color::BLACK.alpha(s_sm),
            shadow_md: rune::Color::BLACK.alpha(s_md),
            shadow_lg: rune::Color::BLACK.alpha(s_lg),
            term_cursor: None,
            term_ansi_override: [None; 16],
        }
    }

    /// 应用「自定义」主题的终端配色覆盖（十六进制颜色，留空或非法值保持主题默认）
    pub fn apply_terminal_overrides(&mut self, bg: &str, fg: &str, accent: &str, cursor: &str) {
        let parse = |raw: &str| -> Option<rune::Color> {
            let t = raw.trim();
            if t.is_empty() {
                return None;
            }
            if t.starts_with('#') {
                rune::hex(t)
            } else {
                rune::hex(&format!("#{t}"))
            }
        };
        if let Some(color) = parse(bg) {
            self.bg_elevated = color;
        }
        if let Some(color) = parse(fg) {
            self.text = color;
        }
        if let Some(color) = parse(accent) {
            self.accent = color;
            self.accent_hover = color;
            self.accent_muted = color.alpha(0.12);
        }
        if let Some(color) = parse(cursor) {
            self.term_cursor = Some(color);
        }
    }

    /// 应用自定义 16 色 ANSI 调色板（逗号分隔十六进制，空项使用主题默认）
    pub fn apply_terminal_ansi(&mut self, spec: &str) {
        let parse = |raw: &str| -> Option<rune::Color> {
            let t = raw.trim();
            if t.is_empty() {
                return None;
            }
            if t.starts_with('#') {
                rune::hex(t)
            } else {
                rune::hex(&format!("#{t}"))
            }
        };
        let tokens: Vec<&str> = spec.split(',').collect();
        let mut out = [None; 16];
        for (i, slot) in out.iter_mut().enumerate() {
            if let Some(tok) = tokens.get(i) {
                *slot = parse(tok);
            }
        }
        self.term_ansi_override = out;
    }

    /// 由 UI token 派生终端 ANSI 调色板（对齐原 Termax 从 CSS 变量读取颜色的规则）
    pub fn term_palette(&self, version: u64) -> TermPalette {
        let mut ansi = [
            self.bg_surface,     // black
            self.red,            // red
            self.green,          // green
            self.yellow,         // yellow
            self.accent,         // blue
            self.magenta,        // magenta
            self.cyan,           // cyan
            self.text_secondary, // white
            self.border_default, // bright black (原版 --tx-border-default)
            self.red,            // bright red
            self.green,          // bright green
            self.yellow,         // bright yellow
            self.accent_hover,   // bright blue
            self.magenta,        // bright magenta
            self.cyan,           // bright cyan
            self.text,           // bright white
        ];
        for (i, slot) in ansi.iter_mut().enumerate() {
            if let Some(color) = self.term_ansi_override[i] {
                *slot = color;
            }
        }
        TermPalette {
            fg: self.text,
            bg: self.bg_elevated,
            cursor: self.term_cursor.unwrap_or(self.accent),
            selection: self.accent_muted,
            ansi,
            version,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn custom_terminal_overrides_apply_and_invalid_values_fall_back() {
        let before = UiColors::new("custom", true);
        let mut c = UiColors::new("custom", true);
        c.apply_terminal_overrides("#112233", "445566", "#ff0000", "not-a-color");
        assert_eq!(c.bg_elevated, hex("#112233"));
        assert_eq!(c.text, hex("#445566"));
        assert_eq!(c.accent, hex("#ff0000"));
        assert_eq!(c.accent_hover, hex("#ff0000"));
        assert!(c.term_cursor.is_none());
        assert_ne!(before.bg_elevated, c.bg_elevated);

        let palette = c.term_palette(1);
        assert_eq!(palette.bg, hex("#112233"));
        assert_eq!(palette.fg, hex("#445566"));
        assert_eq!(palette.cursor, hex("#ff0000"));

        c.apply_terminal_overrides("", "", "", "#00ff88");
        assert_eq!(c.term_cursor, Some(hex("#00ff88")));
        assert_eq!(c.term_palette(1).cursor, hex("#00ff88"));
        // 空字符串不会清空之前已生效的覆盖值
        assert_eq!(c.bg_elevated, hex("#112233"));
    }

    #[test]
    fn custom_ansi_palette_overrides_and_falls_back() {
        let mut c = UiColors::new("custom", true);
        let default_palette = c.term_palette(1);
        c.apply_terminal_ansi("#010203, , #aabbcc, invalid");
        let palette = c.term_palette(1);
        assert_eq!(palette.ansi[0], hex("#010203"));
        assert_eq!(palette.ansi[1], default_palette.ansi[1]);
        assert_eq!(palette.ansi[2], hex("#aabbcc"));
        assert_eq!(palette.ansi[3], default_palette.ansi[3]);
        assert_eq!(palette.ansi[15], default_palette.ansi[15]);
    }

    #[test]
    fn theme_tokens_match_original_values() {
        let t = UiColors::new("termax", true);
        assert_eq!(t.bg_base, hex("#121314"));
        assert_eq!(t.bg_elevated, hex("#202122"));
        assert_eq!(t.text, hex("#BFBFBF"));
        assert_eq!(t.border, hex("#2A2B2C"));
        assert_eq!(t.border_default, hex("#333536"));
        assert_eq!(t.bg_overlay, rune::Color::BLACK.alpha(0.6));
        let t = UiColors::new("termax", false);
        assert_eq!(t.accent, hex("#0969da"));
        assert_eq!(t.border_default, hex("#D8D8D8"));
    }
}
