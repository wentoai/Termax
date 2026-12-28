//! 终端输入编码：键盘/鼠标协议、粘贴与后台会话命令发送端。

use super::*;

/// 后台会话命令发送端（SSH / 本地 PTY 统一封装）
#[derive(Clone)]
pub enum TermTx {
    Ssh(mpsc::UnboundedSender<SessionCmd>),
    Local(mpsc::UnboundedSender<LocalSessionCmd>),
}

impl TermTx {
    pub fn input(&self, data: Vec<u8>) {
        match self {
            TermTx::Ssh(tx) => {
                let _ = tx.send(SessionCmd::Input(data));
            }
            TermTx::Local(tx) => {
                let _ = tx.send(LocalSessionCmd::Input(data));
            }
        }
    }

    pub fn resize(&self, cols: u16, rows: u16) {
        match self {
            TermTx::Ssh(tx) => {
                let _ = tx.send(SessionCmd::Resize { cols, rows });
            }
            TermTx::Local(tx) => {
                let _ = tx.send(LocalSessionCmd::Resize { cols, rows });
            }
        }
    }

    pub fn close(&self) {
        match self {
            TermTx::Ssh(tx) => {
                let _ = tx.send(SessionCmd::Close);
            }
            TermTx::Local(tx) => {
                let _ = tx.send(LocalSessionCmd::Close);
            }
        }
    }
}

/// 终端键盘编码所需的模式
#[derive(Clone, Copy, Default)]
pub struct TermModes {
    pub application_cursor: bool,
}

pub(crate) fn control_byte(c: char) -> Option<u8> {
    let c = c.to_ascii_lowercase();
    match c {
        'a'..='z' => Some((c as u8) - b'a' + 1),
        ' ' | '@' | '2' => Some(0),
        '[' | '3' => Some(0x1b),
        '\\' | '4' => Some(0x1c),
        ']' | '5' => Some(0x1d),
        '^' | '6' => Some(0x1e),
        '_' | '7' | '/' => Some(0x1f),
        '?' | '8' => Some(0x7f),
        _ => None,
    }
}

pub(crate) fn mods_param(mods: Mods) -> Option<u8> {
    let mut n = 0u8;
    if mods.shift {
        n += 1;
    }
    if mods.alt {
        n += 2;
    }
    if mods.ctrl {
        n += 4;
    }
    // macOS Command 不映射为终端修饰键
    if n == 0 { None } else { Some(n + 1) }
}

pub(crate) fn csi_cursor(final_byte: char, mods: Mods, application: bool) -> Vec<u8> {
    if let Some(m) = mods_param(mods) {
        format!("\x1b[1;{m}{final_byte}").into_bytes()
    } else if application {
        format!("\x1bO{final_byte}").into_bytes()
    } else {
        format!("\x1b[{final_byte}").into_bytes()
    }
}

pub(crate) fn csi_tilde(code: u32, mods: Mods) -> Vec<u8> {
    if let Some(m) = mods_param(mods) {
        format!("\x1b[{code};{m}~").into_bytes()
    } else {
        format!("\x1b[{code}~").into_bytes()
    }
}

pub(crate) fn function_key(n: u8, mods: Mods) -> Option<Vec<u8>> {
    let (final_byte, tilde) = match n {
        1 => ('P', None),
        2 => ('Q', None),
        3 => ('R', None),
        4 => ('S', None),
        5 => ('~', Some(15)),
        6 => ('~', Some(17)),
        7 => ('~', Some(18)),
        8 => ('~', Some(19)),
        9 => ('~', Some(20)),
        10 => ('~', Some(21)),
        11 => ('~', Some(23)),
        12 => ('~', Some(24)),
        _ => return None,
    };
    if let Some(code) = tilde {
        return Some(csi_tilde(code, mods));
    }
    if let Some(m) = mods_param(mods) {
        Some(format!("\x1b[1;{m}{final_byte}").into_bytes())
    } else {
        Some(format!("\x1bO{final_byte}").into_bytes())
    }
}

/// 把 Rune 键盘事件编码为终端输入字节；返回 `None` 表示不消费（交给应用快捷键）
pub fn encode_key(ev: &KeyEvent, modes: TermModes) -> Option<Vec<u8>> {
    let mods = ev.mods;
    let is_mac = cfg!(target_os = "macos");

    // macOS 的 Command 组合留给应用快捷键
    if is_mac && mods.cmd {
        return None;
    }

    match &ev.key {
        Key::Text(text) => {
            if text.is_empty() {
                return None;
            }
            // Ctrl + 字符
            if mods.ctrl
                && !mods.alt
                && let Some(ch) = text.chars().next()
                && let Some(byte) = control_byte(ch)
            {
                return Some(vec![byte]);
            }
            // Alt/Option + 字符：ESC 前缀（macOS Option 由 ime_option_as_alt 转为 Alt）
            let mut out = Vec::new();
            if mods.alt && !mods.ctrl {
                out.push(0x1b);
            }
            out.extend_from_slice(text.as_bytes());
            Some(out)
        }
        Key::Command(c) => {
            // 非 macOS：Ctrl+字符到达为 Command
            if is_mac {
                return None;
            }
            if let Some(byte) = control_byte(*c) {
                let mut out = Vec::new();
                if mods.alt {
                    out.push(0x1b);
                }
                out.push(byte);
                Some(out)
            } else {
                Some(c.to_string().into_bytes())
            }
        }
        Key::Enter => Some(b"\r".to_vec()),
        Key::Backspace => {
            if mods.ctrl || mods.alt {
                Some(b"\x08".to_vec())
            } else {
                Some(b"\x7f".to_vec())
            }
        }
        Key::Tab => {
            if mods.shift {
                Some(b"\x1b[Z".to_vec())
            } else {
                Some(b"\t".to_vec())
            }
        }
        Key::Escape => Some(b"\x1b".to_vec()),
        Key::Left => Some(csi_cursor('D', mods, modes.application_cursor)),
        Key::Right => Some(csi_cursor('C', mods, modes.application_cursor)),
        Key::Up => Some(csi_cursor('A', mods, modes.application_cursor)),
        Key::Down => Some(csi_cursor('B', mods, modes.application_cursor)),
        Key::Home => Some(csi_cursor('H', mods, false)),
        Key::End => Some(csi_cursor('F', mods, false)),
        Key::Insert => Some(csi_tilde(2, mods)),
        Key::Delete => Some(csi_tilde(3, mods)),
        Key::PageUp => Some(csi_tilde(5, mods)),
        Key::PageDown => Some(csi_tilde(6, mods)),
        Key::Function(n) => function_key(*n, mods),
        Key::Pause => Some(vec![0x1b, 0x1b, 0x1b, 0x1b, 0x1b]),
        _ => None,
    }
}

/// 鼠标事件编码：SGR (1006) 或传统 X10 格式
pub fn encode_mouse(
    button: u8,
    col: u16,
    row: u16,
    press: bool,
    motion: bool,
    mods: Mods,
    sgr: bool,
) -> Vec<u8> {
    let mut code = button;
    if motion {
        code += 32;
    }
    if mods.shift {
        code += 4;
    }
    if mods.alt {
        code += 8;
    }
    if mods.ctrl {
        code += 16;
    }
    if sgr {
        format!(
            "\x1b[<{code};{};{}{}",
            col.saturating_add(1),
            row.saturating_add(1),
            if press { 'M' } else { 'm' }
        )
        .into_bytes()
    } else {
        let cb = code.saturating_add(32);
        let cx = (col.saturating_add(1) as u8).saturating_add(32);
        let cy = (row.saturating_add(1) as u8).saturating_add(32);
        vec![0x1b, b'[', b'M', cb, cx, cy]
    }
}

/// 粘贴文本的编码（按终端括号粘贴模式包裹）
pub fn encode_paste(text: &str, bracketed: bool) -> Vec<u8> {
    // 统一换行为 \r
    let normalized = text.replace("\r\n", "\r").replace('\n', "\r");
    if bracketed {
        let mut out = Vec::with_capacity(normalized.len() + 12);
        out.extend_from_slice(b"\x1b[200~");
        out.extend_from_slice(normalized.as_bytes());
        out.extend_from_slice(b"\x1b[201~");
        out
    } else {
        normalized.into_bytes()
    }
}

/// 构造供后台线程写入 `TermCore` 的输出回调
pub fn make_output_sink(core: Arc<Mutex<TermCore>>, session_id: String) -> OutputSink {
    Arc::new(move |data: &[u8]| {
        if let Ok(mut c) = core.lock() {
            c.process(data);
        }
        crate::events::emit(crate::events::BackendEvent::Output {
            session_id: session_id.clone(),
        });
    })
}
