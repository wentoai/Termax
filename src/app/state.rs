//! 应用全局状态 `State` 定义与默认构造。

use super::*;

pub struct State {
    pub configs: Vec<ConnectionConfig>,
    pub shells: Vec<(String, String)>,
    pub wsl_distros: Vec<wsl::WslDistro>,
    pub default_shell: String,
    pub tabs: Vec<TerminalTab>,
    pub active: usize,
    pub status: String,
    pub show_form: bool,
    pub form: ConnForm,
    pub show_settings: bool,
    pub settings_tab: SettingsTab,
    /// 模态窗口拖拽位置/尺寸与视口尺寸
    pub viewport_w: f32,
    pub viewport_h: f32,
    pub settings_frame: ModalFrame,
    pub conn_form_frame: ModalFrame,
    pub cred_frame: ModalFrame,
    pub settings: AppSettings,
    pub prefs: Arc<Mutex<Prefs>>,
    pub mono_fonts: Vec<String>,
    pub picker: Option<PickerState>,
    pub confirm_close_tab: Option<CloseRequest>,
    pub ime_preedit: String,
    pub repaint: u64,
    pub theme_epoch: u64,
    pub cursor_on: bool,
    pub next_blink: f64,
    pub last_placement: Option<WindowPlacement>,
    pub app_handle: Option<rune::AppHandle<State>>,
    // SFTP 工作区与全局传输历史
    pub sftp: Option<crate::sftp_view::SftpState>,
    pub transfer_history: Vec<crate::sftp_view::HistoryItem>,
    // 连接管理 / 凭证管理
    pub show_connections: bool,
    pub conn_form: Option<crate::manager_views::ConnEditForm>,
    pub show_credentials: bool,
    pub cred_form: Option<crate::manager_views::CredentialForm>,
    pub confirm_delete_cred: Option<String>,
    /// 凭证管理器筛选（0 全部 / 1 密钥 / 2 密码）与搜索框
    pub cred_filter: u8,
    pub cred_search: TextEdit,
    // 跳板机 / 代理编辑子表单
    pub bastion_form: Option<crate::manager_views::BastionForm>,
    pub proxy_form: Option<crate::manager_views::ProxyForm>,
    // 端口转发 / 监控 / 调试
    pub show_forwards: bool,
    pub forward_form: Option<crate::tools_views::ForwardRuleForm>,
    pub forwards: Vec<crate::tools_views::ForwardView>,
    pub forward_handles: std::collections::HashMap<String, tokio::sync::watch::Sender<bool>>,
    pub show_monitor: bool,
    pub monitor_config: Option<ConnectionConfig>,
    pub monitor_data: Option<crate::monitor::parser::SystemInfo>,
    pub monitor_error: Option<String>,
    pub monitor_loading: bool,
    pub monitor_tab: crate::tools_views::MonitorTab,
    pub monitor_kill_pid: Option<u32>,
    /// 进程右键菜单、确认动作与 renice 输入草稿
    pub monitor_proc_menu: Option<(crate::tools_views::ProcessTarget, f32, f32)>,
    pub monitor_proc_confirm: Option<(
        crate::tools_views::ProcessTarget,
        crate::tools_views::ProcessAction,
    )>,
    pub monitor_renice: Option<crate::tools_views::ReniceDraft>,
    pub monitor_interval_ms: u64,
    /// 进程列表排序：(列索引 0..8, 是否升序)，None=原始顺序
    pub monitor_sort: Option<(u8, bool)>,
    pub debug_collapsed: bool,
    /// 调试面板运行时指标（FPS / 进程内存 MB / 上一次采样时间）
    pub debug_fps: f32,
    pub debug_mem_mb: Option<f32>,
    pub debug_last_frame: f64,
    pub debug_last_mem_sample: f64,
    pub debug_last_ui: f64,
    pub show_debug: bool,
    pub debug_logs: Vec<String>,
    // 应用内更新（rune-update；Android 仅保留状态占位）
    pub update_state: crate::update::UpdateUiState,
    #[cfg(not(target_os = "android"))]
    pub update_service: Option<rune_update::service::UpdaterService>,
    #[cfg(not(target_os = "android"))]
    pub update_checks: Vec<rune_update::service::Ticket>,
    #[cfg(not(target_os = "android"))]
    pub update_installs: Vec<rune_update::service::Ticket>,
    // 终端搜索
    pub search_open: bool,
    pub search_text: TextEdit,
    pub search_status: String,
    /// 终端右上角悬浮工具栏是否因指针悬停显示
    pub toolbar_hover: bool,
    /// 悬浮工具栏固定状态（固定后常显）
    pub toolbar_pinned: bool,
    // 分屏
    pub split: Option<SplitState>,
    // 设置页文本输入草稿
    pub settings_editor_edit: TextEdit,
    pub settings_scrollback_edit: TextEdit,
    pub settings_download_edit: TextEdit,
    pub settings_custom_bg_edit: TextEdit,
    pub settings_custom_fg_edit: TextEdit,
    pub settings_custom_accent_edit: TextEdit,
    pub settings_custom_cursor_edit: TextEdit,
    pub settings_custom_ansi_edits: Vec<TextEdit>,
    // 广播输入
    pub broadcast_active: bool,
    pub broadcast_selecting: bool,
    pub broadcast_targets: std::collections::HashSet<String>,
    /// 标签页在窗口中的布局矩形（用于拖拽排序）
    pub tab_rects: RefCell<std::collections::HashMap<String, [f32; 4]>>,
    /// 正在拖拽排序的标签与目标插入位置（用于显示插入指示线）
    pub tab_drag: Option<TabDragState>,
    /// 移动端布局开关（由根布局宽度与 Android 平台决定）
    pub mobile: bool,
    /// 移动端当前底部导航页面
    pub mobile_page: MobilePage,
    /// 桌面端浮动侧栏开关（默认关闭，对齐原版 TitleBar 的 sidebar 切换）
    pub sidebar_open: bool,
    /// 标题栏分屏下拉菜单开关
    pub show_split_menu: bool,
    /// 主内容区高度（用于浮动侧栏 max-height: calc(100% - 16px)）
    pub body_h: f32,
    /// 原版 QuickPanel（点击标题栏 + 打开）
    pub show_quick: bool,
    pub quick_search: TextEdit,
    /// 标签右键菜单：(标签 id, 窗口 x, 窗口 y)
    pub tab_menu: Option<(String, f32, f32)>,
    /// 侧栏当前 hover 的连接 id（悬停显示 user@host:port）
    pub sidebar_hover: Option<String>,
    /// 侧栏折叠的分组名
    pub sidebar_collapsed: std::collections::HashSet<String>,
    /// 侧栏右键菜单：(目标, 窗口 x, 窗口 y)
    pub sidebar_menu: Option<(SidebarMenuTarget, f32, f32)>,
}

impl Default for State {
    fn default() -> Self {
        Self::new(
            Arc::new(Mutex::new(Prefs::memory())),
            AppSettings::default(),
        )
    }
}
