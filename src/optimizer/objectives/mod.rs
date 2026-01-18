use crate::eval::Evaluator;
use crate::prelude::*;

mod two_trees;
pub use two_trees::{
    ASymTwoTreeLayoutObjective, SymTwoTreeLayoutObjective, TwoTreeLineObjective,
    TwoTreeSquareObjective,
};

mod optimal_segmentation;
pub use optimal_segmentation::{
    PavingOptimalSplitSize1, PavingOptimalSplitSize2ASym, PavingOptimalSplitSize2Sym,
};

mod single_tree;
pub use single_tree::SingleTreeLineObjective;

mod exact_solutions;
pub use exact_solutions::ExactSolution;

mod multi_pattern;
pub use multi_pattern::HorizontalMultiPatternObjective;

pub trait Objective<P>: Sync + Send {
    /// The context type used by this objective (e.g., Configuration or Vec<Configuration>).
    /// Must be Default (for pool creation), Send (for threading), and Clone (for resizing logic, though Default is usually enough if we resize with default).
    /// 'static is required for Box<dyn Any>.
    type Context: Send + Default + 'static;

    /// Evaluate the objective with given parameters, returning a score (lower is better).
    ///
    /// # Type Parameters
    /// - `E`: The evaluator to use for scoring.
    /// # Parameters
    /// - `params`: The parameters to evaluate
    /// - `ctx`: The mutable context buffer
    /// # Returns
    /// - `f64`: The score of the evaluation.
    /// # Side Effects
    /// - May modify the buffers of the workspace, to calculate scores, should not affect
    /// the algorithm's state.
    fn evaluate<E: Evaluator>(&self, params: P, ctx: &mut Self::Context) -> f64;
}

pub trait ImprovementObjective<P>: Sync + Send {
    type Context: Send + Default + 'static;

    /// Evaluate the objective after modification of the base configuration, returning a score (lower is better).
    ///
    /// # Type Parameters
    /// - `E`: The evaluator to use for scoring.
    /// # Parameters
    /// - `params`: The parameters to evaluate.
    /// - `base_config`: The base configuration to compare against.
    /// - `nb_trees_to_add`: The number of trees to add.
    /// - `ctx`: The mutable context buffer
    /// # Returns
    /// - `f64`: The score of the evaluation.
    /// # Side Effects
    /// - May modify the buffers of the workspace.
    fn evaluate_change<E: Evaluator>(
        &self,
        params: P,
        base_config: &Configuration,
        nb_trees_to_add: usize,
        ctx: &mut Self::Context,
    ) -> f64;
}
