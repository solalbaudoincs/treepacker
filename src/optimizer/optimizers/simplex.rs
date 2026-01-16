use argmin::core::{CostFunction, Error, Executor};
use argmin::solver::neldermead::NelderMead;

use crate::optimizer::optimizers::Optimizer;
use crate::optimizer::objectives::Objective;
use crate::eval::Evaluator;


pub struct SimplexOptimizer {
    pub max_iterations: u64,
    pub precision: usize,
    pub alpha: f64,
    pub gamma: f64,
    pub sigma: f64,
    pub rho: f64,
    pub sd_tol: f64,
}

impl SimplexOptimizer {
    pub fn new(
        max_iterations: u64,
        precision: usize,
        alpha: f64,
        gamma: f64,
        sigma: f64,
        rho: f64,
        sd_tol: f64,
    ) -> Self {
        Self {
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
    fn optimize_internal<E, Obj>(
        &self,
        ranges: &[(f64, f64)],
        objective: & Obj,
    ) -> (Vec<f64>, f64)
    where
        E: Evaluator,
        Obj: Objective<Vec<f64>>,
    {
        // Wrap the objective in a RefCell for interior mutability
        let problem = SimplexProblem::<Obj, E>::new(objective);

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

        (best_params, best_cost)
    }
}

impl Optimizer<f64> for SimplexOptimizer {
    fn optimize<E, Obj>(
        &self,
        ranges: &[(f64, f64)],
        objective: &Obj,
    ) -> (Vec<f64>, f64)
    where
        E: Evaluator,
        Obj: Objective<Vec<f64>>,
    {
        self.optimize_internal::<E, Obj>(
            ranges,
            objective,
        )
    }
}


struct SimplexProblem<'a, O, E>
where
    O: Objective<Vec<f64>>,
{
    objective: &'a O,
    phantom: std::marker::PhantomData<E>,
}

impl<'a, O, E> SimplexProblem<'a, O, E>
where
    O: Objective<Vec<f64>>,
{
    fn new(objective: &'a O) -> Self {
        Self { 
            objective,
            phantom: std::marker::PhantomData,
        }
    }
}

impl<'a, O, E> CostFunction for SimplexProblem<'a, O, E>
where
    O: Objective<Vec<f64>>,
    E: Evaluator,
{
    type Param = Vec<f64>;
    type Output = f64;

    fn cost(&self, params: &Self::Param) -> Result<Self::Output, Error> {
        let result = self.objective.evaluate::<E>(params.clone());
        Ok(result)
    }
}