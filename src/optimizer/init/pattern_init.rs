use super::Initializer;
use crate::eval::ScoreEvaluator;
use crate::optimizer::objectives::HorizontalMultiPatternObjective;
use crate::optimizer::optimizers::{
    CmaesOptimizer, Optimizer, SimulatedAnnealing, constrained_layout_neighborhood,
};
use crate::prelude::Configuration;
use crate::utils::{PRECISION, Paving};

pub struct SymPatternInit<O> {
    pub pattern_init: Vec<Configuration>,
    nb_separators: usize,
    optimizer: O,
    ranges: Vec<(f64, f64)>, // (tree_angle_range, dy_range) flattened for optimizer that returns Vec<f64>
}

impl<O: Optimizer<f64>> Initializer for SymPatternInit<O> {
    type E = ScoreEvaluator;
    type Obj = HorizontalMultiPatternObjective;
    fn initialize(
        &mut self,
        nb_trees: usize,
        objective: &mut Self::Obj,
        config: &mut Configuration,
    ) -> () {
        let mut initial_cols = vec![0; self.nb_separators];
        let mut initial_rows = vec![0; self.nb_separators];

        if self.nb_separators > 0 {
            // Distribute nb_trees among separators roughly equal
            let total_slots = (nb_trees + 1) / 2;
            let slots_per_pattern = total_slots / self.nb_separators;
            let mut remainder = total_slots % self.nb_separators;

            for i in 0..self.nb_separators {
                let mut area = slots_per_pattern;
                if remainder > 0 {
                    area += 1;
                    remainder -= 1;
                }
                // Find square factors
                let sqrt = (area as f64).sqrt() as usize;
                let c = sqrt.max(1);
                let r = area / c;
                // Note: r*c might be < area if area is prime, but integer division floors.
                // We should ensure r*c approx area.
                // Actually get_factors logic finds factors of exact area.
                // For initialization, let's just use exact area if possible?
                // Or just set something simple.
                initial_cols[i] = c;
                initial_rows[i] = r;
                if r * c == 0 {
                    initial_cols[i] = 1;
                    initial_rows[i] = 1;
                }
            }
        }

        objective.update_layout((initial_cols.clone(), initial_rows.clone()));

        // 1. Define Layout Objective
        let layout_obj = |layout_vec: &(Vec<usize>, Vec<usize>)| -> f64 {
            objective.update_layout(layout_vec.clone());
            let (_, score) = self
                .optimizer
                .optimize::<Self::E, Self::Obj>(&self.ranges[..], objective);
            score
        };

        // 2. Run SA
        // We need an SA instance.
        // We can create a default one or make it configurable. For now default.
        let mut sa = SimulatedAnnealing::<(Vec<usize>, Vec<usize>)>::default_config(100);
        // Customize neighborhood
        // Use our constrained one from sa module

        let (best_layout, _) = sa.optimize(
            (initial_cols.clone(), initial_rows.clone()),
            layout_obj,
            constrained_layout_neighborhood,
        );

        objective.update_layout(best_layout.clone());

        let (best_param, _) = self
            .optimizer
            .optimize::<Self::E, Self::Obj>(&self.ranges[..], objective);

        self.pattern_init.clear();
        let nb_patterns = objective.nb_cols.len();
        if self.pattern_init.len() < nb_patterns {
            self.pattern_init.resize_with(nb_patterns, Default::default);
        }

        // 5. Use Paving solver to fill with best params
        let mut solver = Paving::new(nb_trees, PRECISION);
        let mut tree_buffer = Vec::new();

        for i in 0..nb_patterns {
            let angle = best_param[i * 2];
            let dy = best_param[i * 2 + 1];
            let pattern_config =
                Paving::create_initial_pattern_config((angle, angle + 180.0), dy, PRECISION);
            solver.pave_rectangle(
                objective.nb_cols[i],
                objective.nb_rows[i],
                &pattern_config,
                &mut self.pattern_init[i],
                &mut tree_buffer,
            );
        }
        // il faut merger tous les solutions obtenus avec des patterns differents dans config

        solver.merge_configurations(&self.pattern_init[..], config);
    }
}

impl SymPatternInit<CmaesOptimizer> {
    pub fn new(max_generations: usize, ranges: Vec<(f64, f64)>, nb_separators: usize) -> Self {
        let full_ranges = ranges.repeat(nb_separators);
        Self {
            pattern_init: Vec::new(),
            optimizer: CmaesOptimizer::new(max_generations),
            ranges: full_ranges,
            nb_separators,
        }
    }
}

pub struct ASymPatternInit<O> {
    pub nb_cols: Vec<usize>,
    pub nb_rows: Vec<usize>,
    pub pattern_init: Vec<Configuration>,
    pub optimizer: O,
    pub ranges: Vec<(f64, f64)>, // (tree_angle_range, dy_range) flattened for optimizer that returns Vec<f64>
}

impl<O: Optimizer<f64>> Initializer for ASymPatternInit<O> {
    type E = ScoreEvaluator;
    type Obj = HorizontalMultiPatternObjective;
    fn initialize(
        &mut self,
        nb_trees: usize,
        objective: &mut Self::Obj,
        config: &mut Configuration,
    ) -> () {
        let total_patterns: usize = self
            .nb_cols
            .iter()
            .zip(self.nb_rows.iter())
            .map(|(cols, rows)| cols * rows)
            .sum();

        if nb_trees / 2 != total_patterns {
            panic!(
                "ASymPatternInit: number of trees ({}) does not match total patterns ({})",
                nb_trees, total_patterns
            );
        }

        let (best_param, _) = self
            .optimizer
            .optimize::<Self::E, Self::Obj>(&self.ranges[..], objective);
        self.pattern_init.clear();
        let nb_patterns = self.nb_cols.len();
        if self.pattern_init.len() < nb_patterns {
            self.pattern_init.resize_with(nb_patterns, Default::default);
        }

        // 2. Use Paving solver to find best square layout and fill it
        let mut solver = Paving::new(nb_trees, PRECISION);
        let mut tree_buffer = Vec::new();

        for i in 0..nb_patterns {
            let angle = best_param[i * 3];
            let second_angle = best_param[i * 3 + 1];
            let dy = best_param[i * 3 + 2];
            let pattern_config =
                Paving::create_initial_pattern_config((angle, second_angle), dy, PRECISION);
            solver.pave_rectangle(
                self.nb_cols[i],
                self.nb_rows[i],
                &pattern_config,
                &mut self.pattern_init[i],
                &mut tree_buffer,
            );
        }
        // il faut merger tous les solutions obtenus avec des patterns differents dans config

        solver.merge_configurations(&self.pattern_init[..], config);
    }
}
