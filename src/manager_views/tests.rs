//! 连接测试错误文案映射等单元测试。

use super::*;

fn zh(key: &str) -> String {
    t("zh-CN", key).to_string()
}

#[test]
fn friendly_error_mapping() {
    assert_eq!(
        friendly_test_error("connection timed out after 10s", "zh-CN"),
        zh("manager.testTimeout")
    );
    assert_eq!(
        friendly_test_error("Timeout while connecting", "zh-CN"),
        zh("manager.testTimeout")
    );
    assert_eq!(
        friendly_test_error("russh: incorrect password", "zh-CN"),
        zh("manager.testAuthFailed")
    );
    assert_eq!(
        friendly_test_error("key rejected by server", "zh-CN"),
        zh("manager.testAuthFailed")
    );
    assert_eq!(
        friendly_test_error("Key error: unsupported key format", "zh-CN"),
        zh("manager.testKeyError")
    );
    assert_eq!(
        friendly_test_error("Auth error: no auth method left", "zh-CN"),
        zh("manager.testAuthFailed")
    );
    assert_eq!(
        friendly_test_error("Connection failed: network unreachable", "zh-CN"),
        zh("manager.testConnFailed")
    );
    assert_eq!(
        friendly_test_error("Connection refused (os error 10061)", "zh-CN"),
        zh("manager.testConnFailed")
    );
    assert_eq!(
        friendly_test_error("something unexpected", "zh-CN"),
        zh("manager.testFail")
    );
    assert_eq!(
        friendly_test_error("connection timed out", "en-US"),
        t("en-US", "manager.testTimeout")
    );
}
