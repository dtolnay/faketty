use std::fs::{self, File};
use std::io;
use std::process::Command;

#[test]
fn test() -> io::Result<()> {
    let tempdir = scratch::path("faketty");
    let stdout = tempdir.join("test-stdout");
    let stderr = tempdir.join("test-stderr");

    let status = Command::new(env!("CARGO_BIN_EXE_faketty"))
        .arg("tests/test.sh")
        .stdout(File::create(&stdout)?)
        .stderr(File::create(&stderr)?)
        .status()?;

    assert_eq!(status.code(), Some(6));
    assert_eq!(fs::read(stdout)?, "stdout is tty\r\n".as_bytes());
    assert_eq!(fs::read(stderr)?, "stderr is tty\r\n".as_bytes());
    Ok(())
}

#[test]
fn signaled_child_exit_status() -> io::Result<()> {
    let status = Command::new(env!("CARGO_BIN_EXE_faketty"))
        .args(["/bin/sh", "-c", "kill -TERM $$"])
        .status()?;

    assert_eq!(status.code(), Some(143));
    Ok(())
}
