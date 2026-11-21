//! IFS fractals with no Xous dependencies.
//!
//! * [`ifs`]: affine presets, viewport fitting, the sliced chaos game.
//! * [`model`]: gallery / viewer state machine driven by decoded keys.

pub mod ifs;
pub mod model;

pub use model::{Model, Outcome, Screen};
