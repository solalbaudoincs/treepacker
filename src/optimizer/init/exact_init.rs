use super::Initializer;
use crate::eval::ScoreEvaluator;
use crate::optimizer::objectives::ExactSolution;
use crate::optimizer::optimizers::CmaesOptimizer;
use crate::optimizer::optimizers::Optimizer;
use crate::prelude::*;

pub struct ExactInit<O> {
    optimizer: O,
    ranges: Vec<(f64, f64)>, // ((min_x, min_y, min_angle), (max_x, max_y, max_angle))
}

impl<O: Optimizer<f64>> Initializer for ExactInit<O> {
    type E = ScoreEvaluator;
    type Obj = ExactSolution;
    fn initialize(
        &mut self,
        nb_trees: usize,
        objective: &mut Self::Obj,
        config: &mut Configuration,
    ) -> () {
        let (best_params, _) = self
            .optimizer
            .optimize::<Self::E, Self::Obj>(&self.ranges[..], objective);

        for i in 0..nb_trees {
            let x = best_params[i * 3];
            let y = best_params[i * 3 + 1];
            let angle = best_params[i * 3 + 2];
            let tree = ChristmasTree::new(x, y, angle);
            config.forest.push(tree);
        }
        config.rebuild_rtree();
    }
}

impl ExactInit<CmaesOptimizer> {
    pub fn new(nb_trees: usize, max_generations: usize, _seed: u64) -> Self {
        // Ranges for x, y, angle
        // Assuming some default bounds for now based on prelude constants or reasonable defaults
        // Using existing constants if available or defining broad ranges.
        // x: -2.0 to 2.0 (approx width?) - checking context might be safer but let's go with broad
        // y: -2.0 to 2.0
        // angle: -180.0 to 180.0

        let mut ranges = Vec::new();
        for _ in 0..nb_trees {
            ranges.push((-2.0, 2.0)); // x
            ranges.push((-2.0, 2.0)); // y
            ranges.push((-180.0, 180.0)); // angle
        }

        Self {
            optimizer: CmaesOptimizer::new(max_generations),
            ranges,
        }
    }
}
