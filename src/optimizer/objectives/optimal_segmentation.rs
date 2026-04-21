use crate::eval::Evaluator;
use crate::optimizer::objectives::ImprovementObjective;
use crate::prelude::*;
use crate::utils::{Border, PRECISION, Paving};

use crate::optimizer::objectives::Objective;

pub struct PavingOptimalSplitSize1 {
    pub border: Border,
    pub nb_trees: usize,
    pub base_config: Configuration,
}

impl ImprovementObjective<Vec<f64>> for PavingOptimalSplitSize1 {
    type Context = (Configuration, Configuration, Vec<ChristmasTree>);
    fn evaluate_change<E: Evaluator>(
        &self,
        params: Vec<f64>,
        base_config: &Configuration,
        nb_trees_to_add: usize,
        ctx: &mut Self::Context,
    ) -> f64 {
        if params.len() != 1 {
            panic!("PavingOptimalSplitSize1 expects 1 parameter (tree_angle)");
        }
        let (config, scratch_config, tree_buffer) = ctx;
        self.evaluate_internal::<E>(
            params[0],
            base_config,
            nb_trees_to_add,
            config,
            scratch_config,
            tree_buffer,
        )
    }
}

impl Objective<Vec<f64>> for PavingOptimalSplitSize1 {
    type Context = (Configuration, Configuration, Vec<ChristmasTree>);

    fn evaluate<E: Evaluator>(&self, params: Vec<f64>, ctx: &mut Self::Context) -> f64 {
        if params.len() != 1 {
            panic!("PavingOptimalSplitSize1 expects 1 parameter (tree_angle)");
        }
        let (config, scratch, buf) = ctx;
        self.evaluate_internal::<E>(
            params[0],
            &self.base_config,
            self.nb_trees,
            config,
            scratch,
            buf,
        )
    }
}

impl PavingOptimalSplitSize1 {
    pub fn new(border: Border, nb_trees: usize, base_config: Configuration) -> Self {
        Self {
            border,
            nb_trees,
            base_config,
        }
    }

    fn evaluate_internal<E: Evaluator>(
        &self,
        tree_angle: f64,
        base_config: &Configuration,
        nb_trees_to_add: usize,
        ctx: &mut Configuration,
        scratch_config: &mut Configuration,
        tree_buffer: &mut Vec<ChristmasTree>,
    ) -> f64 {
        let pattern_config = Configuration::new(vec![ChristmasTree::new(0.0, 0.0, tree_angle)]);

        let mut paving = Paving::new(nb_trees_to_add, PRECISION);
        let nb_patterns = nb_trees_to_add; // Size1 -> 1 tree per pattern

        ctx.clone_from(base_config);

        if ctx.forest.is_empty() {
            // pave_optimal_square needs (pattern, config, scratch_config, tree_buffer)
            paving.pave_optimal_square(&pattern_config, ctx, scratch_config, tree_buffer);
            return E::evaluate(ctx);
        }

        // pave_optimal_split needs (..., config, border, tree_buffer)
        paving.pave_optimal_split(nb_patterns, &pattern_config, ctx, self.border, tree_buffer);
        E::evaluate(ctx)
    }
}

pub struct PavingOptimalSplitSize2Sym {
    pub border: Border,
    pub nb_trees: usize,
    pub base_config: Configuration,
}

impl PavingOptimalSplitSize2Sym {
    pub fn new(border: Border, nb_trees: usize, base_config: Configuration) -> Self {
        Self {
            border,
            nb_trees,
            base_config,
        }
    }

    fn evaluate_internal<E: Evaluator>(
        &self,
        tree_angle: f64,
        dy: f64,
        base_config: &Configuration,
        nb_trees_to_add: usize,
        ctx: &mut Configuration,
        scratch_config: &mut Configuration,
        tree_buffer: &mut Vec<ChristmasTree>,
    ) -> f64 {
        let pattern_config =
            Paving::create_initial_pattern_config((tree_angle, tree_angle + 180.0), dy, PRECISION);

        let mut paving = Paving::new(nb_trees_to_add, PRECISION);
        ctx.clone_from(base_config);

        let nb_patterns_to_add = nb_trees_to_add.div_ceil(2);

        if ctx.forest.is_empty() {
            paving.pave_optimal_square(&pattern_config, ctx, scratch_config, tree_buffer);
        } else {
            paving.pave_optimal_split(
                nb_patterns_to_add,
                &pattern_config,
                ctx,
                self.border,
                tree_buffer,
            );
        }

        E::evaluate(ctx)
    }
}

impl ImprovementObjective<Vec<f64>> for PavingOptimalSplitSize2Sym {
    type Context = (Configuration, Configuration, Vec<ChristmasTree>);
    fn evaluate_change<E: Evaluator>(
        &self,
        params: Vec<f64>,
        base_config: &Configuration,
        nb_trees_to_add: usize,
        ctx: &mut Self::Context,
    ) -> f64 {
        if params.len() != 2 {
            panic!("PavingOptimalSplitSize2Sym expects 2 parameters (tree_angle, dy)");
        }
        let (config, scratch, buf) = ctx;
        self.evaluate_internal::<E>(
            params[0],
            params[1],
            base_config,
            nb_trees_to_add,
            config,
            scratch,
            buf,
        )
    }
}

impl Objective<Vec<f64>> for PavingOptimalSplitSize2Sym {
    type Context = (Configuration, Configuration, Vec<ChristmasTree>);

    fn evaluate<E: Evaluator>(&self, params: Vec<f64>, ctx: &mut Self::Context) -> f64 {
        if params.len() != 2 {
            panic!("PavingOptimalSplitSize2Sym expects 2 parameters (tree_angle, dy)");
        }
        let (config, scratch, buf) = ctx;
        self.evaluate_internal::<E>(
            params[0],
            params[1],
            &self.base_config,
            self.nb_trees,
            config,
            scratch,
            buf,
        )
    }
}

pub struct PavingOptimalSplitSize2ASym {
    pub border: Border,
    pub nb_trees: usize,
    pub base_config: Configuration,
}

impl PavingOptimalSplitSize2ASym {
    pub fn new(border: Border, nb_trees: usize, base_config: Configuration) -> Self {
        Self {
            border,
            nb_trees,
            base_config,
        }
    }

    fn evaluate_internal<E: Evaluator>(
        &self,
        tree_angle: (f64, f64),
        dy: f64,
        base_config: &Configuration,
        nb_trees_to_add: usize,
        ctx: &mut Configuration,
        scratch_config: &mut Configuration,
        tree_buffer: &mut Vec<ChristmasTree>,
    ) -> f64 {
        let pattern_config = Paving::create_initial_pattern_config(
            (tree_angle.0, tree_angle.1 + 180.0),
            dy,
            PRECISION,
        );

        let mut paving = Paving::new(nb_trees_to_add, PRECISION);

        ctx.clone_from(base_config);

        let nb_patterns_to_add = nb_trees_to_add.div_ceil(2);

        if base_config.forest.is_empty() {
            paving.pave_optimal_square(&pattern_config, ctx, scratch_config, tree_buffer);
        } else {
            paving.pave_optimal_split(
                nb_patterns_to_add,
                &pattern_config,
                ctx,
                self.border,
                tree_buffer,
            );
        }

        E::evaluate(ctx)
    }
}

impl ImprovementObjective<Vec<f64>> for PavingOptimalSplitSize2ASym {
    type Context = (Configuration, Configuration, Vec<ChristmasTree>);
    fn evaluate_change<E: Evaluator>(
        &self,
        params: Vec<f64>,
        base_config: &Configuration,
        nb_trees_to_add: usize,
        ctx: &mut Self::Context,
    ) -> f64 {
        if params.len() != 3 {
            panic!(
                "PavingOptimalSplitSize2ASym expects 3 parameters (tree_angle1, tree_angle2, dy)"
            );
        }
        let (config, scratch, buf) = ctx;
        self.evaluate_internal::<E>(
            (params[0], params[1]),
            params[2],
            base_config,
            nb_trees_to_add,
            config,
            scratch,
            buf,
        )
    }
}

impl Objective<Vec<f64>> for PavingOptimalSplitSize2ASym {
    type Context = (Configuration, Configuration, Vec<ChristmasTree>);

    fn evaluate<E: Evaluator>(&self, params: Vec<f64>, ctx: &mut Self::Context) -> f64 {
        if params.len() != 3 {
            panic!("PavingOptimalSplitSize2ASym expects 3 parameters (angle1, angle2, dy)");
        }
        let (config, scratch, buf) = ctx;
        self.evaluate_internal::<E>(
            (params[0], params[1]),
            params[2],
            &self.base_config,
            self.nb_trees,
            config,
            scratch,
            buf,
        )
    }
}
