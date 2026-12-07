use assert_cmd::Command;

#[test]
fn test_no_args() {
    Command::cargo_bin("sdk_tiny_scout")
        .unwrap()
        .assert()
        .success();
}