//! 应用层公共类型：连接状态、分屏、标签页、弹窗与拖拽状态。

use super::*;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ConnStatus {
    Connecting,
    Connected,
    Disconnected,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SplitDirection {
    Horizontal, // 左右分屏
    Vertical,   // 上下分屏
}

#[derive(Clone)]
pub struct SplitState {
    pub direction: SplitDirection,
    pub left_tab_id: String,
    pub right_tab_id: String,
}

pub struct TerminalTab {
    pub id: String,
    pub title: String,
    pub status: ConnStatus,
    pub config: Option<ConnectionConfig>,
    pub core: Arc<Mutex<TermCore>>,
    pub renderer: RefCell<TermRenderer>,
    pub tx: Option<TermTx>,
    pub cols: u16,
    pub rows: u16,
    pub sel_anchor: Option<(u16, u16)>,
    pub last_w: f32,
    pub last_h: f32,
    /// 本地/ WSL 会话的重连信息
    pub local_path: Option<String>,
    pub wsl_distro: Option<String>,
}

pub struct ConnForm {
    pub name: TextEdit,
    pub host: TextEdit,
    pub port: TextEdit,
    pub username: TextEdit,
    pub password: TextEdit,
    pub error: Option<String>,
}

impl ConnForm {
    pub fn fresh() -> Self {
        Self {
            name: TextEdit::new(""),
            host: TextEdit::new(""),
            port: TextEdit::new("22"),
            username: TextEdit::new("root"),
            password: TextEdit::new(""),
            error: None,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum PickerTarget {
    Locale,
    AppTheme,
    TerminalThemeDark,
    TerminalThemeLight,
    FontFamily,
    FontFallback,
    UiFont,
    ScrollbarStyle,
    CursorStyle,
    RightClickAction,
    WebLinksModifier,
    LocalShell,
    Credential,
    ForwardConfig,
    BastionCredential,
    SftpConfig,
}

pub struct PickerState {
    pub title: String,
    pub options: Vec<(String, String)>, // (value, label)
    pub current: String,
    pub target: PickerTarget,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TabDragState {
    pub id: String,
    /// 目标插入缝隙（0..=tabs.len()，表示插到第 target_gap 个标签之前）
    pub target_gap: usize,
}

#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub enum MobilePage {
    #[default]
    Sessions,
    Terminal,
}

/// 关闭标签确认请求（单个 / 关闭其他 / 关闭右侧）
#[derive(Clone, Debug)]
pub enum CloseRequest {
    Tab(String),
    Others(String),
    Right(String),
}

/// 侧栏右键菜单目标（连接项 / 分组头）
#[derive(Clone, Debug)]
pub enum SidebarMenuTarget {
    Connection(String),
    Group(String),
    Credential(String),
}

/// 模态窗口形态（用于拖拽移动与边缘缩放）
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ModalKind {
    Settings,
    ConnForm,
    Credential,
}

impl ModalKind {
    pub fn default_frame(self) -> ModalFrame {
        match self {
            ModalKind::Settings => ModalFrame::new(620.0, 560.0),
            ModalKind::ConnForm => ModalFrame::new(600.0, 500.0),
            ModalKind::Credential => ModalFrame::new(600.0, 500.0),
        }
    }

    pub fn min_size(self) -> (f32, f32) {
        match self {
            ModalKind::Settings => (480.0, 480.0),
            ModalKind::ConnForm | ModalKind::Credential => (400.0, 400.0),
        }
    }

    pub fn key_prefix(self) -> &'static str {
        match self {
            ModalKind::Settings => "settings",
            ModalKind::ConnForm => "conn-form",
            ModalKind::Credential => "credentials",
        }
    }
}

/// 模态窗口位置与尺寸（left/top 为 None 时保持默认居中）
#[derive(Clone, Copy, Debug)]
pub struct ModalFrame {
    pub left: Option<f32>,
    pub top: Option<f32>,
    pub w: f32,
    pub h: f32,
}

impl ModalFrame {
    pub fn new(w: f32, h: f32) -> Self {
        Self {
            left: None,
            top: None,
            w,
            h,
        }
    }

    /// 计算实际原点：未拖拽时按视口居中，并确保窗口尽量留在视口内
    pub fn clamped_origin(&self, viewport_w: f32, viewport_h: f32) -> (f32, f32) {
        let max_x = (viewport_w - self.w).max(0.0);
        let max_y = (viewport_h - self.h).max(0.0);
        let (x, y) = match (self.left, self.top) {
            (Some(l), Some(t)) => (l, t),
            _ => ((viewport_w - self.w) * 0.5, (viewport_h - self.h) * 0.5),
        };
        (x.clamp(0.0, max_x), y.clamp(0.0, max_y))
    }
}
