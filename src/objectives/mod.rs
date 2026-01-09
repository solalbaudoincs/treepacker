use crate::eval::{Evaluator};
use crate::prelude::Configuration;

mod two_trees;
pub use two_trees::{TwoTreeLineObjective, TwoTreeLayoutObjective};

mod optimal_segmentation;
pub use optimal_segmentation::{TwoTreePavingOptimalSplit, OneTreePavingOptimalSplit};

mod single_tree;
pub use single_tree::SingleTreeLineObjective;

pub trait Objective<P> {
    fn evaluate<E: Evaluator>(&mut self, params: P) -> f64;
}

pub trait ImprovementObjective {
    fn set_base_configuration(&mut self, config: &Configuration);
    fn set_nb_trees_to_add(&mut self, nb: usize);
}

#[derive(Clone)]
pub enum ObjectiveEnum {
    SingleTree(OneTreePavingOptimalSplit),
    TwoTree(TwoTreePavingOptimalSplit),
}

impl Objective<Vec<f64>> for ObjectiveEnum {
    fn evaluate<E: Evaluator>(&mut self, params: Vec<f64>) -> f64 {
        match self {
            ObjectiveEnum::SingleTree(obj) => obj.evaluate::<E>(params),
            ObjectiveEnum::TwoTree(obj) => obj.evaluate::<E>(params),
        }
    }
}

impl ImprovementObjective for ObjectiveEnum {
    fn set_base_configuration(&mut self, config: &Configuration) {
        match self {
            ObjectiveEnum::SingleTree(obj) => obj.set_base_configuration(config),
            ObjectiveEnum::TwoTree(obj) => obj.set_base_configuration(config),
        }
    }
    fn set_nb_trees_to_add(&mut self, nb: usize) {
        match self {
            ObjectiveEnum::SingleTree(obj) => obj.nb_trees_to_add = nb,
            ObjectiveEnum::TwoTree(obj) => obj.nb_trees_to_add = nb,
        }
    }
}
