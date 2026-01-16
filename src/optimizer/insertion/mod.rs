use crate::prelude::Configuration;
use crate::eval::Evaluator;
use crate::optimizer::objectives::Objective;
use crate::utils::Border;

pub mod paving_insert;
pub mod irregular_insertion;

pub use paving_insert::*;
pub use irregular_insertion::*;

pub trait InsertionStrategy {

    /// Insert a certain number of trees into a base configuration, either on the x-axis or y-axis,
    /// (this will be choosen optimaly by the paving utils) and either on the right side or left side.
    fn insert<E: Evaluator, Obj: Objective<Vec<f64>>>(
        &mut self, 
        nb_trees_to_add: usize,
        border: Border,
        base_config: &mut Configuration, 
        objective: &Obj,
    );

    fn name(&self) -> &str;
}
