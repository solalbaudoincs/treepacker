mod bayesian;
pub use bayesian::{BayesianOptimizer, BayesianObjective};

mod cmaes;
pub use cmaes::CmaesOptimizer;

mod simplex;
pub use simplex::SimplexOptimizer;

use crate::eval::Evaluator;
use crate::prelude::{Configuration};
use crate::utils::Border;

pub trait Optimizer {
    // An optimizer takes a parameter space and an objective, and returns the best parameters found
    fn optimize<E>(
        &self, 
        ranges: &[(f64, f64)],
    ) -> (Vec<f64>, f64)
    where
        E: Evaluator;
}

pub trait ImprovementOptimizer {
    fn set_nb_trees_to_add(&mut self, nb: usize);
    fn set_base_configuration(&mut self, config: &Configuration);
    fn get_border(&self) -> Border;
}