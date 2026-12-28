//! 终端核心单元测试（按键编码、选区等）。

use super::*;

#[test]
fn key_encoding_covers_ctrl_arrows_and_function_keys() {
    let ctrl_a = KeyEvent {
        key: Key::Text("a".into()),
        mods: Mods::CTRL,
    };
    assert_eq!(encode_key(&ctrl_a, TermModes::default()), Some(vec![1]));
    let up = KeyEvent {
        key: Key::Up,
        mods: Mods::default(),
    };
    assert_eq!(
        encode_key(&up, TermModes::default()),
        Some(b"\x1b[A".to_vec())
    );
    assert_eq!(
        encode_key(
            &up,
            TermModes {
                application_cursor: true
            }
        ),
        Some(b"\x1bOA".to_vec())
    );
    let f5 = KeyEvent {
        key: Key::Function(5),
        mods: Mods::default(),
    };
    assert_eq!(
        encode_key(&f5, TermModes::default()),
        Some(b"\x1b[15~".to_vec())
    );
}

#[test]
fn paste_wraps_bracketed_mode() {
    assert_eq!(encode_paste("a\nb", false), b"a\rb".to_vec());
    assert_eq!(
        encode_paste("a\nb", true),
        b"\x1b[200~a\rb\x1b[201~".to_vec()
    );
}

#[test]
fn terminal_search_selects_match_and_url_at_finds_link() {
    let mut core = TermCore::new(4, 60);
    core.process(b"hello world https://example.com/path\r\nsecond hello line\r\n");
    let url = core.url_at(0, 20);
    assert_eq!(url.as_deref(), Some("https://example.com/path"));
    assert!(core.search("second", true));
    assert_eq!(core.selected_text(), "second");
    assert!(core.search("hello", true));
    assert_eq!(core.selected_text(), "hello");
    assert!(!core.search("missing-text", true));
}

#[test]
fn scroll_to_sets_and_clamps_scrollback() {
    let mut core = TermCore::new(4, 40);
    let mut data = String::new();
    for i in 0..20 {
        data.push_str(&format!("line-{i}\r\n"));
    }
    core.process(data.as_bytes());
    assert!(core.scrollback() == 0);
    core.scroll_to(3);
    assert_eq!(core.scrollback(), 3);
    core.scroll_to(0);
    assert_eq!(core.scrollback(), 0);
    core.scroll_to(999_999);
    let maxed = core.scrollback();
    assert!(maxed > 0 && maxed < 999_999, "clamped to history: {maxed}");
}

#[test]
fn mouse_encoding_sgr_and_legacy() {
    let sgr = encode_mouse(0, 4, 2, true, false, Mods::NONE, true);
    assert_eq!(sgr, b"\x1b[<0;5;3M".to_vec());
    let legacy = encode_mouse(0, 0, 0, true, false, Mods::NONE, false);
    assert_eq!(legacy, vec![0x1b, b'[', b'M', 32, 33, 33]);
    let wheel = encode_mouse(64, 0, 0, true, false, Mods::NONE, true);
    assert_eq!(wheel, b"\x1b[<64;1;1M".to_vec());
}
