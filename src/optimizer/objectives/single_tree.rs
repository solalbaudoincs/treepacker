use crate::eval::Evaluator;
use crate::optimizer::objectives::Objective;
use crate::prelude::*;
use crate::utils::Paving;

#[derive(Clone)]
pub struct SingleTreeLineObjective {
    pub nb_trees: usize,
    pub precision: usize,
}

impl SingleTreeLineObjective {
    pub fn new(nb_trees: usize, precision: usize) -> Self {
        Self {
            nb_trees,
            precision,
        }
    }

    fn _evaluate<E: Evaluator>(
        &self,
        tree_angle: f64,
        ctx: &mut Configuration,
        tree_buffer: &mut Vec<ChristmasTree>,
    ) -> f64 {
        // 1. Create the two trees configuration

        let config = Configuration::new(vec![ChristmasTree::new(0.0, 0.0, tree_angle)]);

        // 3. Create Paving and solve
        let mut paving = Paving::new(self.nb_trees, self.precision);

        paving.pave_line(&config, ctx, tree_buffer);

        let score = E::evaluate(ctx);
        score
    }
}

impl Objective<Vec<f64>> for SingleTreeLineObjective {
    type Context = (Configuration, Vec<ChristmasTree>);

    fn evaluate<E: Evaluator>(&self, params: Vec<f64>, ctx: &mut Self::Context) -> f64 {
        let (config, buffer) = ctx;
        if params.len() != 1 {
            panic!(
                "SingleTreeLineObjective expects exactly 1 parameter (tree_angle), got {}",
                params.len()
            );
        }
        self._evaluate::<E>(params[0], config, buffer)
    }
}
