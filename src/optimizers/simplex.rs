use argmin::core::{CostFunction, Error, Executor};
use argmin::solver::neldermead::NelderMead;

use crate::optimizers::{ImprovementOptimizer, Optimizer};
use crate::objectives::{Objective, ImprovementObjective};
use crate::eval::Evaluator;
use crate::prelude::Configuration;
use crate::log_info;


pub struct SimplexOptimizer<Obj> {
    pub objective: Obj,
    pub max_iterations: u64,
    pub precision: usize,
    pub alpha: f64,
    pub gamma: f64,
    pub sigma: f64,
    pub rho: f64,
    pub sd_tol: f64,
}

impl<Obj: Objective<Vec<f64>> + Clone> SimplexOptimizer<Obj> {
    pub fn new(
        objective: Obj,
        max_iterations: u64,
        precision: usize,
        alpha: f64,
        gamma: f64,
        sigma: f64,
        rho: f64,
        sd_tol: f64,
    ) -> Self {
        Self {
            objective,
            max_iterations,
            precision,
            alpha,
            gamma,
            sigma,
            rho,
            sd_tol,
        }
    }

    /// Optimizes the provided objective over the given search space ranges.
    ///
    /// # Arguments
    ///
    /// * `ranges` - Bounds for each parameter [(min, max), ...]
    /// * `objective` - Objective to minimize
    ///
    /// # Returns
    ///
    /// A tuple containing `(best_params, best_cost)`.
    fn optimize_internal<E>(
        &self,
        ranges: &[(f64, f64)],
    ) -> (Vec<f64>, f64)
    where
        E: Evaluator,
    {
        // Wrap the objective in a RefCell for interior mutability
        let problem = SimplexProblem::<Obj, E>::new(self.objective.clone());

        // Initial guess: center of the search space
        let init_params: Vec<f64> = ranges.iter()
            .map(|(min, max)| (min + max) / 2.0)
            .collect();
        
        // Create initial simplex with n+1 points for n-dimensional optimization
        let mut init_simplex = vec![init_params.clone()];
        for i in 0..ranges.len() {
            let mut point = init_params.clone();
            point[i] = ranges[i].0; // Use lower bound for this dimension
            init_simplex.push(point);
        }

        // Create Nelder-Mead solver with initial simplex
        let solver = NelderMead::new(init_simplex)
            .with_alpha(self.alpha).expect("Failed to create NelderMead optimizer")
            .with_gamma(self.gamma).expect("Failed to create NelderMead optimizer")
            .with_sigma(self.sigma).expect("Failed to create NelderMead solver")
            .with_rho(self.rho).expect("Failed to create NelderMead solver")
            .with_sd_tolerance(self.sd_tol).expect("Failed to create NelderMead solver");


        // Run optimization
        let result = Executor::new(problem, solver)
            .configure(|state| state.max_iters(self.max_iterations))
            .run()
            .expect("Simplex optimization failed");

        let best_params = result.state().best_param.clone().unwrap();
        let best_cost = result.state().best_cost;

        log_info!("Best position: {:?}", best_params);
        log_info!("Best value: {:?}", best_cost);

        (best_params, best_cost)
    }
}

impl<Obj: Objective<Vec<f64>> + Clone> Optimizer for SimplexOptimizer<Obj> {
    fn optimize<E>(
        &self,
        ranges: &[(f64, f64)],
    ) -> (Vec<f64>, f64)
    where
        E: Evaluator,
    {
        self.optimize_internal::<E>(
            ranges,
        )
    }
}

// Wrapper struct to make the objective compatible with argmin
use std::marker::PhantomData;

struct SimplexProblem<O, E>
where
    O: Objective<Vec<f64>>,
{
    objective: O,
    _phantom: PhantomData<E>,
}

impl<O, E> SimplexProblem<O, E>
where
    O: Objective<Vec<f64>> + Clone,
{
    fn new(objective: O) -> Self {
        Self { 
            objective,
            _phantom: PhantomData,
        }
    }
}

impl<O, E> CostFunction for SimplexProblem<O, E>
where
    O: Objective<Vec<f64>> + Clone,
    E: Evaluator,
{
    type Param = Vec<f64>;
    type Output = f64;

    fn cost(&self, params: &Self::Param) -> Result<Self::Output, Error> {
        let mut obj = self.objective.clone();
        let result = obj.evaluate::<E>(params.clone());
        Ok(result)
    }
}

impl<Obj> ImprovementOptimizer for SimplexOptimizer<Obj> 
where
    Obj: ImprovementObjective,
{
    fn set_nb_trees_to_add(&mut self, nb: usize) {
        self.objective.set_nb_trees_to_add(nb);
    }
    fn set_base_configuration(&mut self, config: &Configuration) {
        self.objective.set_base_configuration(config);
    }
} 