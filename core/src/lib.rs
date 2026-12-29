//! The chicken behind Floxxy: rig, motion, behaviours and drawing.
//!
//! The core never opens a window, reads the pointer, plays a sound, reads a
//! clock or touches a file. See `docs/ARCHITECTURE.md`.
//!
//! Use [Sim] for a chase, or pose and draw a chicken directly:
//!
//! ```
//! use floxxy_core::{Finish, Rig, chickens};
//!
//! let ruby = &chickens()[0];
//! let rig = Rig::new(ruby);
//! let view = rig.view_for_height(64.0, 2.0);
//!
//! let mut pose = rig.rest_pose();
//! pose.heading = 0.8;
//! let picture = rig.draw(&pose, &view, Finish::Plain);
//! assert_eq!(picture.pixels.len(), picture.width * picture.height * 4);
//! ```

#![warn(missing_docs)]

mod chickens;
mod draw;
mod maths;
mod pose;
mod rig;
mod view;
mod volume;
mod walk;

pub use chickens::{Body, Chicken, chickens};
pub use draw::{Drawing, Finish, Scratch};
pub use maths::{Vec3, vec3};
pub use pose::{BodyPose, FootPose, HeadPose, Pose, Side, TailPose, WingPose};
pub use rig::{LegJoints, Rig};
pub use view::View;
pub use walk::walk_in_place;

/// The version of the core, such as `0.1.0`.
pub fn version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn version_is_three_numbers() {
        let parts: Vec<&str> = version().split('.').collect();

        assert_eq!(parts.len(), 3, "unexpected version: {}", version());
        assert!(parts.iter().all(|part| part.parse::<u32>().is_ok()));
    }
}

pub mod sim;
pub use sim::*;
#[cfg(not(target_arch = "wasm32"))]
pub mod ffi;
