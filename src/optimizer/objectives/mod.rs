use crate::eval::{Evaluator};
use crate::prelude::Configuration;
use crate::utils::Border;

mod two_trees;
pub use two_trees::{TwoTreeLineObjective, ASymTwoTreeLayoutObjective, SymTwoTreeLayoutObjective};

mod optimal_segmentation;
pub use optimal_segmentation::PavingOptimalSplit;

mod single_tree;
pub use single_tree::SingleTreeLineObjective;

pub trait Objective<P> {
    fn evaluate<E: Evaluator>(&mut self, params: P) -> f64;
}

pub trait ImprovementObjective {
    fn set_base_configuration(&mut self, config: &Configuration);
    fn set_nb_trees_to_add(&mut self, nb: usize);
    fn get_border(&self) -> Border;
}
