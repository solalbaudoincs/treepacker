use crate::eval::{Evaluator};
use crate::prelude::*;
use crate::utils::{Paving, PRECISION, Border};
use crate::optimizer::objectives::{ImprovementObjective};

#[derive(Clone)]
pub struct PavingOptimalSplitSize1 {
    pub border: Border,
    pub nb_trees: usize,
}

impl PavingOptimalSplitSize1 {
    pub fn new(border: Border, nb_trees: usize) -> Self {
        Self {
            border,
            nb_trees,
        }
    }

    fn evaluate_internal<E: Evaluator>(&self, tree_angle: f64, base_config: &Configuration, nb_trees_to_add: usize) -> f64 {
        let pattern_config = Configuration::new(vec![ChristmasTree::new(0.0, 0.0, tree_angle)]);

        let mut paving = Paving::new(nb_trees_to_add, PRECISION);
        let nb_patterns = nb_trees_to_add; // Size1 -> 1 tree per pattern

        let mut workspace = get_workspace(self.nb_trees).lock().unwrap();
        workspace.config_buffer.clone_from(base_config);

        if workspace.config_buffer.forest.is_empty() {
            paving.pave_optimal_square(&pattern_config, &mut workspace.config_buffer);
            return E::evaluate(&workspace.config_buffer);
        }

        paving.pave_optimal_split(nb_patterns, &pattern_config, &mut workspace.config_buffer, self.border);

        E::evaluate(&workspace.config_buffer)   
    }
}

impl ImprovementObjective<Vec<f64>> for PavingOptimalSplitSize1 {
    fn evaluate_change<E: Evaluator>(&self, params: Vec<f64>, base_config: &Configuration, nb_trees_to_add: usize) -> f64 {
        if params.len() != 1 {
            panic!("PavingOptimalSplitSize1 expects 1 parameter (tree_angle)");
        }
        self.evaluate_internal::<E>(params[0], base_config, nb_trees_to_add)
    }
}

#[derive(Clone)]
pub struct PavingOptimalSplitSize2Sym {
    pub border: Border,
    pub nb_trees: usize,
}

impl PavingOptimalSplitSize2Sym {
    pub fn new(border: Border, nb_trees: usize) -> Self {
        Self {
            border,
            nb_trees,
        }
    }

    fn evaluate_internal<E: Evaluator>(&self, tree_angle: f64, dy: f64, base_config: &Configuration, nb_trees_to_add: usize) -> f64 {
        let pattern_config = Paving::create_initial_pattern_config((tree_angle, tree_angle + 180.0), dy, PRECISION);

        let mut paving = Paving::new(nb_trees_to_add, PRECISION);

        let mut workspace = get_workspace(self.nb_trees).lock().unwrap();

        workspace.config_buffer.clone_from(base_config);

        let nb_patterns_to_add = nb_trees_to_add / 2;

        if workspace.config_buffer.forest.is_empty() {
            paving.pave_optimal_square(&pattern_config, &mut workspace.config_buffer);
        }
        else {
            paving.pave_optimal_split(nb_patterns_to_add, &pattern_config, &mut workspace.config_buffer, self.border);
        }

        E::evaluate(&workspace.config_buffer)
    }
}

impl ImprovementObjective<Vec<f64>> for PavingOptimalSplitSize2Sym {
    fn evaluate_change<E: Evaluator>(&self, params: Vec<f64>, base_config: &Configuration, nb_trees_to_add: usize) -> f64 {
        if params.len() != 2 {
            panic!("PavingOptimalSplitSize2Sym expects 2 parameters (tree_angle, dy)");
        }
        self.evaluate_internal::<E>(params[0], params[1], base_config, nb_trees_to_add)
    }
}

#[derive(Clone)]
pub struct PavingOptimalSplitSize2ASym {
    pub border: Border,
    pub nb_trees: usize,
}

impl PavingOptimalSplitSize2ASym {
    pub fn new(border: Border, nb_trees: usize) -> Self {
        Self {
            border,
            nb_trees,
        }
    }

    fn evaluate_internal<E: Evaluator>(&self, tree_angle: (f64, f64), dy: f64, base_config: &Configuration, nb_trees_to_add: usize) -> f64 {
        let pattern_config = Paving::create_initial_pattern_config((tree_angle.0, tree_angle.1 + 180.0), dy, PRECISION);

        let mut paving = Paving::new(nb_trees_to_add, PRECISION);

        let mut workspace = get_workspace(self.nb_trees).lock().unwrap();

        workspace.config_buffer.clone_from(base_config);

        let nb_patterns_to_add = nb_trees_to_add / 2;

        if workspace.config_buffer.forest.is_empty() {
            paving.pave_optimal_square(&pattern_config, &mut workspace.config_buffer);
        }
        else {
            paving.pave_optimal_split(nb_patterns_to_add, &pattern_config, &mut workspace.config_buffer, self.border);
        }

        E::evaluate(&workspace.config_buffer)
    }
}

impl ImprovementObjective<Vec<f64>> for PavingOptimalSplitSize2ASym {
    fn evaluate_change<E: Evaluator>(&self, params: Vec<f64>, base_config: &Configuration, nb_trees_to_add: usize) -> f64 {
        if params.len() != 3 {
            panic!("PavingOptimalSplitSize2ASym expects 3 parameters (tree_angle1, tree_angle2, dy)");
        }
        self.evaluate_internal::<E>((params[0], params[1]), params[2], base_config, nb_trees_to_add)
    }
}
