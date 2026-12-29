//! Instrumented desktop builds only. Buffer samples until shutdown so
//! writing the trace never delays a step or a picker repaint.
use super::*;
use std::io::Write;

#[derive(Default)]
struct Samples {
    start: Option<Instant>,
    moves: usize,
    uploads: usize,
    rows: Vec<(&'static str, u128, u128, usize, usize, u32, u64)>,
}
thread_local! {
    static SAMPLES: RefCell<Samples> = RefCell::default();
    static SCALE: Option<u32> = env::var("DESKTOP_TEST_SCALE").ok().and_then(|s|s.parse().ok());
}
pub fn scale() -> Option<f32> {
    SCALE.with(|v| v.map(|n| n as f32 / 100.))
}
pub fn begin() {
    if scale().is_some() {
        SAMPLES.with_borrow_mut(|s| s.start = Some(Instant::now()));
    }
}
pub fn moved(upload: bool) {
    SAMPLES.with_borrow_mut(|s| {
        s.moves += 1;
        s.uploads += usize::from(upload);
    });
}
pub fn record(kind: &'static str, start: Instant, side: u32, detail: u64) {
    SAMPLES.with_borrow_mut(|s| {
        if let Some(origin) = s.start {
            s.rows.push((
                kind,
                origin.elapsed().as_micros(),
                start.elapsed().as_micros(),
                s.moves,
                s.uploads,
                side,
                detail,
            ));
        }
    });
}
pub fn save() -> io::Result<()> {
    if let Some(scale) = SCALE.with(|s| *s)
        && let Some(dir) = env::var_os("DESKTOP_CAPTURE")
    {
        let path = PathBuf::from(dir).join(format!("turn-{scale}.csv"));
        let mut f = io::BufWriter::new(fs::File::create(path)?);
        writeln!(
            f,
            "kind,end_us,duration_us,placements,uploads,side,refresh_or_worker_us"
        )?;
        SAMPLES.with_borrow(|s| {
            for (kind, end, cost, moves, uploads, side, detail) in &s.rows {
                writeln!(f, "{kind},{end},{cost},{moves},{uploads},{side},{detail}")?;
            }
            f.flush()
        })?;
    }
    Ok(())
}
