use crate::eval::Evaluator;
use crate::optimizer::objectives::Objective;
use crate::prelude::Configuration;

pub mod pattern_init;
pub use pattern_init::{ASymPatternInit, SymPatternInit};
pub mod exact_init;
pub use exact_init::ExactInit;

pub trait Initializer {
    type E: Evaluator;
    type Obj: Objective<Vec<f64>>;
    fn initialize(
        &mut self,
        nb_trees: usize,
        objective: &mut Self::Obj,
        config: &mut Configuration,
    ) -> ();
}
