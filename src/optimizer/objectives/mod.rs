use crate::eval::{Evaluator};
use crate::prelude::Configuration;

mod two_trees;
pub use two_trees::{TwoTreeLineObjective, ASymTwoTreeLayoutObjective, SymTwoTreeLayoutObjective};

mod optimal_segmentation;
pub use optimal_segmentation::{PavingOptimalSplitSize1, PavingOptimalSplitSize2Sym, PavingOptimalSplitSize2ASym};

mod single_tree;
pub use single_tree::SingleTreeLineObjective;

mod exact_solutions;
pub use exact_solutions::ExactSolutionsObjective;

pub trait Objective<P> {
    /// Evaluate the objective with given parameters, returning a score (lower is better).
    /// 
    /// # Type Parameters
    /// - `E`: The evaluator to use for scoring.
    /// # Parameters
    /// - `params`: The parameters to evaluate.
    /// # Returns
    /// - `f64`: The score of the evaluation.
    /// # Side Effects
    /// - May modify the buffers of the workspace, to calculate scores, should not affect 
    /// the algorithm's state.
    fn evaluate<E: Evaluator>(&self, params: P) -> f64;
}

pub trait ImprovementObjective<P> {
    /// Evaluate the objective after modification of the base configuration, returning a score (lower is better).
    /// 
    /// # Type Parameters
    /// - `E`: The evaluator to use for scoring.
    /// # Parameters
    /// - `params`: The parameters to evaluate.
    /// - `base_config`: The base configuration to compare against.
    /// - `nb_trees_to_add`: The number of trees to add.
    /// # Returns
    /// - `f64`: The score of the evaluation.
    /// # Side Effects
    /// - May modify the buffers of the workspace.
    fn evaluate_change<E: Evaluator>(&self, params: P, base_config: &Configuration, nb_trees_to_add: usize) -> f64;
}
