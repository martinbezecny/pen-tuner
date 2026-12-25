//! These tests need Albi's files in `firmware/`, which are not in the repository.
//! Without them, the tests print a note and pass.

use md5::{Digest, Md5};
use pen_tuner_core::{Pen, Settings, TapLock, build, firmware::header_sum, pens};
use std::{fs, path::PathBuf};

fn original(pen: &Pen) -> Option<Vec<u8>> {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../firmware")
        .join(&pen.id)
        .join("updatea.chp");
    let bytes = fs::read(&path).ok();
    if bytes.is_none() {
        eprintln!("SKIPPED: {} is missing", path.display());
    }
    bytes
}

fn each_pen(check: impl Fn(&Pen, &[u8])) {
    for pen in pens::all() {
        if let Some(bytes) = original(&pen) {
            check(&pen, &bytes);
        }
    }
}

fn md5(bytes: &[u8]) -> String {
    Md5::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

fn everything() -> Settings {
    Settings {
        plus_off: true,
        minus_off: true,
        repeat_off: true,
        music_off: true,
        power_off_blocked: true,
        bluetooth_off: true,
        tap_lock: Some(TapLock::Seconds(10)),
        quizzes_off: true,
        loudness: Some(3),
        loudness_locked: true,
        goodbye_off: true,
        reminder_off: true,
    }
}

#[test]
fn no_settings_give_the_original_file() {
    each_pen(|pen, bytes| {
        let image = build(pen, bytes, &Settings::default()).unwrap();
        assert!(image.bytes == bytes, "{}", pen.id);
        assert_eq!(bytes[pen.file.settings + 7], pen.start_loudness);
    });
}

/// The `albi-tuzka-patch` project published these sums. It reports that the first image works
/// on a real pen 2.0.
#[test]
fn same_result_as_the_published_images() {
    let pen = pens::by_id("pen-2.0").unwrap();
    let Some(bytes) = original(&pen) else { return };
    let mut settings = Settings {
        plus_off: true,
        minus_off: true,
        music_off: true,
        bluetooth_off: true,
        loudness: Some(3),
        loudness_locked: true,
        ..Settings::default()
    };
    let sum = |s: &Settings| md5(&build(&pen, &bytes, s).unwrap().bytes);
    assert_eq!(sum(&settings), "abe53d82c397e3b2d6ddf295204064e4");
    settings.goodbye_off = true;
    assert_eq!(sum(&settings), "6c4f2e320193d401d07c8d69e3d6d3ca");
    settings.reminder_off = true;
    assert_eq!(sum(&settings), "a5208a5f1600e07e2ccf7ce576b9cd56");
}

#[test]
fn all_settings_together() {
    each_pen(|pen, bytes| {
        let image = build(pen, bytes, &everything()).unwrap();
        assert_eq!(image.bytes.len(), bytes.len());
        let sum = u32::from_le_bytes(image.bytes[0xB0..0xB4].try_into().unwrap());
        assert_eq!(sum, header_sum(&image.bytes));
        // The pen compares these bytes with its own firmware before it installs the file.
        assert_eq!(image.bytes[0x60A..0x612], bytes[0x60A..0x612]);
        let quizzes = image.changes.iter().filter(|c| c.what == "quiz icons");
        assert_eq!(quizzes.count(), 500, "{}", pen.id);
    });
}

#[test]
fn a_changed_file_is_refused() {
    each_pen(|pen, bytes| {
        let changed = build(pen, bytes, &everything()).unwrap().bytes;
        assert!(build(pen, &changed, &Settings::default()).is_err());
    });
    let (new, old) = (pens::by_id("pen-2.0"), pens::by_id("pen-1.0"));
    if let Some(bytes) = original(&old.unwrap()) {
        assert!(build(&new.unwrap(), &bytes, &Settings::default()).is_err());
    }
}

#[test]
fn values_out_of_range_are_refused() {
    each_pen(|pen, bytes| {
        for lock in [0, 6001, u16::MAX] {
            let settings = Settings {
                tap_lock: Some(TapLock::Seconds(lock)),
                ..Settings::default()
            };
            assert!(build(pen, bytes, &settings).is_err());
        }
        let settings = Settings {
            loudness: Some(16),
            ..Settings::default()
        };
        assert!(build(pen, bytes, &settings).is_err());
    });
}

#[test]
#[ignore = "downloads 8 MB from Albi"]
fn download_from_albi() {
    let cache = tempfile::tempdir().unwrap();
    for pen in pens::all() {
        let bytes = pen_tuner_core::fetch::original(&pen, cache.path()).unwrap();
        assert_eq!(bytes.len(), pen.size);
        assert!(cache.path().join(format!("{}.chp", pen.id)).exists());
    }
}
