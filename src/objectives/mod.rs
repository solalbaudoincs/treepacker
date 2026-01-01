mod two_trees_obj;
pub use two_trees_obj::{TwoTreeLineObjective, TwoTreeAreaObjective};

pub trait Objective {
    fn evaluate(&self, angle: f64, dy: f64) -> f64;
}