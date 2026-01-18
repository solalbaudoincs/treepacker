use crate::eval::Evaluator;
use crate::optimizer::objectives::Objective;
use crate::prelude::*;
use crate::utils::{PRECISION, Paving};

#[derive(Clone)]
pub struct HorizontalMultiPatternObjective {
    pub nb_cols: Vec<usize>,
    pub nb_rows: Vec<usize>,
    pub nb_trees: usize,
    pub symmetric: bool,
}

impl HorizontalMultiPatternObjective {
    pub fn new(nb_cols: Vec<usize>, nb_rows: Vec<usize>, symmetric: bool) -> Self {
        let nb_trees: usize = nb_cols
            .iter()
            .zip(nb_rows.iter())
            .map(|(cols, rows)| cols * rows * 2)
            .sum();
        Self {
            nb_cols,
            nb_rows,
            nb_trees,
            symmetric,
        }
    }

    pub fn update_layout(&mut self, layout: (Vec<usize>, Vec<usize>)) {
        self.nb_cols = layout.0;
        self.nb_rows = layout.1;
        self.nb_trees = self
            .nb_cols
            .iter()
            .zip(self.nb_rows.iter())
            .map(|(cols, rows)| cols * rows * 2)
            .sum();
    }
}

impl Objective<Vec<f64>> for HorizontalMultiPatternObjective {
    type Context = (Vec<Configuration>, Configuration, Vec<ChristmasTree>);

    fn evaluate<E: Evaluator>(&self, params: Vec<f64>, ctx: &mut Self::Context) -> f64 {
        let (patterns_buffer, final_config, tree_buffer) = ctx;

        // 1. Prepare buffers
        if patterns_buffer.len() < self.nb_cols.len() {
            patterns_buffer.resize_with(self.nb_cols.len(), || Configuration::default());
        }
        final_config.clear();

        let nb_patterns = self.nb_cols.len();

        // 2. Use Paving solver to find best square layout and fill it
        let mut solver = Paving::new(self.nb_trees, PRECISION);

        for i in 0..nb_patterns {
            if self.nb_cols[i] == 0 {
                println!(
                    "PANIC WARNING: nb_cols[{}] is 0! nb_rows: {}, nb_trees: {}",
                    i, self.nb_rows[i], self.nb_trees
                );
            }
            let (angle, second_angle, dy) = if self.symmetric {
                let angle = params[i * 2];
                let dy = params[i * 2 + 1];
                (angle, angle + 180.0, dy)
            } else {
                // Asymmetric case: 3 params (angle1, angle2, dy)
                let angle = params[i * 3];
                let second_angle = params[i * 3 + 1];
                // dy is the 3rd param
                let dy = params[i * 3 + 2];
                (angle, second_angle, dy)
            };

            let pattern_config =
                Paving::create_initial_pattern_config((angle, second_angle), dy, PRECISION);
            patterns_buffer[i].clear();
            solver.pave_rectangle(
                self.nb_cols[i],
                self.nb_rows[i],
                &pattern_config,
                &mut patterns_buffer[i],
                tree_buffer,
            );
        }

        // 3. Merge solutions into final_config
        solver.merge_configurations(&patterns_buffer[..], final_config);

        // 4. Evaluate
        let score = E::evaluate(final_config);

        score
    }
}
