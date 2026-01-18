pub use crate::collision_motor::*;
pub use crate::eval::*;
pub use crate::submission_io::submission::*;
pub use crate::utils::*;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum PatternSize {
    Size1,
    Size2,
}

pub const DY_RANGE: (f64, f64) = (-1.4, 1.4);
pub const ANGLE_RANGE: (f64, f64) = (-180.0, 180.0);

#[derive(Clone)]
pub enum LiveMessage {
    BestConfig(Vec<TreeWrapper>),
    CurrentConfig(Vec<TreeWrapper>),
    // (iteration, score)
    UpdateScore(f64, f64),
    Log(String),
}
