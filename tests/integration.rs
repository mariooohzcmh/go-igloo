use assert_cmd::Command;

#[test]
fn test_no_args() {
    Command::cargo_bin("go_igloo")
        .unwrap()
        .assert()
        .success();
}