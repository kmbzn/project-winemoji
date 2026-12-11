use std::process::Command;
#[test]
fn version_and_missing_inputs() {
    let executable = env!("CARGO_BIN_EXE_winemoji");
    let version = Command::new(executable).arg("--version").output().unwrap();
    assert!(version.status.success());
    assert_eq!(version.stdout, b"Winemoji 1.0\n");
    let missing = Command::new(executable)
        .args(["-b", "/nonexistent/base.ttf"])
        .output()
        .unwrap();
    assert_eq!(missing.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&missing.stderr).contains("Base font file not found"));
    let invalid = Command::new(executable).output().unwrap();
    assert_eq!(invalid.status.code(), Some(2));
}
