//! Fractals with no Xous dependencies.
//!
//! * [`ifs`]: figures made of smaller copies of themselves, and how to draw them.
//! * [`raster`]: a one-bit picture.
//! * [`model`]: which one is shown, what the keys do, and the show that goes on
//!   when nobody presses any.

pub mod ifs;
pub mod model;
pub mod raster;

#[cfg(test)]
mod tests;
