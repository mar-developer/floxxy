//! DWM provides a desktop refresh counter. When composition timing is
//! unavailable, pace by the current display mode instead.
use std::time::{Duration, Instant};

#[derive(Default)]
pub struct Gate {
    last: Option<(Instant, Option<u64>)>,
}

impl Gate {
    pub fn admit(
        &mut self,
        now: Instant,
        refresh: Option<u64>,
        period: Duration,
        primary: Duration,
    ) -> bool {
        if let Some((last, stamp)) = self.last {
            let duplicate = match (stamp, refresh) {
                (Some(a), Some(b)) => {
                    a == b || (period > primary && now.duration_since(last) < period)
                }
                _ => now.duration_since(last) < period,
            };
            if duplicate {
                return false;
            }
        }
        self.last = Some((now, refresh));
        true
    }
}

#[test]
fn packets_and_commands_share_the_same_screen_refresh() {
    let start = Instant::now();
    let period = Duration::from_secs_f64(1. / 60.);
    for timed in [true, false] {
        let mut gate = Gate::default();
        let mut steps = Vec::new();
        for i in 0..8000 {
            let now = start + Duration::from_micros(i * 125);
            if gate.admit(now, timed.then_some(i * 60 / 8000), period, period) {
                steps.push(i);
            }
        }
        assert_eq!(steps.len(), 60);
        assert!(gate.admit(
            start + Duration::from_secs(10),
            timed.then_some(600),
            period,
            period
        ));
        assert!(!gate.admit(
            start + Duration::from_secs(10),
            timed.then_some(600),
            period,
            period
        ));
    }
}

#[test]
fn slower_secondary_limits_steps_even_with_primary_refresh_stamps() {
    let mut gate = Gate::default();
    let start = Instant::now();
    let fast = Duration::from_secs_f64(1. / 120.);
    let slow = Duration::from_secs_f64(1. / 60.);
    assert!(gate.admit(start, Some(1), fast, fast));
    assert!(!gate.admit(start + fast, Some(2), slow, fast));
    assert!(gate.admit(start + slow, Some(3), slow, fast));
    assert!(!gate.admit(start + slow + fast, None, slow, fast));
    assert!(gate.admit(start + slow + slow, None, slow, fast));
}
