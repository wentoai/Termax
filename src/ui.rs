//! 主界面外壳：1:1 对齐原版 TitleBar / Sidebar / StatusBar / Splash
//!
//! 视觉规格来自原版 `src/app/TitleBar.tsx`、`Sidebar.tsx`、`StatusBar.tsx`、
//! `Splash.tsx` 与 `src/components/ui/button.tsx`，图标复用原版 Solar 图标集。

use rune::tok::type_::{BODY, LABEL, TITLE};
use rune::{
    Color, Cursor, Cx, El, Phase, ScrollSpec, TextEdit, TextStyle, Tx, col, el, icon, row, text,
};

use crate::app::{ConnStatus, MobilePage, ModalKind, SettingsTab, SidebarMenuTarget, State};
use crate::icons;
use crate::theme::UiColors;
use crate::tokens;

pub mod input;

const FONT_UI_12: f32 = 12.0;

fn ui_font(size: f32, weight: f32) -> TextStyle {
    TextStyle::new(size, weight)
}

mod main_area;
mod menus;
mod mobile;
mod modal;
mod sidebar;
mod statusbar;
mod titlebar;
mod widgets;

pub(crate) use main_area::*;
pub(crate) use menus::*;
pub(crate) use mobile::*;
pub(crate) use modal::*;
pub(crate) use sidebar::*;
pub(crate) use statusbar::*;
pub(crate) use titlebar::*;
pub(crate) use widgets::*;
