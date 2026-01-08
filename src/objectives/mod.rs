mod two_trees;
pub use two_trees::{TwoTreeLineObjective, TwoTreeRectangleObjective, TwoTreeLayoutObjective};

mod optimal_segmentation;
pub use optimal_segmentation::{TwoTreePavingOptimalSplit, OneTreePavingOptimalSplit};

mod single_tree;
pub use single_tree::{SingleTreeLineObjective, SingleTreeRectangleObjective, };

pub trait Objective<P> {
    fn evaluate(&mut self, params: P) -> f64;
}