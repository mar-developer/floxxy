//! Reuse finished pictures for a single bird at a single scale. Flat colours
//! and the transparent margin pack into long runs, even on a dense screen.
use super::{
    ChickenId, Cycle, PixelOrder,
    letters::{Letter, Span},
};
use crate::Pose;
use crate::sim::tuning::{FORAGE_SAMPLES, LOOK_SAMPLES};
use std::ops::Range;

const MAX_BYTES: usize = 8 * 1024 * 1024;
// Includes pecks and short transitions as well as the loop itself.
const MAX_FRAMES: usize = 448;

#[derive(Clone, Copy, PartialEq)]
struct Key {
    chicken: ChickenId,
    size: f32,
    units: f32,
    pixels: f32,
    order: PixelOrder,
    cycle: Cycle,
}

// A one-byte count keeps the many short edge runs compact. Split
// long stretches of flat colour without losing any pixels.
type Run = (u8, [u8; 4]);

struct Frame {
    pose: Pose,
    rows: Range<usize>,
    runs: Box<[Run]>,
    reused: bool,
    ground_peck: bool,
}

type Stamp = Box<[Span]>;

#[derive(Default)]
pub(super) struct Frames {
    ink: Vec<(Letter, Stamp)>,
    key: Option<Key>,
    frames: Vec<Frame>,
    bytes: usize,
    ground_peck: bool,
    skip_loop: bool,
}

impl Frames {
    #[cfg(test)]
    pub fn count(&self) -> usize {
        self.frames.len() + self.ink.len()
    }
    #[cfg(test)]
    pub fn bytes(&self) -> usize {
        self.bytes
    }
    // A small pointer turn in sleep invalidates the whole breath. While
    // watching, the complete pose key below also checks head and beak aim.
    pub fn select(
        &mut self,
        chicken: ChickenId,
        size: f32,
        place: super::Place,
        order: PixelOrder,
        cycle: Option<Cycle>,
    ) {
        // A hatchling alternates between these two actions. Keep its
        // pecks across looks, even when the looks cannot be stored.
        self.ground_peck = cycle == Some(Cycle::GroundPeck);
        let key = cycle.map(|cycle| Key {
            chicken,
            size,
            units: place.units,
            pixels: place.pixels,
            order,
            cycle: if self.ground_peck { Cycle::Scan } else { cycle },
        });
        if self.key != key {
            self.key = key;
            self.skip_loop = false;
            self.ink.clear();
            self.frames.clear();
            self.bytes = 0;
        }
    }

    fn bypass(&self) -> bool {
        self.skip_loop && !self.ground_peck
    }

    fn skip_current_loop(&mut self) {
        self.skip_loop = true;
        self.frames.retain(|frame| frame.ground_peck);
        self.bytes = self
            .frames
            .iter()
            .map(|frame| std::mem::size_of_val(&*frame.runs))
            .sum();
    }

    pub fn restore(&mut self, pose: Pose, pixels: &mut [u8]) -> bool {
        if self.bypass() {
            return false;
        }
        let Some(frame) = self.frames.iter_mut().find(|f| f.pose == pose) else {
            return false;
        };
        frame.reused = true;
        let mut dest = pixels[frame.rows.clone()].as_chunks_mut::<4>().0;
        for &(len, colour) in &frame.runs {
            let (run, rest) = dest.split_at_mut(len as usize);
            // Image already cleared the transparent margin.
            if colour != [0; 4] {
                run.fill(colour);
            }
            dest = rest;
        }
        debug_assert!(dest.is_empty());
        true
    }

    fn full_with(&self, bytes: usize) -> bool {
        self.frames.len() + self.ink.len() >= MAX_FRAMES || self.bytes + bytes > MAX_BYTES
    }

    // Keep one stamp for each age and size, replacing it when the trail
    // changes. The same byte and count limits cover the body and the ink.
    pub fn letter(
        &mut self,
        letter: Letter,
        pixels: &mut [u8],
        draw: impl FnOnce() -> Stamp,
    ) -> bool {
        let paint = |pixels: &mut [u8], spans: &[Span]| {
            for span in spans {
                span.paint(pixels);
            }
        };
        if let Some(i) = self
            .ink
            .iter()
            .position(|(z, _)| z.age == letter.age && z.big == letter.big)
        {
            if self.ink[i].0 == letter {
                paint(pixels, &self.ink[i].1);
                return false;
            }
            self.bytes -= std::mem::size_of_val(&*self.ink.swap_remove(i).1);
        }
        let stamp = draw();
        paint(pixels, &stamp);
        let bytes = std::mem::size_of_val(&*stamp);
        if !self.full_with(bytes) {
            self.bytes += bytes;
            self.ink.push((letter, stamp));
        }
        true
    }

    pub fn remember(&mut self, pose: Pose, pixels: &[u8], rows: Range<usize>) {
        let Some(key) = self.key else { return };
        if self.bypass() {
            return;
        }
        let limit = MAX_BYTES / size_of::<Run>();
        let mut runs = Vec::new();
        let mut input = pixels[rows.clone()].as_chunks::<4>().0.iter().copied();
        let Some(mut value) = input.next() else {
            return;
        };
        let mut count = 1;
        for next in input {
            if value != next || count == u8::MAX {
                if runs.len() + 1 >= limit {
                    return;
                }
                runs.push((count, value));
                count = 0;
                value = next;
            }
            count += 1;
        }
        runs.push((count, value));
        let bytes = std::mem::size_of_val(runs.as_slice());
        // Budget for both endpoints using the biggest encoded sample seen.
        // Stop packing an oversized loop until the scale or cycle changes.
        let samples = match key.cycle {
            Cycle::Scan => LOOK_SAMPLES as usize + 1,
            Cycle::Forage => FORAGE_SAMPLES as usize + 1,
            _ => 0,
        };
        if !self.ground_peck && bytes * samples > MAX_BYTES {
            self.skip_current_loop();
            return;
        }
        if self.full_with(bytes) {
            // Never evict a stored breath for a brief laying pose.
            if matches!(key.cycle, Cycle::Sleep(..)) {
                return;
            }
            // Keep the loop that is actually playing when a few new
            // samples push old transitions over the limit.
            self.frames.retain_mut(|frame| {
                if std::mem::take(&mut frame.reused) {
                    return true;
                }
                self.bytes -= std::mem::size_of_val(&*frame.runs);
                false
            });
            if self.full_with(bytes) {
                self.frames.clear();
                self.bytes = 0;
            }
        }
        self.bytes += bytes;
        self.frames.push(Frame {
            pose,
            rows,
            runs: runs.into_boxed_slice(),
            reused: false,
            ground_peck: self.ground_peck,
        });
    }
}
