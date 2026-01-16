use crate::prelude::{ChristmasTree, Configuration, PatternSize};
use crate::utils::{Paving, PRECISION, Border};
use crate::optimizer::optimizers::Optimizer;
use crate::eval::Evaluator;
use crate::optimizer::insertion::InsertionStrategy;
use crate::optimizer::objectives::Objective;

pub struct PavingInsertionStrategy<O> {
    pub optimizer: O,
    pub ranges: Vec<(f64, f64)>,
    pub nb_trees: usize,
    pub paving: Paving,
    pub pattern_size: PatternSize,
}

impl<O> PavingInsertionStrategy<O>{
    pub fn new(
        optimizer: O,
        ranges: Vec<(f64, f64)>,
        pattern_size: PatternSize,
        nb_trees: usize,
    ) -> Self {
        let paving = Paving::new(nb_trees, PRECISION);
        Self {
            optimizer,
            ranges,
            paving,
            pattern_size,
            nb_trees,
        }
    }
}

impl<O> InsertionStrategy for PavingInsertionStrategy<O> 
where
    O: Optimizer<f64>,
    {
    fn insert<E: Evaluator, Obj: Objective<Vec<f64>>>(
        &mut self, 
        nb_trees_to_add: usize,
        border: Border,
        base_config: &mut Configuration, 
        objective: &Obj,
    ) {
        let (best_params, _best_score) = self.optimizer.optimize::<E, Obj>(&self.ranges[..], objective);

        let pattern_config;
        let nb_patterns_to_add;
        match self.pattern_size {
            PatternSize::Size1 => {
                if best_params.len() != 1 {
                    panic!("Expected 1 parameter for Size1 pattern, got {}", best_params.len());
                }
                let tree_angle = best_params[0];
                pattern_config = Configuration::new(
                    vec![ChristmasTree::new(0.0, 0.0, tree_angle)]
                );
                nb_patterns_to_add = nb_trees_to_add;
            },
            PatternSize::Size2 => {
                if best_params.len() != 2 {
                    panic!("Expected 2 parameters for Size2 pattern, got {}", best_params.len());
                }
                let angle = best_params[0];
                let dy = best_params[1];
                pattern_config = Paving::create_initial_pattern_config((angle, angle + 180.0), dy, PRECISION);
                nb_patterns_to_add = nb_trees_to_add / 2 + 1 * (nb_trees_to_add % 2);
            },
        }
        if base_config.forest.is_empty() {
            self.paving.pave_optimal_square(&pattern_config, base_config);
            return;
        }
        self.paving.pave_optimal_split(nb_patterns_to_add, &pattern_config, base_config, border);
    }

    fn name(&self) -> &str {
        match self.pattern_size {
            PatternSize::Size1 => "Insertion with optimizer for pattern of Size 1",
            PatternSize::Size2 => "Insertion with optimizer for pattern of Size 2",
        }
    }
}
