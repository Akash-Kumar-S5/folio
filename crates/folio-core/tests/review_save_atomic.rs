#![cfg(target_os = "macos")]

use folio_core::PdfDocument;
use std::{
    os::unix::process::CommandExt,
    path::PathBuf,
    process::{Command, Stdio},
    time::{SystemTime, UNIX_EPOCH},
};

unsafe extern "C" {
    fn setrlimit(resource: i32, limit: *const RLimit) -> i32;
    fn signal(signal: i32, handler: usize) -> usize;
}

#[repr(C)]
struct RLimit {
    current: u64,
    maximum: u64,
}

const RLIMIT_FSIZE: i32 = 1;
const SIGXFSZ: i32 = 25;
const SIG_IGN: usize = 1;

fn temp_dir() -> PathBuf {
    let nonce = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let path =
        std::env::temp_dir().join(format!("folio-review-save-{}-{nonce}", std::process::id()));
    std::fs::create_dir(&path).unwrap();
    path
}

#[test]
fn direct_save_write_failure_keeps_existing_destination_intact() {
    const DESTINATION: &str = "FOLIO_REVIEW_SAVE_DESTINATION";
    let dir = temp_dir();
    let destination = dir.join("existing.pdf");
    let fixture = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/sample.pdf");
    std::fs::copy(&fixture, &destination).unwrap();
    let original = std::fs::read(&destination).unwrap();

    let status = unsafe {
        Command::new(std::env::current_exe().unwrap())
            .arg("--exact")
            .arg("save_failure_child")
            .arg("--nocapture")
            .env(DESTINATION, &destination)
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .pre_exec(|| {
                let limit = RLimit {
                    current: 512,
                    maximum: 512,
                };
                if setrlimit(RLIMIT_FSIZE, &limit) != 0 {
                    return Err(std::io::Error::last_os_error());
                }
                signal(SIGXFSZ, SIG_IGN);
                Ok(())
            })
            .status()
    }
    .unwrap();
    let actual = std::fs::read(&destination).unwrap();
    let _ = std::fs::remove_file(&destination);
    let _ = std::fs::remove_dir(&dir);

    assert!(
        status.success(),
        "child did not observe the expected write error"
    );
    assert!(
        actual == original,
        "failed save changed existing destination ({} bytes became {} bytes)",
        original.len(),
        actual.len()
    );
}

#[test]
fn save_failure_child() {
    let Ok(destination) = std::env::var("FOLIO_REVIEW_SAVE_DESTINATION") else {
        return;
    };
    let fixture = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/sample.pdf");
    let document = PdfDocument::open(&fixture).unwrap();
    assert!(document.save(&PathBuf::from(destination)).is_err());
}
