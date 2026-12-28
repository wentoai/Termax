//! 端口转发 renice 解析等单元测试。

use super::*;

#[test]
fn monitor_formatting_helpers() {
    assert_eq!(monitor_fmt_size(32 * 1024 * 1024 * 1024), "32.0 GB");
    assert_eq!(monitor_fmt_size(512 * 1024 * 1024), "0.5 GB");
    assert_eq!(monitor_fmt_size(100 * 1024 * 1024), "100 MB");
    assert_eq!(monitor_fmt_size(100 * 1024), "100 KB");
    assert_eq!(process_fmt_vsize(1_500_000), "1M");
    assert_eq!(process_fmt_vsize(80_000), "78K");
    assert_eq!(process_state_label("R"), "RUN");
    assert_eq!(process_state_label("S"), "SLP");
    assert_eq!(process_state_label("D"), "UNI");
    assert_eq!(process_state_label("Z"), "ZOM");
    assert_eq!(process_state_label("T"), "STP");
}

#[test]
fn process_action_commands_and_renice_validation() {
    assert_eq!(proc_action_command(ProcessAction::Kill, 42), "kill 42");
    assert_eq!(proc_action_command(ProcessAction::Kill9, 42), "kill -9 42");
    assert_eq!(
        proc_action_command(ProcessAction::Suspend, 42),
        "kill -STOP 42"
    );
    assert_eq!(
        proc_action_command(ProcessAction::Resume, 42),
        "kill -CONT 42"
    );
    assert_eq!(parse_renice_value("-20"), Ok(-20));
    assert_eq!(parse_renice_value(" 0 "), Ok(0));
    assert_eq!(parse_renice_value("19"), Ok(19));
    assert!(parse_renice_value("20").is_err());
    assert!(parse_renice_value("-21").is_err());
    assert!(parse_renice_value("abc").is_err());
}
