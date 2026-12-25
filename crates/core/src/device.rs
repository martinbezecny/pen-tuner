//! Finds the pen disk and copies the firmware file to it.
//!
//! The pen installs any file with the name `updateA.chp` and does not check it for damage.
//! For this reason, the file gets that name only after it was read back and compared.

use crate::{Error, Result};
use std::{
    ffi::OsStr,
    fs::{self, File, OpenOptions},
    io::{Read, Write},
    path::{Path, PathBuf},
};
use sysinfo::Disks;

pub const UPDATE_FILE: &str = "updateA.chp";
const PARTIAL_FILE: &str = "updateA.tmp";
/// The pen writes this text (16 bits for each letter) to the start of the file after it
/// compared its own memory with the file.
const CONFIRMED: &[u8] = b"u\0p\0d\0a\0t\0e\0o\0k\0";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PenDisk {
    pub root: PathBuf,
    /// Linux: device path. Windows: volume name.
    pub device: String,
    pub free: u64,
    pub books: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UpdateState {
    /// No update file. After an installation, this means that the pen finished it.
    NoFile,
    /// The pen has not used the file yet, or the installation failed.
    Waiting,
    /// The pen installed the file and compared it.
    Confirmed,
}

pub fn find_pen() -> Option<PenDisk> {
    Disks::new_with_refreshed_list()
        .iter()
        .filter(|disk| {
            let fs = disk.file_system().to_string_lossy().to_lowercase();
            fs.contains("fat") || fs == "msdos"
        })
        .find_map(|disk| {
            let root = disk.mount_point();
            let books = count_books(root)?;
            Some(PenDisk {
                root: root.to_owned(),
                device: disk.name().to_string_lossy().into_owned(),
                free: disk.available_space(),
                books,
            })
        })
}

/// `None` if the folder does not look like a pen.
fn count_books(root: &Path) -> Option<usize> {
    let mut books = 0;
    let mut is_pen = false;
    for entry in fs::read_dir(root).ok()?.flatten() {
        let name = entry.file_name();
        if has_extension(&name, "bnl") {
            books += 1;
            is_pen = true;
        }
        is_pen |= name.eq_ignore_ascii_case("SystemVoiceData.bin");
    }
    is_pen.then_some(books)
}

fn has_extension(name: &OsStr, extension: &str) -> bool {
    Path::new(name)
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case(extension))
}

pub fn update_state(root: &Path) -> Result<UpdateState> {
    let mut start = Vec::new();
    match File::open(root.join(UPDATE_FILE)) {
        Ok(file) => file.take(CONFIRMED.len() as u64).read_to_end(&mut start)?,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(UpdateState::NoFile),
        Err(e) => return Err(e.into()),
    };
    Ok(if start == CONFIRMED {
        UpdateState::Confirmed
    } else {
        UpdateState::Waiting
    })
}

pub fn copy_to_pen(root: &Path, free: u64, bytes: &[u8]) -> Result<()> {
    let partial = root.join(PARTIAL_FILE);
    if free < bytes.len() as u64 {
        return Err(Error::NoSpace);
    }
    let copied = write_and_compare(&partial, bytes)
        .and_then(|()| Ok(fs::rename(&partial, root.join(UPDATE_FILE))?));
    if copied.is_err() {
        let _ = fs::remove_file(&partial);
    }
    copied?;
    sync_folder(root)
}

fn write_and_compare(path: &Path, bytes: &[u8]) -> Result<()> {
    let mut file = File::create(path)?;
    file.write_all(bytes)?;
    file.sync_all()?;
    drop(file);
    if read_from_device(path)? == bytes {
        Ok(())
    } else {
        Err(Error::BadCopy)
    }
}

/// Reads the file from the disk and not from the cache of the operating system.
fn read_from_device(path: &Path) -> Result<Vec<u8>> {
    const ALIGN: usize = 4096;
    const CHUNK: usize = 1 << 20;

    let mut options = OpenOptions::new();
    options.read(true);
    #[cfg(target_os = "linux")]
    std::os::unix::fs::OpenOptionsExt::custom_flags(&mut options, libc::O_DIRECT);
    #[cfg(windows)]
    std::os::windows::fs::OpenOptionsExt::custom_flags(
        &mut options,
        windows_sys::Win32::Storage::FileSystem::FILE_FLAG_NO_BUFFERING,
    );
    let mut file = options.open(path)?;

    let mut buffer = vec![0u8; CHUNK + ALIGN];
    let offset = buffer.as_ptr().align_offset(ALIGN);
    let chunk = &mut buffer[offset..offset + CHUNK];
    let mut data = Vec::new();
    loop {
        let n = file.read(chunk)?;
        data.extend_from_slice(&chunk[..n]);
        // Only the last part of a file can end at an unaligned position.
        if n == 0 || n % ALIGN != 0 {
            return Ok(data);
        }
    }
}

#[cfg(unix)]
fn sync_folder(root: &Path) -> Result<()> {
    Ok(File::open(root)?.sync_all()?)
}

#[cfg(windows)]
fn sync_folder(_root: &Path) -> Result<()> {
    // `eject` closes the volume, which also writes the folder.
    Ok(())
}

/// Linux: a pen that is plugged in but not mounted.
#[cfg(target_os = "linux")]
pub fn unmounted_pen() -> Option<PathBuf> {
    let device = fs::canonicalize("/dev/disk/by-label/ALBI").ok()?;
    let mounts = fs::read_to_string("/proc/self/mounts").ok()?;
    let mounted = mounts
        .lines()
        .any(|line| line.split(' ').next() == device.to_str());
    (!mounted).then_some(device)
}

#[cfg(not(target_os = "linux"))]
pub fn unmounted_pen() -> Option<PathBuf> {
    None
}

#[cfg(target_os = "linux")]
pub fn mount(device: &Path) -> Result<()> {
    udisks("mount", device.as_os_str())
}

#[cfg(not(target_os = "linux"))]
pub fn mount(_device: &Path) -> Result<()> {
    Ok(())
}

/// Closes the disk so that the cable can be unplugged.
#[cfg(target_os = "linux")]
pub fn eject(pen: &PenDisk) -> Result<()> {
    udisks("unmount", OsStr::new(&pen.device))
}

#[cfg(target_os = "linux")]
fn udisks(action: &str, device: &OsStr) -> Result<()> {
    let output = std::process::Command::new("udisksctl")
        .args([action, "--no-user-interaction", "-b"])
        .arg(device)
        .output()?;
    if output.status.success() {
        Ok(())
    } else {
        let text = String::from_utf8_lossy(&output.stderr).trim().to_owned();
        Err(std::io::Error::other(text).into())
    }
}

/// Closes the disk so that the cable can be unplugged.
#[cfg(windows)]
pub fn eject(pen: &PenDisk) -> Result<()> {
    use std::os::windows::io::AsRawHandle;
    use windows_sys::Win32::System::{
        IO::DeviceIoControl,
        Ioctl::{FSCTL_DISMOUNT_VOLUME, FSCTL_LOCK_VOLUME, IOCTL_STORAGE_EJECT_MEDIA},
    };

    let root = pen.root.to_string_lossy();
    let volume = OpenOptions::new()
        .read(true)
        .write(true)
        .open(format!(r"\\.\{}", root.trim_end_matches('\\')))?;
    volume.sync_all()?;
    for code in [
        FSCTL_LOCK_VOLUME,
        FSCTL_DISMOUNT_VOLUME,
        IOCTL_STORAGE_EJECT_MEDIA,
    ] {
        let mut returned = 0;
        // SAFETY: the handle is valid during the call, and these codes use no buffers.
        let ok = unsafe {
            DeviceIoControl(
                volume.as_raw_handle(),
                code,
                std::ptr::null(),
                0,
                std::ptr::null_mut(),
                0,
                &mut returned,
                std::ptr::null_mut(),
            )
        };
        if ok == 0 {
            return Err(std::io::Error::last_os_error().into());
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn copy_is_complete_and_leaves_no_partial_file() {
        // Not in /tmp: some memory file systems do not support reads without the cache.
        let dir = tempfile::tempdir_in(env!("CARGO_MANIFEST_DIR")).unwrap();
        let data: Vec<u8> = (0..3_675_664u32).map(|i| ((i * 7) >> 3) as u8).collect();
        assert_eq!(update_state(dir.path()).unwrap(), UpdateState::NoFile);

        copy_to_pen(dir.path(), u64::MAX, &data).unwrap();
        assert_eq!(fs::read(dir.path().join(UPDATE_FILE)).unwrap(), data);
        assert!(!dir.path().join(PARTIAL_FILE).exists());
        assert_eq!(update_state(dir.path()).unwrap(), UpdateState::Waiting);

        let mut confirmed = data.clone();
        confirmed[..CONFIRMED.len()].copy_from_slice(CONFIRMED);
        fs::write(dir.path().join(UPDATE_FILE), confirmed).unwrap();
        assert_eq!(update_state(dir.path()).unwrap(), UpdateState::Confirmed);
    }

    #[test]
    fn full_pen_stays_unchanged() {
        let dir = tempfile::tempdir().unwrap();
        let result = copy_to_pen(dir.path(), 10, &[0; 11]);
        assert!(matches!(result, Err(Error::NoSpace)));
        assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 0);
    }

    #[test]
    fn only_a_folder_with_books_is_a_pen() {
        let dir = tempfile::tempdir().unwrap();
        fs::write(dir.path().join("photo.jpg"), "").unwrap();
        assert_eq!(count_books(dir.path()), None);
        fs::write(dir.path().join("Book.BNL"), "").unwrap();
        assert_eq!(count_books(dir.path()), Some(1));
    }
}
