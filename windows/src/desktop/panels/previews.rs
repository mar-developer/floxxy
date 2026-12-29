//! A single worker with one outstanding request. Cache complete turns only
//! when they fit. Stream larger turns at the same cadence. Under sustained
//! load, trade pixel density for motion without shrinking the logical tile.
use super::*;
use std::sync::{
    Arc,
    mpsc::{self, Receiver, SyncSender},
};
type Pixels = Arc<[u8]>;
type Frame = Vec<(ChickenId, Pixels)>;
type Request = (usize, Option<ChickenId>);
const TURN: f32 = 4.;
const FRAMES: usize = 80;
const CACHE_BYTES: usize = 32 * 1024 * 1024;

pub struct Previews {
    requested: u32,
    pub side: u32,
    requests: SyncSender<Request>,
    ready: Receiver<(u32, Frame, Duration)>,
    pub cost: Duration,
    pending: bool,
    last: Option<Request>,
    current: Frame,
}

impl Previews {
    pub fn resize(slot: &mut Option<Self>, side: u32, only: Option<ChickenId>) -> Result<()> {
        if slot.as_ref().is_some_and(|p| p.requested == side) {
            return Ok(());
        }
        let mut worker = Self::new(side, only)?;
        if let Some(old) = slot.take() {
            worker.current = old.current;
            worker.side = old.side;
        }
        *slot = Some(worker);
        Ok(())
    }
    fn new(side: u32, only: Option<ChickenId>) -> Result<Self> {
        let ids: Vec<_> = Engine::catalog()
            .iter()
            .map(|c| c.id)
            .filter(|id| only.is_none_or(|one| one == *id))
            .collect();
        let (requests, rx) = mpsc::sync_channel::<Request>(1);
        let (tx, ready) = mpsc::sync_channel(1);
        std::thread::Builder::new()
            .name("Chicken previews".into())
            .spawn(move || {
                // Also bound the cost of one streamed frame for very large catalogs.
                let bound = (CACHE_BYTES / 4 / ids.len().max(1)).isqrt() as u32;
                let mut density = side.clamp(1, bound.max(1));
                let mut slow = 0;
                let mut cache = BTreeMap::new();
                while let Ok((angle, single)) = rx.recv() {
                    let start = Instant::now();
                    let fits =
                        4 * density as usize * density as usize * ids.len() * FRAMES <= CACHE_BYTES;
                    let frame = ids
                        .iter()
                        .map(|&id| {
                            let i = if single.is_none_or(|s| s == id) {
                                angle
                            } else {
                                0
                            };
                            let render = || {
                                Pixels::from(Engine::preview(
                                    id,
                                    TURN * i as f32 / FRAMES as f32,
                                    density,
                                    PixelOrder::Bgra,
                                ))
                            };
                            let pixels = if fits || i == 0 {
                                cache.entry((i, id.0)).or_insert_with(render).clone()
                            } else {
                                render()
                            };
                            (id, pixels)
                        })
                        .collect();
                    let cost = start.elapsed();
                    if tx.send((density, frame, cost)).is_err() {
                        break;
                    }
                    if cost > Duration::from_millis(25) {
                        slow += 1;
                    } else {
                        slow = 0;
                    }
                    if slow >= 2 && density > 64 {
                        density = (density * 3 / 4).max(64);
                        cache.clear();
                        slow = 0;
                    }
                }
            })?;
        Ok(Self {
            requested: side,
            side,
            requests,
            ready,
            cost: Duration::ZERO,
            pending: false,
            last: None,
            current: vec![],
        })
    }
    pub fn update(&mut self, time: f32, single: Option<ChickenId>, still: bool) -> bool {
        let mut changed = false;
        if let Ok((side, frame, cost)) = self.ready.try_recv() {
            self.pending = false;
            self.side = side;
            self.cost = cost;
            self.current = frame;
            changed = true;
        }
        let frame = if still {
            0
        } else {
            ((time % TURN) * FRAMES as f32 / TURN) as usize
        };
        let request = (frame, single);
        if !self.pending && Some(request) != self.last && self.requests.try_send(request).is_ok() {
            self.pending = true;
            self.last = Some(request);
        }
        changed
    }
    pub fn get(&self, id: ChickenId) -> Option<&[u8]> {
        self.current
            .iter()
            .find(|(key, _)| *key == id)
            .map(|(_, data)| data.as_ref())
    }
    pub fn wait_for_first(&mut self) -> Result<()> {
        self.update(0., None, true);
        (self.side, self.current, self.cost) = self.ready.recv_timeout(Duration::from_secs(10))?;
        self.pending = false;
        Ok(())
    }
}
