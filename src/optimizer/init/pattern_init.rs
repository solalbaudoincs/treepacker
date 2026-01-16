use super::Initializer;
use crate::prelude::Configuration;
use crate::utils::{Paving, PRECISION};
use crate::optimizer::optimizers::Optimizer;
use crate::optimizer::objectives::Objective;
use crate::eval::Evaluator;

pub struct SymPatternInit<O> {
    pub nb_cols: Vec<usize>,
    pub nb_rows: Vec<usize>,
    pub pattern_init: Vec<Configuration>,
    optimizer: O,
    ranges: Vec<(f64, f64)>, // (tree_angle_range, dy_range) flattened for optimizer that returns Vec<f64>
}

impl<O: Optimizer<f64>> Initializer for SymPatternInit<O> {
    fn initialize<E: Evaluator, Obj: Objective<Vec<f64>>>(&mut self, nb_trees: usize, objective: &Obj, config: &mut Configuration) -> () {

        let total_patterns: usize = self.nb_cols.iter().zip(self.nb_rows.iter())
            .map(|(cols, rows)| cols * rows)
            .sum();

        if nb_trees != total_patterns * 2 {
            panic!("SymPatternInit: number of trees ({}) does not match total patterns ({})", nb_trees, total_patterns);
        }

        let (best_param, _) = self.optimizer.optimize::<E, Obj>(&self.ranges[..], objective);

        self.pattern_init.clear();
        let nb_patterns = self.nb_cols.len();
        
        // 2. Use Paving solver to find best square layout and fill it
        let mut solver = Paving::new(nb_trees, PRECISION);

        for i in 0..nb_patterns {

            let angle = best_param[i * 2];
            let dy = best_param[i * 2 + 1];
            let pattern_config = Paving::create_initial_pattern_config(
                (angle, angle + 180.0), dy, PRECISION
            );
            solver.pave_rectangle(self.nb_cols[i], self.nb_rows[i], &pattern_config, &mut self.pattern_init[i]);
        }
        // il faut merger tous les solutions obtenus avec des patterns differents dans config

        solver.merge_configurations(&self.pattern_init[..], config);

    }
}
