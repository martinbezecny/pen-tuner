//! Draws the window in memory and clicks through an installation. A folder is the pen.
//!
//! With `PEN_TUNER_PICTURES=<folder>`, the test saves a picture of each page there.

use super::*;
use i_slint_backend_testing::ElementHandle;
use pen_tuner_core::device::UPDATE_FILE;
use slint::{
    PhysicalSize, PlatformError, Rgb8Pixel,
    platform::{
        EventLoopProxy, Platform, WindowAdapter,
        software_renderer::{MinimalSoftwareWindow, RepaintBufferType},
    },
};
use std::{
    fs,
    io::Write,
    path::PathBuf,
    rc::Rc,
    time::{Duration, Instant},
};

type Event = Box<dyn FnOnce() + Send>;

#[derive(Clone, Default)]
struct Queue(Arc<Mutex<Vec<Event>>>);

impl EventLoopProxy for Queue {
    fn quit_event_loop(&self) -> Result<(), slint::EventLoopError> {
        Ok(())
    }

    fn invoke_from_event_loop(&self, event: Event) -> Result<(), slint::EventLoopError> {
        self.0.lock().unwrap().push(event);
        Ok(())
    }
}

struct MemoryPlatform {
    window: Rc<MinimalSoftwareWindow>,
    queue: Queue,
    start: Instant,
}

impl Platform for MemoryPlatform {
    fn create_window_adapter(&self) -> Result<Rc<dyn WindowAdapter>, PlatformError> {
        Ok(self.window.clone())
    }

    fn duration_since_start(&self) -> Duration {
        self.start.elapsed()
    }

    fn new_event_loop_proxy(&self) -> Option<Box<dyn EventLoopProxy>> {
        Some(Box::new(self.queue.clone()))
    }
}

struct Screen {
    app: AppWindow,
    window: Rc<MinimalSoftwareWindow>,
    queue: Queue,
    pictures: Option<PathBuf>,
}

impl Screen {
    fn global(&self) -> App<'_> {
        self.app.global::<App>()
    }

    fn wait(&self, what: &str, done: impl Fn(&App) -> bool) {
        let start = Instant::now();
        loop {
            slint::platform::update_timers_and_animations();
            let events = std::mem::take(&mut *self.queue.0.lock().unwrap());
            events.into_iter().for_each(|event| event());
            if done(&self.global()) {
                return;
            }
            assert!(start.elapsed() < Duration::from_secs(20), "timeout: {what}");
            thread::sleep(Duration::from_millis(10));
        }
    }

    fn click(&self, label: &str) {
        // The search does not find controls that are scrolled out of view.
        self.window.set_size(PhysicalSize::new(1120, 1330));
        let element = ElementHandle::find_by_accessible_label(&self.app, label)
            .next()
            .unwrap_or_else(|| panic!("no element with the label {label:?}"));
        element.invoke_accessible_default_action();
    }

    fn picture(&self, name: &str, width: u32, height: u32) {
        let Some(folder) = &self.pictures else { return };
        self.window.set_size(PhysicalSize::new(width, height));
        slint::platform::update_timers_and_animations();
        self.window.request_redraw();
        let mut pixels = vec![Rgb8Pixel::default(); (width * height) as usize];
        self.window.draw_if_needed(|renderer| {
            renderer.render(&mut pixels, width as usize);
        });
        let mut file = fs::File::create(folder.join(format!("{name}.ppm"))).unwrap();
        writeln!(file, "P6 {width} {height} 255").unwrap();
        let bytes: Vec<u8> = pixels.iter().flat_map(|p| [p.r, p.g, p.b]).collect();
        file.write_all(&bytes).unwrap();
    }
}

#[test]
fn install_from_the_window() {
    let window = MinimalSoftwareWindow::new(RepaintBufferType::NewBuffer);
    let queue = Queue::default();
    slint::platform::set_platform(Box::new(MemoryPlatform {
        window: window.clone(),
        queue: queue.clone(),
        start: Instant::now(),
    }))
    .unwrap();

    let temp = tempfile::tempdir_in(env!("CARGO_MANIFEST_DIR")).unwrap();
    let folders = Folders {
        config: temp.path().join("config"),
        cache: temp.path().join("cache"),
    };
    let pen_folder = temp.path().join("pen");
    let unplugged = temp.path().join("unplugged");

    let pen = pens::by_id("pen-2.0").unwrap();
    let source =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../firmware/pen-2.0/updatea.chp");
    let Ok(original) = fs::read(&source) else {
        eprintln!("SKIPPED: {} is missing", source.display());
        return;
    };
    fs::create_dir_all(&folders.cache).unwrap();
    fs::write(folders.cache.join("pen-2.0.chp"), &original).unwrap();

    let screen = Screen {
        app: AppWindow::new().unwrap(),
        window,
        queue,
        pictures: std::env::var_os("PEN_TUNER_PICTURES").map(PathBuf::from),
    };
    start(&screen.app, PenAccess::Folder(pen_folder.clone()), &folders);
    screen.app.show().unwrap();
    set_language(&screen.global(), false);

    assert_eq!(screen.global().invoke_changes(), 0);
    screen.picture("01-no-pen", 1120, 760);
    fs::create_dir(&pen_folder).unwrap();
    screen.wait("pen found", |app| app.get_pen() == PenState::Ready);
    screen.picture("02-settings", 1120, 1330);
    screen.picture("03-settings-small", 947, 508);

    screen.click("One recording at a time");
    screen.click("Lock the loudness");
    screen.click("Turn off quizzes");
    screen.click("Čeština");
    screen.picture("04-settings-czech", 1120, 760);
    screen.click("English");

    screen.click("Pen 1.0");
    assert!(!screen.global().get_usb_c());
    screen.picture("05-pen-1.0", 1120, 760);
    screen.click("Pen 2.0");
    screen.click("Install on the pen");
    assert_eq!(screen.global().get_phase(), Phase::Working);
    screen.picture("09-working", 1120, 760);
    screen.wait("copied", |app| app.get_phase() != Phase::Working);
    assert_eq!(screen.global().get_phase(), Phase::Copied);
    screen.picture("10-copied", 1120, 760);
    screen.picture("10-copied-small", 947, 508);
    screen.global().set_usb_c(false);
    screen.picture("10-copied-pen-1.0", 1120, 760);
    screen.global().set_usb_c(true);

    let expected = Settings {
        tap_lock: Some(TapLock::Seconds(DEFAULT_SECONDS)),
        loudness_locked: true,
        quizzes_off: true,
        ..Settings::default()
    };
    let image = build(&pen, &original, &expected).unwrap();
    let file = pen_folder.join(UPDATE_FILE);
    assert!(fs::read(&file).unwrap() == image.bytes);
    assert_eq!(Saved::load(&folders).settings, expected);

    let unplug = || {
        fs::rename(&pen_folder, &unplugged).unwrap();
        screen.wait("pen away", |app| app.get_pen() == PenState::Missing);
    };
    let connect = || fs::rename(&unplugged, &pen_folder).unwrap();

    unplug();
    connect();
    screen.wait("not installed", |app| {
        app.get_phase() == Phase::NotInstalled
    });
    screen.picture("11-not-installed", 1120, 760);

    // The pen deletes the file at the first start after the update.
    unplug();
    fs::remove_file(unplugged.join(UPDATE_FILE)).unwrap();
    connect();
    screen.wait("done", |app| app.get_phase() == Phase::Done);
    screen.picture("12-done", 1120, 760);

    screen.click("About");
    screen.picture("13-about", 1120, 760);
    screen.click("Back");
    assert_eq!(screen.global().get_page(), Page::Install);
    screen.click("All settings");

    screen.click("Put the original pen software back");
    screen.wait("restored", |app| app.get_phase() == Phase::Copied);
    assert!(fs::read(&file).unwrap() == original);
}
