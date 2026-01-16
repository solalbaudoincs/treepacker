use cmaes::{CMAESOptions, DVector};

use crate::optimizer::optimizers::Optimizer;
use crate::optimizer::objectives::Objective;
use crate::eval::Evaluator;

struct CmaesProblem<'a, Obj> {
    objective: &'a Obj,
    ranges: &'a [(f64, f64)],
}

impl<'a, Obj: Objective<Vec<f64>>> CmaesProblem<'a, Obj> {
    fn new(objective: &'a Obj, ranges: &'a [(f64, f64)]) -> Self {
        Self {
            objective,
            ranges,
        }
    }

    fn score<E: Evaluator>(&mut self, x: &DVector<f64>) -> f64 {
        let dim = self.ranges.len();

        // 1. Check normalized bounds [0, 1]
        for &val in x.iter() {
            if val < 0.0 || val > 1.0 {
                return f64::INFINITY;
            }
        }

        // 2. Denormalize: Scale [0, 1] back to real ranges
        let mut params = Vec::with_capacity(dim);
        for (i, &norm_val) in x.iter().enumerate() {
            let (min, max) = self.ranges[i];
            let real_val = min + norm_val * (max - min);
            params.push(real_val);
        }

        // 3. Evaluate
        self.objective.evaluate::<E>(params)
    }
}

pub struct CmaesOptimizer {
    pub max_generations: usize,
}

impl CmaesOptimizer {
    pub fn new(max_generations: usize) -> Self {
        Self {
            max_generations,
        }
    }
}

impl Optimizer<f64> for CmaesOptimizer {
    fn optimize<E, Obj>(
        &self,
        ranges: &[(f64, f64)],
        objective: &Obj,
    ) -> (Vec<f64>, f64)
    where
        E: Evaluator,
        Obj: Objective<Vec<f64>>,
    {
        // 1. Normalize Search Space: [0, 1] for all dimensions
        let dim = ranges.len();
        let initial_mean = vec![0.5; dim]; // Start at center of [0, 1]
        let sigma = 0.2; // Initial step covers reasonable portion of [0, 1]

        // 2. Prep ranges for closure
        let mut problem = CmaesProblem::new(objective, ranges);

        let objective_fn = move |x: &DVector<f64>| -> f64 {
            problem.score::<E>(x)
        };

        // 4. Configure and run CMA-ES
        let mut optimizer = CMAESOptions::new(initial_mean, sigma)
            .max_generations(self.max_generations)
            .enable_printing(20)
            .build(objective_fn)
            .expect("CMA-ES build failed");

        let result = optimizer.run();

        let best_solution = result.overall_best.expect("No solution found");
        
        // 5. Denormalize best parameters for output
        let best_norm_params = best_solution.point.as_slice();
        let mut best_real_params = Vec::with_capacity(dim);
        for (i, &norm_val) in best_norm_params.iter().enumerate() {
            let (min, max) = ranges[i];
            let real_val = min + norm_val * (max - min);
            best_real_params.push(real_val);
        }

        (best_real_params, best_solution.value)
    }
}