//! The parts of the app that don't require a Windows desktop.
use crate::{Engine, interface::*};
use std::{collections::BTreeMap, fs, io, path::Path};

pub fn screen(left: i32, top: i32, right: i32, bottom: i32, dpi: u32) -> Screen {
    Screen {
        frame: Rect {
            x: left as f32,
            y: top as f32,
            w: (right - left) as f32,
            h: (bottom - top) as f32,
        },
        units_per_point: dpi as f32 / 96.,
        pixels_per_unit: 1.,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Bounds {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}
impl From<&Picture<'_>> for Bounds {
    fn from(p: &Picture) -> Self {
        Self {
            x: p.x.round() as i32,
            y: p.y.round() as i32,
            w: p.w.round() as i32,
            h: p.h.round() as i32,
        }
    }
}

#[derive(Default)]
pub struct Events {
    pressed: u8,
    scroll: f32,
}
impl Events {
    pub fn merge(&mut self, other: Self) {
        self.record(other.pressed, other.scroll);
    }
    pub fn record(&mut self, buttons: u8, notches: f32) {
        self.pressed |= buttons;
        self.scroll += notches;
    }
    pub fn input<'a>(
        &mut self,
        dt: f32,
        pointer: Point,
        held: Buttons,
        screens: &'a [Screen],
    ) -> Input<'a> {
        let pending = std::mem::take(self);
        Input {
            dt,
            pointer,
            held,
            screens,
            pressed: Buttons(pending.pressed),
            scroll: pending.scroll,
        }
    }
}

/// Drop stale windows and reuse the others by id, regardless of drawing order.
pub fn reconcile<'a, T, E>(
    windows: &mut BTreeMap<u32, T>,
    pictures: impl Iterator<Item = Picture<'a>>,
    mut present: impl FnMut(Option<T>, Picture<'a>) -> Result<T, E>,
) -> Result<(), E> {
    let mut previous = std::mem::take(windows);
    for p in pictures {
        windows.insert(p.id, present(previous.remove(&p.id), p)?);
    }
    Ok(())
}

#[derive(Debug, PartialEq, Clone, Copy)]
pub struct Settings {
    pub chicken: ChickenId,
    pub size: Size,
    pub sounds: bool,
    pub volume: u8,
    /// Session only. Every launch starts with the chicken visible.
    pub paused: bool,
    pub screenshots: bool,
    pub startup: bool,
}
impl Default for Settings {
    fn default() -> Self {
        let catalog = Engine::catalog();
        let ruby = catalog
            .iter()
            .find(|item| item.name == "Ruby")
            .or_else(|| catalog.first());
        Self {
            chicken: ruby.map_or(ChickenId(0), |c| c.id),
            size: Size::Medium,
            sounds: true,
            volume: 75,
            paused: false,
            screenshots: false,
            startup: false,
        }
    }
}
impl Settings {
    pub fn apply(&self, sim: &mut impl Sim) {
        if self.chicken != sim.chicken() {
            sim.set_chicken(self.chicken);
        }
        if self.size != sim.size() {
            sim.set_size(self.size);
        }
        if self.paused != sim.paused() {
            sim.set_paused(self.paused);
        }
    }
    fn read(path: &Path) -> io::Result<Vec<u8>> {
        use io::Read;
        let mut bytes = Vec::new();
        // Limit damage from an accidentally replaced or oversized file.
        fs::File::open(path)?.take(4097).read_to_end(&mut bytes)?;
        if bytes.len() > 4096 {
            bytes.clear();
        }
        Ok(bytes)
    }
    pub fn load(path: &Path) -> Self {
        let bytes = Self::read(path).unwrap_or_default();
        let data = bytes.strip_prefix(b"\xef\xbb\xbf").unwrap_or(&bytes);
        if data
            .split(|&b| b == b'\n')
            .any(|line| line.starts_with(b"paused="))
        {
            // Remove only the old key, even in a partially damaged file.
            // A read-only profile must still start unpaused.
            let mut cleaned = bytes[..bytes.len() - data.len()].to_vec();
            for line in data.split_inclusive(|&b| b == b'\n') {
                if !line.starts_with(b"paused=") {
                    cleaned.extend_from_slice(line);
                }
            }
            let _ = Self::replace(path, &cleaned);
        }
        Self::parse(&String::from_utf8_lossy(data))
    }
    fn parse(text: &str) -> Self {
        let mut s = Self::default();
        for (k, v) in text.lines().filter_map(|l| l.split_once('=')) {
            match k {
                "chicken" => {
                    if let Ok(id) = v.parse()
                        && Engine::catalog().iter().any(|c| c.id.0 == id)
                    {
                        s.chicken = ChickenId(id);
                    }
                }
                "size" => {
                    s.size = match v {
                        "small" => Size::Small,
                        "large" => Size::Large,
                        _ => Size::Medium,
                    }
                }
                "sounds" => s.sounds = v.parse().unwrap_or(s.sounds),
                "volume" => s.volume = v.parse::<u8>().unwrap_or(s.volume).min(100),
                "screenshots" => s.screenshots = v.parse().unwrap_or(s.screenshots),
                "startup" => s.startup = v.parse().unwrap_or(s.startup),
                _ => {}
            }
        }
        s
    }
    pub fn save(&self, path: &Path) -> io::Result<()> {
        let Self {
            chicken: ChickenId(id),
            size,
            sounds,
            volume,
            paused: _,
            screenshots,
            startup,
        } = self;
        let size = match size {
            Size::Small => "small",
            Size::Medium => "medium",
            Size::Large => "large",
        };
        let text = format!(
            "chicken={id}\nsize={size}\nsounds={sounds}\nvolume={volume}\nscreenshots={screenshots}\nstartup={startup}\n"
        );
        fs::create_dir_all(path.parent().unwrap())?;
        Self::replace(path, text.as_bytes())
    }
    #[cfg(feature = "store")]
    pub fn import_once(path: &Path, previous: &Path) {
        if !matches!(path.try_exists(), Ok(false)) {
            return;
        }
        // A missing or oversized source starts a new profile. Other read
        // errors and failed saves leave no marker, so the next launch retries.
        let bytes = match Self::read(previous) {
            Ok(bytes) => bytes,
            Err(e) if e.kind() == io::ErrorKind::NotFound => Vec::new(),
            Err(_) => return,
        };
        // Even legacy cleanup must leave the free copy alone.
        let _ = Self::replace(path, &bytes);
    }
    fn replace(path: &Path, bytes: &[u8]) -> io::Result<()> {
        let tmp = path.with_extension("tmp");
        fs::write(&tmp, bytes)?;
        fs::rename(tmp, path)
    }
    pub fn gain(&self, cue: Cue) -> f32 {
        if self.sounds && !self.paused {
            cue.gain.clamp(0., 1.) * self.volume as f32 / 100.
        } else {
            0.
        }
    }
}
pub const SOUNDS_LIST: [Sound; 8] = [
    Sound::Cluck,
    Sound::Peck,
    Sound::Squawk,
    Sound::Flap,
    Sound::Crow,
    Sound::Cheep,
    Sound::Coo,
    Sound::EggPop,
];
pub fn wav(dir: &Path, sound: Sound) -> std::path::PathBuf {
    dir.join(format!("{}.wav", clip(sound)))
}

pub fn clip(sound: Sound) -> &'static str {
    match sound {
        Sound::Cluck => "cluck",
        Sound::Peck => "peck",
        Sound::Squawk => "squawk",
        Sound::Flap => "flap",
        Sound::Crow => "crow",
        Sound::Cheep => "cheep",
        Sound::Coo => "coo",
        Sound::EggPop => "egg-pop",
    }
}

/// Only consecutive drawing failures count against one recovery window.
#[derive(Default)]
pub struct Failures(Option<(std::time::Instant, std::time::Instant)>);
impl Failures {
    pub fn prolonged(&mut self, now: std::time::Instant) -> bool {
        use std::time::Duration;
        let (start, last) = self.0.get_or_insert((now, now));
        if now.duration_since(*last) > Duration::from_secs(1) {
            *start = now;
        }
        *last = now;
        now.duration_since(*start) >= Duration::from_secs(8)
    }
    pub fn clear(&mut self) {
        self.0 = None;
    }
}

#[test]
fn isolated_draw_errors_across_lock_do_not_accumulate() {
    use std::time::{Duration, Instant};
    let mut failures = Failures::default();
    let start = Instant::now();
    assert!(!failures.prolonged(start));
    for seconds in 60..68 {
        assert!(!failures.prolonged(start + Duration::from_secs(seconds)));
    }
    assert!(failures.prolonged(start + Duration::from_secs(68)));
    failures.clear();
    assert!(!failures.prolonged(start + Duration::from_secs(69)));
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn mixed_dpi_preserves_negative_physical_coordinates() {
        let a = screen(-1920, -140, 0, 940, 144);
        let b = screen(0, 0, 1280, 720, 96);
        assert_eq!(
            a.frame,
            Rect {
                x: -1920.,
                y: -140.,
                w: 1920.,
                h: 1080.
            }
        );
        assert_eq!(a.units_per_point, 1.5);
        assert_eq!(b.units_per_point, 1.);
        assert_eq!(a.pixels_per_unit, b.pixels_per_unit);
        assert_eq!(
            Bounds::from(&picture(1)),
            Bounds {
                x: -24,
                y: -7,
                w: 1,
                h: 1
            }
        );
    }
    fn picture(id: u32) -> Picture<'static> {
        Picture {
            id,
            x: -23.8,
            y: -7.1,
            w: 1.,
            h: 1.,
            width_px: 1,
            height_px: 1,
            pixels: &[0; 4],
            changed: false,
        }
    }
    #[test]
    fn reorder_remove_and_recreate() {
        let mut windows = BTreeMap::from([(4, 10), (9, 11), (8, 12)]);
        let mut show = |ids: &[u32]| {
            reconcile(&mut windows, ids.iter().copied().map(picture), |old, _| {
                Ok::<_, ()>(old.unwrap_or(20))
            })
            .unwrap();
            windows.clone()
        };
        assert_eq!(
            show(&[9, 4, 7]),
            BTreeMap::from([(4, 10), (7, 20), (9, 11)])
        );
        assert!(show(&[]).is_empty());
        assert_eq!(show(&[9]), BTreeMap::from([(9, 20)]));
    }
    #[test]
    fn quick_clicks_and_fractional_wheel_are_consumed_once() {
        let mut e = Events::default();
        e.record(1, 0.5);
        e.record(6, -0.25);
        let mut next = || e.input(0., Point { x: 0., y: 0. }, Buttons(0), &[]);
        let first = next();
        assert_eq!((first.held.0, first.pressed.0, first.scroll), (0, 7, 0.25));
        let second = next();
        assert_eq!((second.pressed.0, second.scroll), (0, 0.));
    }
    #[test]
    #[cfg(feature = "store")]
    fn store_import_is_one_way_and_happens_once() {
        let folder = std::env::temp_dir().join(format!("floxxy-import-{}", std::process::id()));
        fs::create_dir(&folder).unwrap();
        let free = folder.join("free.txt");
        let store = folder.join("store.txt");
        let original = b"paused=true\nvolume=25\nsize=large\nscreenshots=true\n";
        fs::write(&free, original).unwrap();
        Settings::import_once(&store, &free);
        let imported = Settings::load(&store);
        assert_eq!(imported.volume, 25);
        assert_eq!(imported.size, Size::Large);
        assert!(imported.screenshots);
        assert_eq!(fs::read(&free).unwrap(), original);
        fs::remove_file(&free).unwrap();
        Settings::import_once(&store, &free);
        assert_eq!(Settings::load(&store), imported);
        fs::remove_file(&store).unwrap();
        Settings::import_once(&store, &free);
        fs::write(&free, original).unwrap();
        Settings::import_once(&store, &free);
        assert_eq!(Settings::load(&store), Settings::default());
        fs::remove_dir_all(folder).unwrap();
    }
    #[cfg(feature = "store")]
    #[test]
    fn store_import_retries_read_and_write_failures_but_not_oversized_data() {
        let folder = std::env::temp_dir().join(format!("floxxy-retry-{}", std::process::id()));
        fs::create_dir(&folder).unwrap();
        let free = folder.join("free.txt");
        let store = folder.join("store.txt");

        // A directory produces a non-NotFound read error on Windows and macOS.
        fs::create_dir(&free).unwrap();
        Settings::import_once(&store, &free);
        assert!(!store.exists());
        fs::remove_dir(&free).unwrap();

        fs::write(&free, b"volume=23").unwrap();
        let blocked = store.with_extension("tmp");
        fs::create_dir(&blocked).unwrap();
        Settings::import_once(&store, &free);
        assert_eq!(Settings::load(&store), Settings::default());
        assert!(!store.exists());
        fs::remove_dir(&blocked).unwrap();

        Settings::import_once(&store, &free);
        assert_eq!(Settings::load(&store).volume, 23);
        fs::remove_file(&store).unwrap();
        fs::write(&free, vec![0; 4097]).unwrap();
        Settings::import_once(&store, &free);
        fs::write(&free, b"volume=23").unwrap();
        Settings::import_once(&store, &free);
        assert_eq!(Settings::load(&store), Settings::default());
        fs::remove_dir_all(folder).unwrap();
    }
    #[test]
    fn damaged_preferences_do_not_block_startup() {
        let dir = std::env::temp_dir();
        assert_eq!(Settings::load(&dir), Settings::default());
        let path = dir.join(format!("floxxy-damaged-{}.txt", std::process::id()));
        for bytes in [vec![255], vec![255, 254, 1, 0], vec![0; 4097]] {
            fs::write(&path, bytes).unwrap();
            assert_eq!(Settings::load(&path), Settings::default());
        }
        fs::write(&path, b"\xef\xbb\xbfvolume=24\nsize=\xff\npaused=true").unwrap();
        assert_eq!(
            Settings::load(&path),
            Settings {
                volume: 24,
                ..Settings::default()
            }
        );
        assert_eq!(
            fs::read(&path).unwrap(),
            b"\xef\xbb\xbfvolume=24\nsize=\xff\n"
        );
        fs::remove_file(path).unwrap();
    }
    #[test]
    fn launch_discards_legacy_pause_even_at_login() {
        let path = std::env::temp_dir().join(format!("floxxy-launch-{}.txt", std::process::id()));
        for paused in [true, false] {
            fs::write(
                &path,
                format!("\u{feff}paused={paused}\r\nvolume=36\r\nstartup=true\r\n"),
            )
            .unwrap();
            let loaded = Settings::load(&path);
            assert!(!loaded.paused);
            assert!(loaded.startup);
            assert_eq!(loaded.volume, 36);
            assert_eq!(
                fs::read_to_string(&path).unwrap(),
                "\u{feff}volume=36\r\nstartup=true\r\n"
            );
        }
        fs::remove_file(path).unwrap();
    }
    #[test]
    fn large_chickens_remain_visible_at_high_dpi() {
        let mut engine = Engine::new(Config {
            seed: 1,
            pixel_order: PixelOrder::Bgra,
        });
        engine.set_size(Size::Large);
        for item in Engine::catalog() {
            engine.set_chicken(item.id);
            for dpi in [336, 384, 480] {
                let screens = [screen(-4096, -2048, 0, 2048, dpi)];
                let mut events = Events::default();
                engine.step(&events.input(0.016, Point { x: -2048., y: 0. }, Buttons(0), &screens));
                assert!(engine.picture_count() > 0, "{} at {dpi} dpi", item.name);
                let picture = engine.picture(0);
                assert_eq!(
                    picture.pixels.len(),
                    picture.width_px as usize * picture.height_px as usize * 4
                );
                assert!(
                    picture.pixels.as_chunks::<4>().0.iter().any(|p| p[3] > 0),
                    "{} at {dpi} dpi",
                    item.name
                );
            }
        }
    }
    #[test]
    fn screenshots_are_off_by_default_and_in_older_profiles() {
        assert!(!Settings::default().screenshots);
        assert!(!Settings::parse("volume=75\nstartup=true\n").screenshots);
        assert!(!Settings::parse("screenshots=invalid\n").screenshots);
    }
    #[test]
    fn settings_round_trip() {
        let path =
            std::env::temp_dir().join(format!("floxxy-round-trip-{}.txt", std::process::id()));
        let s = Settings {
            chicken: Engine::catalog().last().unwrap().id,
            size: Size::Small,
            sounds: false,
            volume: 30,
            paused: true,
            screenshots: true,
            startup: true,
        };
        for value in [s, Settings::default()] {
            value.save(&path).unwrap();
            assert!(!fs::read_to_string(&path).unwrap().contains("paused="));
            assert_eq!(
                Settings::load(&path),
                Settings {
                    paused: false,
                    ..value
                }
            );
        }
        fs::remove_file(path).unwrap();
        assert_eq!(
            Settings::parse("volume=160\nchicken=42000\nsize=no"),
            Settings {
                volume: 100,
                ..Settings::default()
            }
        );
    }
    #[test]
    fn every_cue_opens_a_mono_pcm_wav() {
        let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("../sounds");
        for sound in SOUNDS_LIST {
            let pcm = fs::read(wav(&source, sound)).unwrap();
            assert_eq!(&pcm[..4], b"RIFF");
            assert_eq!(&pcm[8..16], b"WAVEfmt ");
            assert_eq!(&pcm[20..24], &[1, 0, 1, 0]);
            assert_eq!(&pcm[24..28], &44100u32.to_le_bytes());
            assert_eq!(&pcm[34..36], &16u16.to_le_bytes());
            assert_eq!(&pcm[36..40], b"data");
            assert!(pcm.len() > 44);
            #[cfg(windows)]
            {
                // Cargo puts unit test executables in <profile>/deps.
                let exe = std::env::current_exe().unwrap();
                let dir = exe.parent().unwrap().parent().unwrap();
                assert_eq!(fs::read(wav(dir, sound)).unwrap(), pcm);
            }
        }
    }
    #[test]
    fn map_and_scale_cues() {
        use Sound::*;
        assert_eq!(
            [Cluck, Peck, Squawk, Flap, Crow, Cheep, Coo, EggPop].map(clip),
            [
                "cluck", "peck", "squawk", "flap", "crow", "cheep", "coo", "egg-pop"
            ]
        );
        let cue = Cue {
            sound: Coo,
            gain: 0.5,
        };
        let mut s = Settings {
            volume: 50,
            ..Settings::default()
        };
        assert_eq!(s.gain(cue), 0.25);
        s.sounds = false;
        assert_eq!(s.gain(cue), 0.);
        s.sounds = true;
        s.paused = true;
        assert_eq!(s.gain(cue), 0.);
    }
}
