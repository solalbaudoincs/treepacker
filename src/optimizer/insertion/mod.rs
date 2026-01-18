use crate::eval::Evaluator;
use crate::optimizer::objectives::Objective;
use crate::prelude::Configuration;
use crate::utils::Border;

pub mod irregular_insertion;
pub mod paving_insert;

pub use irregular_insertion::*;

pub trait InsertionStrategy {
    type E: Evaluator;
    type Obj: Objective<Vec<f64>>;

    /// Insert a certain number of trees into a base configuration, either on the x-axis or y-axis,
    /// (this will be choosen optimaly by the paving utils) and either on the right side or left side.
    fn insert(
        &mut self,
        nb_trees_to_add: usize,
        border: Border,
        base_config: &mut Configuration,
        objective: &Self::Obj,
    );

    fn name(&self) -> &str;
}
