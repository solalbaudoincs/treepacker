mod two_trees_obj;
pub use two_trees_obj::{TwoTreeLineObjective, TwoTreeRectangleObjective};

pub trait Objective {
    fn evaluate(&self, tree_angle: f64, dy: f64) -> f64;
}