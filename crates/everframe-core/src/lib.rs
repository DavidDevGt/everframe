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

pub use input::{Input, Key};
pub use rng::Rng;
pub use stats::FrameStats;
pub use sysinfo::{resident_memory_bytes, SystemInfo};
pub use time::{step_nanos_for, FixedTimestep};

/// Engine version reported in diagnostics and benchmark output.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
