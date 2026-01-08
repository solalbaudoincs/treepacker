use argmin::core::{CostFunction, Error, Executor};
use argmin::solver::neldermead::NelderMead;

use crate::optimizers::{Optimizer, ObjectiveFn, Param};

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
    /// * `angle_ranges` - Bounds for angle parameter [min, max]
    /// * `y_ranges` - Bounds for y parameter [min, max]
    /// * `objective_fn` - Function to minimize taking (angle, y) and returning a score
    ///
    /// # Returns
    ///
    /// A tuple containing `(best_params, best_cost)`.
    fn optimize<P, F>(
        &self,
        ranges: &(P, P),
        objective_fn: F,
    ) -> (P, f64)
    where
        F: ObjectiveFn<P>,
    {
        // Wrap the objective function in an ArgminOp implementation
        let problem = SimplexProblem::new(objective_fn);

        // Initial guess: center of the search space
        let init_tree_angle = (tree_angle_ranges.0 + tree_angle_ranges.1) / 2.0;
        let init_dy = (dy_ranges.0 + dy_ranges.1) / 2.0;
        
        // Create initial simplex with 3 points for 2D optimization
        let init_simplex = vec![
            vec![init_tree_angle, init_dy],
            vec![tree_angle_ranges.0, dy_ranges.0],
            vec![tree_angle_ranges.1, dy_ranges.1],
        ];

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

        println!("Best position: {:?}", best_params);
        println!("Best value: {:?}", best_cost);

        ((best_params[0], best_params[1]), best_cost)
    }
}

impl Optimizer for SimplexOptimizer<> {
    fn optimize<'a, F>(
        &self,
        ranges: &[(f64, f64)],
        objective_fn: F,
    ) -> ((f64, f64), f64)
    where
        F: ObjectiveFn<P>,
    {
        self.optimize(
            ranges,
            objective_fn,
        )
    }
}

/// Wrapper struct to make the objective function compatible with argmin
struct SimplexProblem<P, F>
where
    F: ObjectiveFn<P>,
{
    objective_fn: F,
}

impl<P, F> SimplexProblem<P, F>
where
    F: ObjectiveFn<P>,
{
    fn new(objective_fn: F) -> Self {
        Self { objective_fn }
    }
}

impl<P: Copy, F> CostFunction for SimplexProblem<P, F>
where
    F: ObjectiveFn<P>,
{
    type Param = P;
    type Output = f64;

    fn cost(&self, params: &Self::Param) -> Result<Self::Output, Error> {
        // Convert Vec<f64> to ndarray format expected by objective_fn
        let result = (self.objective_fn)(*params);
        
        // Extract the scalar result
        Ok(result)
    }
}
