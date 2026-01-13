use crate::prelude::{ChristmasTree, Configuration};
use crate::utils::{Paving, PRECISION};
use crate::optimizers::{ImprovementOptimizer, Optimizer};
use crate::eval::Evaluator;

#[derive(Debug, Clone, Copy)]
pub enum PatternSize {
    Size1,
    Size2,
}


pub trait InsertionStrategy {

    /// Insert a certain number of trees into a base configuration, either on the x-axis or y-axis,
    /// (this will be choosen optimaly by the paving utils) and either on the right side or left side.
    fn insert<E: Evaluator>(
        &mut self, 
        base_config: &mut Configuration, 
        nb_trees_to_add: usize, 
        pattern_size: PatternSize,
    );

    fn name(&self) -> &str;
}


pub struct OptimizerInsertionStrategy<O> {
    pub optimizer: O,
    pub ranges: Vec<(f64, f64)>,
    pub nb_trees: usize,
    pub paving: Paving,
    pub pattern_size: PatternSize,
}

impl<O> OptimizerInsertionStrategy<O>{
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

impl<O> InsertionStrategy for OptimizerInsertionStrategy<O> 
where
    O: Optimizer + ImprovementOptimizer,
    {
    fn insert<E: Evaluator>(
        &mut self, 
        base_config: &mut Configuration, 
        nb_trees_to_add: usize, 
        pattern_size: PatternSize,
    ) {
        let (best_params, _best_score) = self.optimizer.optimize::<E>(&self.ranges[..]);
        let border = self.optimizer.get_border();

        let pattern_config;
        let nb_patterns_to_add;
        match pattern_size {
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
                let tree = ChristmasTree::new(0.0, 0.0, angle);
                pattern_config = Paving::create_initial_pattern_config(tree, dy, PRECISION);
                nb_patterns_to_add = nb_trees_to_add / 2 + 1 * (nb_trees_to_add % 2);
            },
        }
        if base_config.forest.is_empty() {
            self.paving.pave_optimal_square(&pattern_config);
            base_config.clone_from(&self.paving.pool.config_buffer);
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