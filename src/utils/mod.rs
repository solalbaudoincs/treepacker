mod paving;
pub use paving::{Paving, Border, PRECISION};

mod insertion;
pub use insertion::{
    InsertionStrategy, PatternSize, OptimizerInsertionStrategy
};

pub mod logger;

pub mod signal;
