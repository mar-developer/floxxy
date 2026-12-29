use super::{Input, Point, tuning::*};

/// Recognise gestures once per sample so the flock shares the same events.
#[derive(Default)]
pub(super) struct Gestures {
    pub last: Option<Point>,
    motion_left: f32,
    settled: Option<Point>,
    down: Option<Point>,
    dragging: bool,
    clicks: [Option<f32>; BURST],
    axes: [Shake; 2],
}

pub(super) struct Events {
    pub pointer_moving: bool,
    pub dragging: bool,
    pub active: bool,
    pub startled: bool,
}

impl Gestures {
    pub fn sample(&mut self, input: &Input, units: f32) -> Events {
        let p = input.pointer;
        let last = self.last.replace(p).unwrap_or(p);
        // The display can refresh several times between mouse reports.
        // Only flight needs this grace period. Keep activity and gesture
        // timing tied to the actual samples.
        self.motion_left = if p != last {
            MOTION_HOLD
        } else {
            crate::maths::max(self.motion_left - input.dt, 0.)
        };
        let clicked = input.pressed.0 != 0;
        let moved = p.minus(*self.settled.get_or_insert(p)).length() >= STILL_RADIUS * units;
        if moved {
            self.settled = Some(p);
        }
        if input.held.0 == 0 {
            self.down = None;
            self.dragging = false;
        } else {
            if clicked {
                self.down = Some(p);
                self.dragging = false;
            }
            let start = self.down.get_or_insert(last);
            self.dragging |= p.minus(*start).length() >= DRAG_THRESHOLD * units;
        }
        for age in self.clicks.iter_mut().flatten() {
            *age += input.dt;
        }
        for _ in 0..input.pressed.0.count_ones() {
            self.clicks.rotate_left(1);
            self.clicks[BURST - 1] = Some(0.0);
        }
        let burst = clicked && self.clicks[0].is_some_and(|age| age <= BURST_WINDOW);
        let delta = p.minus(last);
        let shake = self.axes[0].sample(delta.x / units, input.dt)
            || self.axes[1].sample(delta.y / units, input.dt);
        let startled = burst || shake;
        if startled {
            self.clicks.fill(None);
            self.axes = Default::default();
        }
        Events {
            pointer_moving: self.motion_left > 0.,
            dragging: self.dragging,
            active: moved || clicked || input.held.0 != 0 || input.scroll != 0.0,
            startled,
        }
    }
}

/// Measure excursions along each axis from its last extreme. A rounded end
/// to a stroke still counts, regardless of the samples spent going sideways.
#[derive(Default)]
struct Shake {
    sign: f32,
    travel: f32,
    elapsed: f32,
    reversals: u8,
    age: f32,
}

impl Shake {
    fn sample(&mut self, delta: f32, dt: f32) -> bool {
        self.age += dt;
        self.elapsed += dt;
        if self.age > SHAKE_WINDOW {
            self.reversals = 0;
        }
        if self.elapsed > STROKE_TIME {
            *self = Self::default();
        }
        self.travel += delta;
        if self.travel * self.sign > 0. {
            self.travel = 0.;
        }
        if self.travel.abs() >= STROKE {
            if self.sign != 0. {
                if self.reversals == 0 {
                    self.age = 0.;
                }
                self.reversals += 1;
            }
            self.sign = self.travel.signum();
            self.travel = 0.;
            self.elapsed = 0.;
        }
        self.reversals >= REVERSALS
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::maths::{cos, sin};
    use std::f32::consts::TAU;

    #[test]
    fn one_pixel_keeps_flight_moving_but_does_not_reset_rest() {
        let mut gestures = Gestures::default();
        let mut input = Input {
            dt: 1. / 120.,
            ..Input::default()
        };
        assert!(!gestures.sample(&input, 1.).pointer_moving);
        input.pointer.x = 1.;
        for frame in 0..=5 {
            let events = gestures.sample(&input, 1.);
            assert_eq!(events.pointer_moving, frame < 5);
            assert!(!events.active);
        }
    }

    #[test]
    fn rounded_shakes_are_independent_of_sample_rate_and_start_angle() {
        for rate in [60, 125, 144, 240] {
            for width in [80., 200.] {
                for frequency in [2.2, 3., 4., 6.] {
                    for phase in 0..40 {
                        let mut gestures = Gestures::default();
                        let dt = 1. / rate as f32;
                        let detected = (0..(rate * 3 / 2)).any(|i| {
                            let t = TAU * (i as f32 * dt * frequency + phase as f32 / 40.);
                            let pointer = Point {
                                x: 0.5 * width * cos(t),
                                y: 0.15 * width * sin(t),
                            };
                            gestures
                                .sample(
                                    &Input {
                                        dt,
                                        pointer,
                                        ..Input::default()
                                    },
                                    1.,
                                )
                                .startled
                        });
                        assert!(detected, "{rate} {width} {frequency} {phase}");
                    }
                }
            }
        }
    }
}
