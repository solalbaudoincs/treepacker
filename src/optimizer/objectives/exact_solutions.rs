use crate::eval::Evaluator;
use crate::optimizer::objectives::{ImprovementObjective, Objective};
use crate::prelude::*;

pub struct ExactSolution {
    nb_trees: usize,
    nb_area_samples: usize,
    intersection_area_weight: f64,
}

impl ExactSolution {
    pub fn new(
        nb_trees: usize,
        nb_area_samples: usize,
        intersection_area_weight: f64,
    ) -> ExactSolution {
        ExactSolution {
            nb_trees,
            nb_area_samples,
            intersection_area_weight,
        }
    }
}

impl Objective<Vec<f64>> for ExactSolution {
    type Context = Configuration;

    /// Evaluate the new solution by placing nb_trees with given parameters
    /// # Arguments
    /// - `params`: Vector of (x, y, angle) tuples for each tree to add
    ///
    /// # Returns
    /// - The evaluated score (lower is better)
    fn evaluate<E: Evaluator>(&self, params: Vec<f64>, ctx: &mut Configuration) -> f64 {
        if params.len() != self.nb_trees * 3 {
            panic!("ExactSolution expects 3 parameters (x1, y1, angle1) for each tree");
        }

        ctx.clear();

        for i in params.chunks(3) {
            ctx.forest.push(ChristmasTree::new(i[0], i[1], i[2]));
        }

        ctx.rebuild_rtree();

        let score = E::evaluate(ctx);
        let intersection_area = ctx.total_intersection_area_approximation(self.nb_area_samples);

        score + self.intersection_area_weight * intersection_area
    }
}

impl ImprovementObjective<Vec<f64>> for ExactSolution {
    type Context = Configuration;

    /// Evaluate the new solution starting from base_config and adding nb_trees_to_add trees with given parameters
    ///
    /// # Arguments
    /// - `params`: Vector of f64 values representing (x, y, angle) tuples for each tree to add
    /// - `base_config`: The base configuration to which trees will be added
    /// - `nb_trees_to_add`: Number of trees to add (should match params.len() / 3)
    ///
    /// # Returns
    /// - The evaluated score (lower is better)
    /// panics if params.len() != nb_trees_to_add * 3
    fn evaluate_change<E: Evaluator>(
        &self,
        params: Vec<f64>,
        base_config: &Configuration,
        nb_trees_to_add: usize,
        ctx: &mut Configuration,
    ) -> f64 {
        if params.len() != nb_trees_to_add * 3 {
            panic!("ExactSolution expects 3 parameters (x1, y1, angle1)");
        }

        if base_config.forest.len() + nb_trees_to_add > self.nb_trees {
            panic!(
                "Base configuration with {} trees plus {} trees to add exceeds the maximum of {} trees",
                base_config.forest.len(),
                nb_trees_to_add,
                self.nb_trees
            );
        }

        ctx.clear();
        ctx.clone_from(base_config);

        for i in params.chunks(3) {
            ctx.forest.push(ChristmasTree::new(i[0], i[1], i[2]));
        }

        ctx.rebuild_rtree();

        let score = E::evaluate(ctx);
        let intersection_area = ctx.total_intersection_area_approximation(self.nb_area_samples);

        score + self.intersection_area_weight * intersection_area
    }
}
