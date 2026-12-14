use std::process::Command;

#[test]
fn formats_wei_argument() {
    let output = Command::new(env!("CARGO_BIN_EXE_weifmt"))
        .arg("1234500000000000000")
        .output()
        .expect("run weifmt");
    assert!(output.status.success());
    assert_eq!(String::from_utf8_lossy(&output.stdout).trim(), "1.2345");
}

#[test]
fn rejects_bad_digit() {
    let output = Command::new(env!("CARGO_BIN_EXE_weifmt"))
        .arg("12x")
        .output()
        .expect("run weifmt");
    assert_eq!(output.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&output.stderr).contains("invalid digit"));
}

#[test]
fn rejects_missing_argument() {
    let output = Command::new(env!("CARGO_BIN_EXE_weifmt"))
        .output()
        .expect("run weifmt");
    assert_eq!(output.status.code(), Some(2));
}
