#![cfg_attr(windows, windows_subsystem = "windows")]

mod pen_access;
mod saved;
#[cfg(test)]
mod tests;

use pen_access::{Found, PenAccess};
use pen_tuner_core::{
    Error, Pen, Settings, TapLock, build,
    device::{self, UpdateState},
    fetch, pens,
};
use saved::{Folders, Saved};
use slint::{ComponentHandle, Weak};
use std::{
    path::Path,
    sync::{Arc, Mutex},
    thread,
    time::Duration,
};

slint::include_modules!();

const POLL: Duration = Duration::from_millis(if cfg!(test) { 50 } else { 1500 });
const DEFAULT_SECONDS: u16 = 10;

fn main() -> Result<(), slint::PlatformError> {
    let window = AppWindow::new()?;
    slint::set_xdg_app_id("pen-tuner")?;
    start(&window, PenAccess::from_environment(), &Folders::of_user());
    window.run()
}

fn start(window: &AppWindow, access: PenAccess, folders: &Folders) {
    let app = window.global::<App>();
    let saved = Saved::load(folders);

    set_language(&app, saved.czech);
    app.set_version(env!("CARGO_PKG_VERSION").into());
    app.set_usb_c(saved.pen != "pen-1.0");
    app.set_original_loudness(selected_pen(&app).start_loudness.into());
    app.set_c(to_choices(
        &saved.settings,
        selected_pen(&app).start_loudness,
    ));

    app.on_edited({
        let (window, folders) = (window.as_weak(), folders.clone());
        move || {
            let window = window.unwrap();
            let app = window.global::<App>();
            follow_pen_loudness(&app);
            save(&app, &folders);
        }
    });
    app.on_switch_language({
        let (window, folders) = (window.as_weak(), folders.clone());
        move || {
            let window = window.unwrap();
            let app = window.global::<App>();
            set_language(&app, !app.get_czech());
            save(&app, &folders);
        }
    });

    let access = Arc::new(access);
    let watch = Arc::new(Mutex::new(Watch::Idle));

    app.on_open_pen({
        let (window, access) = (window.as_weak(), access.clone());
        move || {
            let (window, access) = (window.clone(), access.clone());
            thread::spawn(move || {
                let error = access.open().err().map(|e| e.to_string());
                update(&window, move |app| {
                    app.set_pen_error(error.unwrap_or_default().into());
                });
            });
        }
    });
    app.on_install({
        let (window, access, watch) = (window.as_weak(), access.clone(), watch.clone());
        let cache = folders.cache.clone();
        move |restore| {
            let strong = window.unwrap();
            let app = strong.global::<App>();
            app.set_restoring(restore);
            app.set_phase(Phase::Working);
            app.set_page(Page::Install);
            let pen = selected_pen(&app);
            let settings = if restore {
                Settings::default()
            } else {
                to_settings(&app)
            };
            let (window, access, watch) = (window.clone(), access.clone(), watch.clone());
            let cache = cache.clone();
            thread::spawn(move || {
                let result = install(&access, &pen, &settings, &cache);
                *watch.lock().unwrap() = match result {
                    Ok(_) => Watch::UntilUnplugged,
                    Err(_) => Watch::Idle,
                };
                update(&window, move |app| match result {
                    Ok(ejected) => {
                        app.set_ejected(ejected);
                        app.set_phase(Phase::Copied);
                    }
                    Err(error) => {
                        app.set_problem(problem(&error));
                        app.set_problem_detail(error.to_string().into());
                        app.set_phase(Phase::Failed);
                    }
                });
            });
        }
    });

    thread::spawn({
        let window = window.as_weak();
        move || {
            loop {
                let found = access.find();
                let phase = watch.lock().unwrap().step(&access, &found);
                update(&window, move |app| show_pen(app, &found, phase));
                thread::sleep(POLL);
            }
        }
    });
}

/// Returns whether the disk was closed after the copy.
fn install(
    access: &PenAccess,
    pen: &Pen,
    settings: &Settings,
    cache: &Path,
) -> Result<bool, Error> {
    let original = fetch::original(pen, cache)?;
    let image = build(pen, &original, settings)?;
    let Found::Ready(disk) = access.find() else {
        return Err(std::io::Error::from(std::io::ErrorKind::NotConnected).into());
    };
    device::copy_to_pen(&disk.root, disk.free, &image.bytes)?;
    Ok(access.eject(&disk).is_ok())
}

/// What the app waits for after it copied the file.
enum Watch {
    Idle,
    UntilUnplugged,
    UntilConnected,
}

impl Watch {
    fn step(&mut self, access: &PenAccess, found: &Found) -> Option<Phase> {
        match (&self, found) {
            (Self::UntilUnplugged, Found::Missing) => {
                *self = Self::UntilConnected;
                None
            }
            (Self::UntilConnected, Found::Closed) => {
                // The next pass sees the open disk. If this fails, the parent can open it.
                let _ = access.open();
                None
            }
            (Self::UntilConnected, Found::Ready(disk)) => {
                let (next, phase) = match device::update_state(&disk.root).ok()? {
                    UpdateState::NoFile | UpdateState::Confirmed => (Self::Idle, Phase::Done),
                    UpdateState::Waiting => (Self::UntilUnplugged, Phase::NotInstalled),
                };
                *self = next;
                Some(phase)
            }
            _ => None,
        }
    }
}

fn update(window: &Weak<AppWindow>, change: impl FnOnce(&App) + Send + 'static) {
    // An error means that the window is already closed.
    let _ = window.upgrade_in_event_loop(move |window| change(&window.global::<App>()));
}

fn show_pen(app: &App, found: &Found, phase: Option<Phase>) {
    app.set_pen(match found {
        Found::Missing => PenState::Missing,
        Found::Closed => PenState::Closed,
        Found::Ready(disk) => {
            app.set_books(disk.books as i32);
            app.set_free((disk.free / 1_000_000_000).to_string().into());
            app.set_pen_error("".into());
            PenState::Ready
        }
    });
    if let Some(phase) = phase {
        app.set_phase(phase);
    }
}

fn problem(error: &Error) -> Problem {
    match error {
        Error::Download(_) => Problem::Offline,
        Error::UnknownFirmware(_) => Problem::NewFirmware,
        Error::NoSpace => Problem::NoSpace,
        Error::BadCopy => Problem::BadCopy,
        Error::Io(e) if e.kind() == std::io::ErrorKind::NotConnected => Problem::NoPen,
        _ => Problem::Other,
    }
}

fn set_language(app: &App, czech: bool) {
    app.set_czech(czech);
    let language = if czech { "cs" } else { "" };
    slint::select_bundled_translation(language).expect("the translation is part of the program");
}

fn selected_pen(app: &App) -> Pen {
    let id = if app.get_usb_c() {
        "pen-2.0"
    } else {
        "pen-1.0"
    };
    pens::by_id(id).expect("the pen definition is part of the program")
}

/// The original loudness depends on the pen. An untouched slider follows the selected pen.
fn follow_pen_loudness(app: &App) {
    let new = selected_pen(app).start_loudness.into();
    let mut choices = app.get_c();
    if choices.loudness == app.get_original_loudness() {
        choices.loudness = new;
        app.set_c(choices);
    }
    app.set_original_loudness(new);
}

fn save(app: &App, folders: &Folders) {
    let saved = Saved {
        czech: app.get_czech(),
        pen: selected_pen(app).id,
        settings: to_settings(app),
    };
    if let Err(error) = saved.store(folders) {
        eprintln!("the settings were not saved: {error}");
    }
}

fn to_choices(s: &Settings, original_loudness: u8) -> Choices {
    let seconds = match s.tap_lock {
        Some(TapLock::Seconds(seconds)) => Some(seconds),
        Some(TapLock::UntilEnd) => None,
        None => Some(DEFAULT_SECONDS),
    };
    Choices {
        plus_off: s.plus_off,
        minus_off: s.minus_off,
        repeat_off: s.repeat_off,
        music_off: s.music_off,
        power_off_blocked: s.power_off_blocked,
        bluetooth_off: s.bluetooth_off,
        tap_lock: s.tap_lock.is_some(),
        tap_limit: seconds.is_some(),
        tap_seconds: seconds.unwrap_or(DEFAULT_SECONDS).into(),
        quizzes_off: s.quizzes_off,
        loudness: s.loudness.unwrap_or(original_loudness).into(),
        loudness_locked: s.loudness_locked,
        goodbye_off: s.goodbye_off,
        reminder_off: s.reminder_off,
    }
}

fn to_settings(app: &App) -> Settings {
    let c = app.get_c();
    let loudness = c.loudness != app.get_original_loudness();
    Settings {
        plus_off: c.plus_off,
        minus_off: c.minus_off,
        repeat_off: c.repeat_off,
        music_off: c.music_off,
        power_off_blocked: c.power_off_blocked,
        bluetooth_off: c.bluetooth_off,
        tap_lock: c.tap_lock.then_some(if c.tap_limit {
            TapLock::Seconds(c.tap_seconds as u16)
        } else {
            TapLock::UntilEnd
        }),
        quizzes_off: c.quizzes_off,
        loudness: loudness.then_some(c.loudness as u8),
        loudness_locked: c.loudness_locked,
        goodbye_off: c.goodbye_off,
        reminder_off: c.reminder_off,
    }
}
