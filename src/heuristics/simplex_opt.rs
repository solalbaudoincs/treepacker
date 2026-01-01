use argmin::core::{CostFunction, Error, Executor};
use argmin::solver::neldermead::NelderMead;
use ndarray::{array, Array2, ArrayView2};

pub struct SimplexOptimizer {
    pub max_iterations: u64,
}

impl SimplexOptimizer {
    /// Create a new SimplexOptimizer
    pub fn new(max_iterations: u64) -> Self {
        Self { max_iterations }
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
    pub fn optimize<F>(
        &self,
        angle_ranges: (f64, f64),
        y_ranges: (f64, f64),
        objective_fn: F,
    ) -> (Vec<f64>, f64)
    where
        F: Fn(&ArrayView2<f64>) -> Array2<f64> + 'static,
    {
        // Wrap the objective function in an ArgminOp implementation
        let problem = SimplexProblem::new(objective_fn);

        // Initial guess: center of the search space
        let init_angle = (angle_ranges.0 + angle_ranges.1) / 2.0;
        let init_y = (y_ranges.0 + y_ranges.1) / 2.0;
        
        // Create initial simplex with 3 points for 2D optimization
        let init_simplex = vec![
            vec![init_angle, init_y],
            vec![init_angle + 10.0, init_y],
            vec![init_angle, init_y + 0.05],
        ];

        // Create Nelder-Mead solver with initial simplex
        let solver = NelderMead::new(init_simplex)
            .with_sd_tolerance(1e-6)
            .expect("Failed to create NelderMead solver");

        // Run optimization
        let result = Executor::new(problem, solver)
            .configure(|state| state.max_iters(self.max_iterations))
            .run()
            .expect("Simplex optimization failed");

        let best_params = result.state().best_param.clone().unwrap_or_else(|| vec![init_angle, init_y]);
        let best_cost = result.state().best_cost;

        println!("Best position: {:?}", best_params);
        println!("Best value: {:?}", best_cost);

        (best_params, best_cost)
    }
}

/// Wrapper struct to make the objective function compatible with argmin
struct SimplexProblem<F>
where
    F: Fn(&ArrayView2<f64>) -> Array2<f64>,
{
    objective_fn: F,
}

impl<F> SimplexProblem<F>
where
    F: Fn(&ArrayView2<f64>) -> Array2<f64>,
{
    fn new(objective_fn: F) -> Self {
        Self { objective_fn }
    }
}

impl<F> CostFunction for SimplexProblem<F>
where
    F: Fn(&ArrayView2<f64>) -> Array2<f64>,
{
    type Param = Vec<f64>;
    type Output = f64;

    fn cost(&self, params: &Self::Param) -> Result<Self::Output, Error> {
        // Convert Vec<f64> to ndarray format expected by objective_fn
        let input = array![[params[0], params[1]]];
        let result = (self.objective_fn)(&input.view());
        
        // Extract the scalar result
        Ok(result[[0, 0]])
    }
}
