//! Access to the real pen, or to a folder that stands in for it during tests.

use pen_tuner_core::{
    Result,
    device::{self, PenDisk},
};
use std::path::PathBuf;

/// With this variable, the app never looks at real disks. To simulate an unplugged pen,
/// rename the folder.
const TEST_FOLDER: &str = "PEN_TUNER_TEST_FOLDER";

pub enum PenAccess {
    Real,
    Folder(PathBuf),
}

pub enum Found {
    Missing,
    /// Connected, but the computer has not opened the disk.
    Closed,
    Ready(PenDisk),
}

impl PenAccess {
    pub fn from_environment() -> Self {
        match std::env::var_os(TEST_FOLDER) {
            Some(folder) => Self::Folder(folder.into()),
            None => Self::Real,
        }
    }

    pub fn find(&self) -> Found {
        match self {
            Self::Real => match device::find_pen() {
                Some(disk) => Found::Ready(disk),
                None if device::unmounted_pen().is_some() => Found::Closed,
                None => Found::Missing,
            },
            Self::Folder(root) if root.is_dir() => Found::Ready(PenDisk {
                root: root.clone(),
                device: String::new(),
                free: 12_000_000_000,
                books: 188,
            }),
            Self::Folder(_) => Found::Missing,
        }
    }

    pub fn open(&self) -> Result<()> {
        match (self, device::unmounted_pen()) {
            (Self::Real, Some(device)) => device::mount(&device),
            _ => Ok(()),
        }
    }

    pub fn eject(&self, disk: &PenDisk) -> Result<()> {
        match self {
            Self::Real => device::eject(disk),
            Self::Folder(_) => Ok(()),
        }
    }
}
