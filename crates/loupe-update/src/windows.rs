//! Swap only Loupe.exe. The helper is a copy of the running version, so it
//! can restore the app even when the new executable never creates a window.
use super::{Result, ensure, fs, stable};
use anyhow::Context;
use sha2::{Digest, Sha256};
use std::io::Read;
use std::path::Path;
use std::process::{Command, Stdio};
use std::time::Duration;

const HELPER: &str = "--loupe-finish-update";
const STAGE: &str = ".loupe-update";

pub(super) fn verify(path: &Path, digest: &str) -> Result<()> {
    let mut hash = Sha256::new();
    let mut file = fs::File::open(path)?;
    let mut chunk = [0u8; 64 * 1024];
    loop {
        let n = file.read(&mut chunk)?;
        if n == 0 {
            break;
        }
        hash.update(&chunk[..n]);
    }
    ensure!(format!("{:x}", hash.finalize()) == digest, "Update checksum mismatch");
    Ok(())
}

// Windows holds the running helper open. Remove its known files on the next
// normal startup or before staging another update, never the whole directory.
pub(super) fn clean_finished(stage: &Path) {
    if !stage.join("finished").is_file() {
        return;
    }
    for name in ["previous.exe", "healthy", "download", "digest", "restore.exe"] {
        if let Err(e) = fs::remove_file(stage.join(name))
            && e.kind() != std::io::ErrorKind::NotFound
        {
            return;
        }
    }
    let _ = fs::remove_file(stage.join("finished"));
    let _ = fs::remove_dir(stage);
}

/// Hand off to a local copy before asking GPUI to quit.
pub fn install(stage: &Path, target: &Path, tag: &str, _notice: &Path) -> Result<()> {
    let result = (|| -> Result<()> {
        ensure!(stable(tag).is_some(), "Expected a stable Windows version");
        ensure!(target.file_name().and_then(|n| n.to_str()).is_some_and(|n| n.eq_ignore_ascii_case("Loupe.exe")),
                "Keep the executable named Loupe.exe");
        ensure!(stage.join("download").is_file(), "Missing download");
        let helper = stage.join("previous.exe");
        fs::copy(target, &helper)?;
        Command::new(helper)
            .arg(HELPER)
            .arg(tag)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()?;
        Ok(())
    })();
    if result.is_err() {
        for name in ["previous.exe", "download", "digest"] {
            let _ = fs::remove_file(stage.join(name));
        }
        let _ = fs::remove_dir(stage);
    }
    result
}

/// Only the copy in the staging folder may act as an installer.
pub fn run_helper(notice: fn() -> std::path::PathBuf) -> bool {
    let mut args = std::env::args_os().skip(1);
    if args.next().as_deref() != Some(std::ffi::OsStr::new(HELPER)) {
        return false;
    }
    if let (Ok(exe), Some(tag)) = (std::env::current_exe(), args.next())
        && exe.file_name().is_some_and(|n| n == "previous.exe")
        && let Some(stage) = exe.parent()
        && stage.file_name().is_some_and(|n| n == STAGE)
        && let Some(root) = stage.parent()
        && let Some(tag) = tag.to_str()
        && stable(tag).is_some()
    {
        let _ = replace(stage, &root.join("Loupe.exe"), tag, &notice());
    }
    true
}

fn replace(stage: &Path, target: &Path, tag: &str, notice: &Path) -> Result<()> {
    let next = stage.join("download");
    // The old process may still be closing. A rename on the same volume
    // replaces the destination in one operation and never unlinks it first.
    let swapped = (|| -> Result<()> {
        verify(&next, &fs::read_to_string(stage.join("digest"))?)?;
        for _ in 0..200 {
            if fs::rename(&next, target).is_ok() {
                return Ok(());
            }
            std::thread::sleep(Duration::from_millis(100));
        }
        anyhow::bail!("Loupe.exe is still in use")
    })();
    if swapped.is_ok() {
        if let Ok(mut app) = Command::new(target).env("LOUPE_CONFIRM_UPDATE", "1").spawn() {
            loop {
                let exited = app.try_wait()?.is_some();
                if stage.join("healthy").exists() {
                    let _ = fs::remove_file(notice);
                    fs::write(stage.join("finished"), b"")?;
                    return Ok(());
                }
                if exited {
                    break;
                }
                std::thread::sleep(Duration::from_millis(250));
            }
        }
        fs::copy(stage.join("previous.exe"), stage.join("restore.exe"))?;
        fs::rename(stage.join("restore.exe"), target)?;
    }
    if let Some(parent) = notice.parent() {
        let _ = fs::create_dir_all(parent);
    }
    let _ = fs::write(notice, tag);
    let _ = fs::write(stage.join("finished"), b"");
    Command::new(target).spawn()?;
    Ok(())
}

/// Called after the first frame, never just because the process started.
pub fn confirm_start(executable: &Path) -> Result<bool> {
    let stage = executable.parent().context("No install directory")?.join(STAGE);
    if std::env::var_os("LOUPE_CONFIRM_UPDATE").is_some() && stage.join("previous.exe").is_file() {
        fs::write(stage.join("healthy"), b"")?;
        return Ok(true);
    }
    clean_finished(&stage);
    Ok(false)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn verify_and_clean_only_known_files() {
        let dir = std::env::temp_dir().join(format!("loupe-win-test-{}", std::process::id()));
        fs::create_dir(&dir).unwrap();
        let path = dir.join("download");
        fs::write(&path, b"abc").unwrap();
        verify(&path, "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad").unwrap();
        assert!(verify(&path, "bad").is_err());
        clean_finished(&dir);
        assert!(path.exists());
        fs::write(dir.join("finished"), b"").unwrap();
        fs::write(dir.join("unrelated"), b"keep").unwrap();
        clean_finished(&dir);
        assert!(!path.exists());
        assert!(dir.join("unrelated").is_file());
        fs::remove_file(dir.join("unrelated")).unwrap();
        fs::remove_dir(dir).unwrap();
    }
}
