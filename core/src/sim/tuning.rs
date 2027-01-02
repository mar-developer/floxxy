// Starting values to try by feel. Times are seconds and distances are points.
use super::Size;

/// Nominal chicken sizes in points, before the drawing margin.
pub const SMALL: f32 = 40.0;
/// Default chicken size.
pub const MEDIUM: f32 = 60.0;
/// Largest chicken size.
pub const LARGE: f32 = 84.0;

pub fn points(size: Size) -> f32 {
    match size {
        Size::Small => SMALL,
        Size::Medium => MEDIUM,
        Size::Large => LARGE,
    }
}

/// Leave this fraction of the size between the feet and pointer.
pub const GAP: f32 = 0.62;
/// Start walking this far beyond the gap, to ignore small pointing corrections.
pub const WALK: f32 = 12.0;
pub const STOP: f32 = 1.5;
pub const SLOW: f32 = 90.;
pub const MIN_GAIT: f32 = 0.14;
pub const DRAG_THRESHOLD: f32 = 4.;
/// Bridge a 30 Hz pointer's 33 ms report interval during flight.
pub const MOTION_HOLD: f32 = 0.040;
pub const STILL_RADIUS: f32 = 3.;
pub const GRAB: f32 = 9.;
pub const MAX_CUES: usize = 16;
/// Start running at this distance from the pointer.
pub const RUN: f32 = 150.0;
/// Take off at this distance, then fly all the way in.
pub const FLY: f32 = 480.0;
/// Walking speed in points per second.
pub const WALK_SPEED: f32 = 175.0;
/// Running speed in points per second.
pub const RUN_SPEED: f32 = 480.0;
/// Flying speed in points per second.
pub const FLY_SPEED: f32 = 1150.0;
/// Maximum turn in radians per second.
pub const TURN_SPEED: f32 = 10.0;
/// Time for one wing beat.
pub const FLY_CYCLE: f32 = 0.16;
/// Maximum flight height as a fraction of size.
pub const ALTITUDE: f32 = 0.55;
/// Time to reach full flight height.
pub const LIFT: f32 = 0.15;
/// Distance remaining when descent begins.
pub const DESCENT: f32 = 180.0;
/// Time to absorb a landing.
pub const LAND: f32 = 0.16;
/// Pause before the first gentle peck.
pub const WATCH: f32 = 0.55;
/// Time for a gentle peck.
pub const PECK: f32 = 0.32;
/// Time for a sharp click peck.
pub const CLICK: f32 = 0.18;
/// Number of button downs in a burst.
pub const BURST: usize = 4;
/// Sliding time window for a click burst.
pub const BURST_WINDOW: f32 = 0.55;
/// Shortest stroke counted towards a shake.
pub const STROKE: f32 = 24.0;
/// Maximum time to complete each stroke.
pub const STROKE_TIME: f32 = 0.28;
/// Maximum time from the first reversal to the last one.
pub const SHAKE_WINDOW: f32 = 0.5;
/// Consecutive reversals that cause a startle.
pub const REVERSALS: u8 = 3;
/// Duration of a startled hop.
pub const STARTLE: f32 = 0.56;
/// Hop height as a fraction of size.
pub const HOP: f32 = 0.34;
/// Duration of a scratch.
pub const SCRATCH: f32 = 0.38;
/// Period of the tugging motion.
pub const TUG: f32 = 0.35;
/// Minimum time running before the next stumble.
pub const STUMBLE_MIN: f32 = 1.6;
/// Additional random time running before a stumble.
pub const STUMBLE_SPREAD: f32 = 2.8;
/// Duration of a stumble.
pub const STUMBLE: f32 = 0.29;
/// Duration of a wake-up call.
pub const CROW: f32 = 0.72;

/// Seconds since arrival. Desktop apps use DAILY. The demo can opt into QUICK.
#[derive(Clone, Copy)]
pub struct Rest {
    pub look: f32,
    pub forage: f32,
    pub settle: f32,
    pub sleep: f32,
    pub egg: f32,
    pub hatch: f32,
    /// Undisturbed sleep after a hatch, before laying again.
    pub again: f32,
}
pub const DAILY: Rest = Rest {
    look: 12.,
    forage: 30.,
    settle: 40.,
    sleep: 50.,
    egg: 60.,
    hatch: 60.,
    again: 60.,
};
pub const QUICK: Rest = Rest {
    look: 5.,
    forage: 10.,
    settle: 18.,
    sleep: 21.,
    egg: 32.,
    hatch: 8.,
    again: 12.,
};
/// Keep an occasional tiny adjustment from starting another chorus.
pub const AUDIBLE_PECKS: u8 = 5;
pub const NEW_SPOT: f32 = 24.;
/// Time from a standing start to full flight speed.
pub const ACCELERATE: f32 = 0.11;
/// Distance covered while braking from full speed to a stop.
pub const BRAKING_DISTANCE: f32 = 0.5 * FLY_SPEED * ACCELERATE;
/// Ground distance a runner can cover in half the braking time.
pub const RUN_IN: f32 = 0.5 * RUN_SPEED * ACCELERATE;
/// Shorter legs can manage two extra strides per second.
pub const QUICK_CADENCE: f32 = 10.;
/// Take to the air earlier if running would take several seconds.
pub const SHORT_FLIGHT: f32 = 360.;
/// Quiet watch between actions.
pub const WATCH_STEP: f32 = 1. / 30.;
/// Time for one look from side to side.
pub const LOOK_CYCLE: f32 = 2.4;
/// One sample per active step through the slow head turn.
pub const LOOK_SAMPLES: f32 = LOOK_CYCLE * 60.;
/// Time for one foraging peck.
pub const FORAGE_CYCLE: f32 = 1.2;
/// The head dips, holds at the ground and rises again.
pub const DIP_START: f32 = 0.25;
pub const DIP_DURATION: f32 = 0.23;
pub const DIP_RISE: f32 = 0.61;
pub const DIP_RETURN: f32 = 0.30;
/// Budget for the full 120 Hz loop. The faster grid skips alternate
/// samples only while the head is up, to fit the same budget.
pub const FORAGE_SAMPLES: f32 = FORAGE_CYCLE * 120.;
/// Time for one breath asleep.
pub const BREATH: f32 = 3.6;
/// Six alternating letters per breath, one every 600 ms.
pub const LETTERS_PER_BREATH: u8 = 6;
pub const LETTER_HZ: f32 = 30.;
pub const BREATH_FRAMES: u8 = (BREATH * LETTER_HZ + 0.5) as u8;
/// How far the head looks to either side in radians.
pub const LOOK_ANGLE: f32 = 1.1;
/// How long a feather drifts.
pub const FEATHER_LIFE: f32 = 1.45;
/// How far a feather drifts sideways in points.
pub const FEATHER_DRIFT: f32 = 36.0;
/// Seconds before hatching when the egg begins to rock and crack.
pub const WOBBLE: f32 = 3.;
pub const CRACK: f32 = 0.75;
/// Seconds to step clear of the shell and for the pieces to fade.
pub const EMERGE: f32 = 0.36;
pub const SHELL_FADE: f32 = 0.95;
/// The longest an egg waits once the hen has left it, in seconds.
pub const LEFT_ALONE: f32 = 5.;
/// How far she is, in hen lengths, from the egg and from where she laid it
/// once she has left.
pub const LEAVE: f32 = 1.5;
pub const MAX_HATCHLINGS: usize = 3;
pub const FLOCK: usize = MAX_HATCHLINGS + 1;
/// Rearward and sideways distances in hen lengths, oldest first.
pub const TRAIL_PLACES: [(f32, f32); MAX_HATCHLINGS] = [(TRAIL, 0.21), (1.96, -0.18), (2.86, 0.24)];
pub const NEST: f32 = 0.88;
pub const NEST_GAP: f32 = 0.68;
pub const STAND_GAP: f32 = 0.78;
pub const EGG_GAP: f32 = 0.59;
pub const STARTLE_LAG: f32 = 0.085;
/// Gaps in hen lengths. A walking hatchling trails its moving goal a little.
pub const TRAIL: f32 = 1.13;
/// Catch up before the gap opens to several hen lengths on a long run.
pub const CATCH_UP: f32 = 2.8;
/// The hatchling runs to close a gap, then walks again nearer its spot.
pub const RUN_AFTER: f32 = 0.90;
pub const WALK_AGAIN: f32 = 0.45;
/// Keep this many lengths clear of the pointer while standing.
pub const CLEARANCE: f32 = 0.70;
/// Seconds looking around between silent ground pecks.
pub const POTTER: f32 = 5.5;
pub const BESIDE: f32 = 0.96;
pub const TUCK: f32 = 0.89;
/// Room to circle outside the hen and her pecking spot.
pub const DETOUR: f32 = 1.46;
/// Seconds before the hatchling stirs after the hen wakes.
pub const WAKE_LAG: f32 = 0.14;
/// Time to settle beside an already sleeping hen.
pub const TUCK_TIME: f32 = 1.25;
/// Leave room between the hatchling's occasional calls.
pub const CHEEP_INTERVAL: f32 = 24.;
/// Time between steps while moving.
pub const ACTIVE_STEP: f32 = 1.0 / 60.0;
/// Longest wait, also the upper bound on elapsed time accepted per step.
pub const SLEEP_STEP: f32 = 0.1;
/// Time for a full turn in the picker.
pub const PREVIEW_TURN: f32 = 4.0;

/// Gain for a call on waking.
pub const WAKE_GAIN: f32 = 0.65;
/// Gain for the startled call.
pub const SQUAWK_GAIN: f32 = 0.8;
/// Gain for the startled flap.
pub const STARTLE_FLAP_GAIN: f32 = 0.6;
/// Gain for a click peck.
pub const CLICK_GAIN: f32 = 0.72;
/// Gain for taking flight.
pub const FLIGHT_GAIN: f32 = 0.55;
/// Gain for a gentle peck.
pub const PECK_GAIN: f32 = 0.36;
/// A quiet tap on the ground. Choose the first within three contacts,
/// then vary the number of contacts between taps without repeating a gap.
pub const FORAGE_GAIN: f32 = 0.20;
pub const FIRST_TAP_BY: u32 = 3;
pub const TAP_GAPS: [u32; 3] = [2, 3, 4];
/// Gain for a cluck or cheep.
pub const CALL_GAIN: f32 = 0.45;
/// Gain for a settling coo.
pub const COO_GAIN: f32 = 0.42;
/// Gain for the egg pop.
pub const EGG_GAIN: f32 = 0.55;
/// Amplitude of the feather's sway as a fraction of its sideways travel.
pub const SWAY: f32 = 0.16;
/// Starting feather height as a fraction of the chicken's size.
pub const FEATHER_HEIGHT: f32 = 0.65;

/// Shared by live pictures and the picker.
pub const FINISH: crate::Finish = crate::Finish::LightKeyline;
/// Time for a change of action and for the slower unfurl on waking.
pub const BLEND: f32 = 0.105;
pub const WAKE: f32 = 0.26;
/// First and last fractions of a peck spent on the grain.
pub const CONTACT: f32 = 0.40;
pub const RELEASE: f32 = 0.64;
/// Seconds the hen rises before and after the egg appears.
pub const LAY: f32 = 0.42;
/// Time per tug to hold tight before pulling back.
pub const GRIP: f32 = 0.18;
/// Stride length in leg lengths, and fraction spent on the ground.
pub const WALK_STRIDE: f32 = 1.10;
pub const RUN_STRIDE: f32 = 2.36;
pub const WALK_PLANT: f32 = 0.55;
pub const RUN_PLANT: f32 = 0.28;
/// Keep even a small chick's footfalls distinguishable at 60 Hz.
pub const MAX_CADENCE: f32 = 8.;
/// Maximum head lead in a turn, in radians.
pub const LEAD: f32 = 0.92;
/// Length of the picker walk in complete strides.
pub const PICKER_STEPS: f32 = 9.;
