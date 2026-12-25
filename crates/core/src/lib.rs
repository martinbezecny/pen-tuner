//! Changes the settings of Albi talking pens in the official firmware file.

pub mod device;
pub mod fetch;
pub mod firmware;
pub mod pens;
pub mod settings;
pub mod taplock;

pub use firmware::{Change, Image, build};
pub use pens::Pen;
pub use settings::{Settings, TapLock};

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("this is not the expected original firmware file (SHA-256 {0})")]
    UnknownFirmware(String),
    #[error("the firmware does not have the expected content at offset {0:#x}")]
    UnexpectedContent(usize),
    #[error("setting out of range: {0}")]
    Range(&'static str),
    #[error("internal check failed: {0}")]
    Check(&'static str),
    #[error("download failed: {0}")]
    Download(String),
    #[error("the pen does not have enough free space")]
    NoSpace,
    #[error("the copy on the pen is different from the file")]
    BadCopy,
    #[error(transparent)]
    Io(#[from] std::io::Error),
}

pub type Result<T> = std::result::Result<T, Error>;
