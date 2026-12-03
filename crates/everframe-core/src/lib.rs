// SPDX-License-Identifier: MPL-2.0
//! Everframe core: fixed timestep, input state, frame statistics, seeded RNG
//! and system information for benchmark reports.
//!
//! Nothing here reads the wall clock on behalf of the simulation: callers pass
//! measured frame durations in, and simulation steps always advance by the
//! fixed step.
#![forbid(unsafe_code)]

mod input;
mod rng;
mod stats;
mod sysinfo;
mod time;
mod window;

pub use input::{Input, Key, Mouse, MouseButton};
pub use rng::Rng;
pub use stats::FrameStats;
pub use sysinfo::{peak_resident_memory_bytes, resident_memory_bytes, SystemInfo};
pub use time::{step_nanos_for, FixedTimestep};
pub use window::{WindowEvents, WindowTracker};

/// Engine version reported in diagnostics and benchmark output.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
