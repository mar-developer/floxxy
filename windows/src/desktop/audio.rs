//! Preload each local WAV into its own player on an MTA worker. A burst
//! replaces pending cues of the same kind instead of building a backlog.
use super::*;
use std::sync::{
    Arc, Mutex,
    mpsc::{self, SyncSender},
};
use windows::{
    Media::{
        Core::MediaSource,
        Playback::{MediaPlayer, MediaPlayerAudioCategory},
    },
    Storage::StorageFile,
    Win32::System::WinRT::*,
    core::HSTRING,
};

#[derive(Default)]
struct PendingAudio {
    silence: bool,
    cues: BTreeMap<&'static str, f32>,
    level: Option<f32>,
}

pub struct Audio {
    pending: Arc<Mutex<PendingAudio>>,
    notify: SyncSender<()>,
}

impl Audio {
    pub fn new() -> Self {
        let pending = Arc::new(Mutex::new(PendingAudio::default()));
        let inbox = pending.clone();
        let (notify, rx) = mpsc::sync_channel(1);
        let _ = std::thread::Builder::new()
            .name("Playback".into())
            .spawn(move || {
                let Ok(exe) = env::current_exe() else { return };
                if unsafe { RoInitialize(RO_INIT_MULTITHREADED) }.is_err() {
                    return;
                }
                let mut players = BTreeMap::new();
                let Some(dir) = exe.parent() else {
                    return;
                };
                for sound in SOUNDS_LIST {
                    let name = clip(sound);
                    let path = wav(dir, sound);
                    if path.is_file()
                        && let Ok(player) = load(&path)
                    {
                        players.insert(name, (player, 0.));
                    }
                }
                if !players.is_empty() {
                    let mut level = 1.;
                    while rx.recv().is_ok() {
                        let mut batch = std::mem::take(&mut *inbox.lock().unwrap());
                        if let Some(new) = batch.level {
                            level = new;
                        }
                        for (name, (player, gain)) in &mut players {
                            if batch.silence {
                                let _ = player.Pause();
                            }
                            if let Some(new) = batch.cues.remove(name) {
                                *gain = new;
                                let _ = player.Pause();
                                let _ = player
                                    .PlaybackSession()
                                    .and_then(|s| s.SetPosition(Default::default()));
                                let _ = player.SetVolume((level * *gain) as f64);
                                let _ = player.Play();
                            } else if batch.level.is_some() {
                                let _ = player.SetVolume((level * *gain) as f64);
                            }
                        }
                    }
                }
                for (player, _) in players.into_values() {
                    let _ = player.Close();
                }
                unsafe {
                    RoUninitialize();
                }
            });
        Self { pending, notify }
    }
    pub fn play(&self, cue: Cue, s: &Settings) {
        if s.gain(cue) <= 0. {
            return;
        }
        let mut batch = self.pending.lock().unwrap();
        batch.cues.insert(clip(cue.sound), cue.gain.clamp(0., 1.));
        batch.level = Some(s.volume as f32 / 100.);
        let _ = self.notify.try_send(());
    }
    pub fn level(&self, s: &Settings) {
        let mut batch = self.pending.lock().unwrap();
        batch.level = Some(s.volume as f32 / 100.);
        if !s.sounds || s.paused {
            batch.cues.clear();
            batch.silence = true;
        }
        let _ = self.notify.try_send(());
    }
}
fn load(path: &Path) -> windows::core::Result<MediaPlayer> {
    prepare(path, |_| Ok(()))
}
fn source(path: &Path) -> windows::core::Result<MediaSource> {
    let file = StorageFile::GetFileFromPathAsync(&HSTRING::from(path.as_os_str()))?.join()?;
    MediaSource::CreateFromStorageFile(&file)
}
fn prepare(
    path: &Path,
    before_open: impl FnOnce(&MediaPlayer) -> windows::core::Result<()>,
) -> windows::core::Result<MediaPlayer> {
    let player = MediaPlayer::new()?;
    player.SetAutoPlay(false)?;
    player.CommandManager()?.SetIsEnabled(false)?;
    player.SetAudioCategory(MediaPlayerAudioCategory::SoundEffects)?;
    before_open(&player)?;
    player.SetSource(&source(path)?)?;
    Ok(player)
}

// Only the Windows desktop runner probes the playback clock. This is a
// decoder/startup measurement, not a measurement of speaker latency.
#[test]
fn probe_muted_playback_on_windows_runner() {
    if env::var("GITHUB_ACTIONS").as_deref() != Ok("true") {
        return;
    }
    fn probe() -> windows::core::Result<()> {
        let exe = env::current_exe().unwrap();
        let dir = exe.parent().unwrap().parent().unwrap();
        let mut players = BTreeMap::new();
        let outputs = unsafe { windows_sys::Win32::Media::Audio::waveOutGetNumDevs() };
        println!("Windows audio output devices: {outputs}");
        let started = Instant::now();
        for sound in SOUNDS_LIST {
            use windows::{
                Foundation::TypedEventHandler, Media::Playback::MediaPlayerFailedEventArgs,
            };
            let name = clip(sound);
            // Source opening is independent of the audio endpoint. Even
            // a headless runner must resolve every clip and its duration.
            let media = source(&wav(dir, sound))?;
            let (opened, ready) = mpsc::channel();
            media.OpenOperationCompleted(&TypedEventHandler::new(move |_, _| {
                let _ = opened.send(());
                Ok(())
            }))?;
            let opening = media.OpenAsync()?;
            ready
                .recv_timeout(Duration::from_secs(10))
                .unwrap_or_else(|e| panic!("No source event for {name}. {e}"));
            opening
                .join()
                .unwrap_or_else(|e| panic!("Source failed for {name}. {e}"));
            let duration = media.Duration()?.Value()?.duration;
            assert!(duration > 0, "No audio data for {name}");
            println!("Source opened for {name}, duration {duration} ticks");
            media.Close()?;
            if outputs == 0 {
                continue;
            }
            let (tx, rx) = mpsc::channel();
            let success = tx.clone();
            let player = prepare(&wav(dir, sound), |p| {
                p.SetIsMuted(true)?;
                p.MediaOpened(&TypedEventHandler::new(move |_, _| {
                    let _ = success.send(Ok(()));
                    Ok(())
                }))?;
                p.MediaFailed(
                    &TypedEventHandler::<MediaPlayer, MediaPlayerFailedEventArgs>::new(
                        move |_, info| {
                            let error = info.ok()?;
                            let _ = tx.send(Err(format!(
                                "{:?} {:?} {:?}",
                                error.Error(),
                                error.ExtendedErrorCode(),
                                error.ErrorMessage()
                            )));
                            Ok(())
                        },
                    ),
                )?;
                Ok(())
            })
            .unwrap_or_else(|e| panic!("Unable to load {name}. {e}"));
            rx.recv_timeout(Duration::from_secs(10))
                .unwrap_or_else(|e| panic!("Missing open event for {name}. {e}"))
                .unwrap_or_else(|e| panic!("MediaFailed for {name}. {e}"));
            assert!(
                player.PlaybackSession()?.NaturalDuration()?.duration > 0,
                "Empty clip {name}"
            );
            println!("MediaOpened for {name}");
            players.insert(name, player);
        }
        if outputs == 0 {
            println!(
                "No playback endpoint. Verified all source open events in {:?}. No speaker timing.",
                started.elapsed()
            );
            return Ok(());
        }
        println!(
            "Prepared {} muted media sources in {:?}",
            players.len(),
            started.elapsed()
        );
        let player = &players["cluck"];
        let session = player.PlaybackSession()?;
        for pass in ["First cluck", "Restarted cluck"] {
            player.Pause()?;
            session.SetPosition(Default::default())?;
            let start = Instant::now();
            player.Play()?;
            while session.Position()?.duration == 0 && start.elapsed() < Duration::from_secs(2) {
                std::thread::sleep(Duration::from_millis(1));
            }
            if session.Position()?.duration == 0 {
                println!("{pass} playback clock did not advance in two seconds.");
                break;
            }
            println!(
                "{pass} playback clock observed advancing after {:?}",
                start.elapsed()
            );
            std::thread::sleep(Duration::from_millis(500));
        }
        for player in players.into_values() {
            player.Close()?;
        }
        Ok(())
    }
    unsafe { RoInitialize(RO_INIT_MULTITHREADED) }.unwrap();
    let result = probe();
    unsafe { RoUninitialize() };
    result.expect("Windows must open every staged clip");
}
