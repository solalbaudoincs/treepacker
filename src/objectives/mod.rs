mod two_trees;
pub use two_trees::{TwoTreeLineObjective, TwoTreeRectangleObjective};

pub trait Objective {
    fn evaluate(&self, tree_angle: f64, dy: f64) -> f64;
}