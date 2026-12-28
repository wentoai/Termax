//! 应用状态单元测试（标签拖拽重排等）。

use super::*;

fn state_with_three_tabs() -> State {
    let mut s = State::new(
        Arc::new(Mutex::new(Prefs::memory())),
        AppSettings::default(),
    );
    s.tabs.clear();
    for (i, id) in ["a", "b", "c"].iter().enumerate() {
        s.tabs.push(TerminalTab {
            id: id.to_string(),
            title: id.to_string(),
            status: ConnStatus::Connected,
            config: None,
            core: Arc::new(Mutex::new(TermCore::new(2, 10))),
            renderer: RefCell::new(TermRenderer::default()),
            tx: None,
            cols: 10,
            rows: 2,
            sel_anchor: None,
            last_w: 0.0,
            last_h: 0.0,
            local_path: None,
            wsl_distro: None,
        });
        s.tab_rects
            .borrow_mut()
            .insert(id.to_string(), [100.0 + i as f32 * 100.0, 48.0, 90.0, 30.0]);
    }
    s.active = 1;
    s
}

#[test]
fn tab_gap_uses_tab_centers() {
    let s = state_with_three_tabs();
    assert_eq!(s.tab_gap_at_x(0.0), 0);
    assert_eq!(s.tab_gap_at_x(150.0), 1); // > a center 145, < b center 245
    assert_eq!(s.tab_gap_at_x(250.0), 2);
    assert_eq!(s.tab_gap_at_x(1000.0), 3);
}

#[test]
fn modal_frame_centers_and_clamps_to_viewport() {
    let f = ModalFrame::new(600.0, 500.0);
    assert_eq!(f.clamped_origin(1100.0, 720.0), (250.0, 110.0));
    let moved = ModalFrame {
        left: Some(-120.0),
        top: Some(9999.0),
        w: 600.0,
        h: 500.0,
    };
    assert_eq!(moved.clamped_origin(1100.0, 720.0), (0.0, 220.0));
    // 视口小于窗口时原点落在 (0, 0)，不会出现负坐标
    assert_eq!(f.clamped_origin(400.0, 300.0), (0.0, 0.0));
}

#[test]
fn finish_tab_drag_moves_tab_and_keeps_active_id() {
    let mut s = state_with_three_tabs();
    // 把第一个标签拖到末尾
    s.update_tab_drag("a", 1000.0);
    assert_eq!(
        s.tab_drag.as_ref().map(|d| d.target_gap),
        Some(3),
        "drag state tracks target gap"
    );
    s.finish_tab_drag("a", 1000.0);
    assert!(s.tab_drag.is_none());
    let ids: Vec<&str> = s.tabs.iter().map(|t| t.id.as_str()).collect();
    assert_eq!(ids, ["b", "c", "a"]);
    assert_eq!(s.active_tab().map(|t| t.id.as_str()), Some("b"));

    // 再把末尾的 a 拖回最前
    s.finish_tab_drag("a", 0.0);
    let ids: Vec<&str> = s.tabs.iter().map(|t| t.id.as_str()).collect();
    assert_eq!(ids, ["a", "b", "c"]);
    assert_eq!(s.active_tab().map(|t| t.id.as_str()), Some("b"));
}
