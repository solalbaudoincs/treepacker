mod bayesian;
pub use bayesian::{BayesianOptimizer, BayesianObjective};

mod cmaes;
pub use cmaes::CmaesOptimizer;

mod simplex;
pub use simplex::SimplexOptimizer;

use crate::eval::Evaluator;
use crate::optimizer::objectives::Objective;
pub trait Optimizer<P> {
    // An optimizer takes a parameter space and an objective, and returns the best parameters found
    fn optimize<E, Obj>(
        &self, 
        ranges: &[(P, P)],
        objective: &Obj
    ) -> (Vec<P>, f64)
    where
        E: Evaluator,
        Obj: Objective<Vec<P>>;
}
