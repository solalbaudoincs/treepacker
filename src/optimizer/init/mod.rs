use crate::prelude::Configuration;
use crate::eval::Evaluator;
use crate::optimizer::objectives::Objective;

pub trait Initializer {
    fn initialize<E: Evaluator, Obj: Objective<Vec<f64>>>(&mut self, nb_trees: usize, objective: &Obj, config: &mut Configuration) -> ();
}

pub mod pattern_init;
pub use pattern_init::SymPatternInit;
pub mod exact_init;
pub use exact_init::ExactInit;