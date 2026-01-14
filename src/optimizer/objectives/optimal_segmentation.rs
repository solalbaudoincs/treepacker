use crate::eval::{Evaluator};
use crate::prelude::*;
use crate::utils::{Paving, PRECISION, Border};
use crate::optimizer::objectives::{Objective};
use crate::optimizer::objectives::ImprovementObjective;

#[derive(Clone)]
pub struct PavingOptimalSplitSize1 {
    pub config_buffer: Configuration,
    pub base_config: Configuration,
    pub nb_trees_to_add: usize,
    pub border: Border,
    pub nb_trees: usize,
}

impl PavingOptimalSplitSize1 {
    pub fn new(border: Border, nb_trees: usize) -> Self {
        Self {
            config_buffer: Configuration::pre_allocate(nb_trees),
            base_config: Configuration::pre_allocate(nb_trees),
            nb_trees_to_add: 0,
            border,
            nb_trees,
        }
    }

    fn evaluate_internal<E: Evaluator>(&mut self, tree_angle: f64) -> f64 {
        let pattern_config = Configuration::new(vec![ChristmasTree::new(0.0, 0.0, tree_angle)]);

        let mut paving = Paving::new(self.nb_trees_to_add, PRECISION);
        let nb_patterns = self.nb_trees_to_add; // Size1 -> 1 tree per pattern

        self.config_buffer.clone_from(&self.base_config);

        if self.config_buffer.forest.is_empty() {
            paving.pave_optimal_square(&pattern_config);
            self.config_buffer.clone_from(&paving.pool.config_buffer);
            return E::evaluate(&self.config_buffer);
        }

        paving.pave_optimal_split(nb_patterns, &pattern_config, &mut self.config_buffer, self.border);

        E::evaluate(&self.config_buffer)
    }
}

impl Objective<Vec<f64>> for PavingOptimalSplitSize1 {
    fn evaluate<E: Evaluator>(&mut self, params: Vec<f64>) -> f64 {
        if params.len() != 1 {
            panic!("PavingOptimalSplitSize1 expects 1 parameter (tree_angle)");
        }
        self.evaluate_internal::<E>(params[0])
    }
}

impl ImprovementObjective for PavingOptimalSplitSize1 {
    fn set_base_configuration(&mut self, config: &Configuration) {
        self.base_config.clone_from(config);
    }
    fn set_nb_trees_to_add(&mut self, nb: usize) {
        self.nb_trees_to_add = nb;
    }
    fn get_border(&self) -> Border {
        self.border
    }
}

#[derive(Clone)]
pub struct PavingOptimalSplitSize2Sym {
    pub config_buffer: Configuration,
    pub base_config: Configuration,
    pub nb_trees_to_add: usize,
    pub border: Border,
    pub nb_trees: usize,
}

impl PavingOptimalSplitSize2Sym {
    pub fn new(border: Border, nb_trees: usize) -> Self {
        Self {
            config_buffer: Configuration::pre_allocate(nb_trees),
            base_config: Configuration::pre_allocate(nb_trees),
            nb_trees_to_add: 0,
            border,
            nb_trees,
        }
    }

    fn evaluate_internal<E: Evaluator>(&mut self, tree_angle: f64, dy: f64) -> f64 {
        let pattern_config = Paving::create_initial_pattern_config((tree_angle, tree_angle + 180.0), dy, PRECISION);

        let mut paving = Paving::new(self.nb_trees_to_add, PRECISION);

        self.config_buffer.clone_from(&self.base_config);

        let nb_patterns_to_add = self.nb_trees_to_add / 2;

        if self.config_buffer.forest.is_empty() {
            paving.pave_optimal_square(&pattern_config);
            self.config_buffer.clone_from(&paving.pool.config_buffer);
        }
        else {
            paving.pave_optimal_split(nb_patterns_to_add, &pattern_config, &mut self.config_buffer, self.border);
        }

        E::evaluate(&self.config_buffer)
    }
}

impl Objective<Vec<f64>> for PavingOptimalSplitSize2Sym {
    fn evaluate<E: Evaluator>(&mut self, params: Vec<f64>) -> f64 {
        if params.len() != 2 {
            panic!("PavingOptimalSplitSize2Sym expects 2 parameters (tree_angle, dy)");
        }
        self.evaluate_internal::<E>(params[0], params[1])
    }
}

impl ImprovementObjective for PavingOptimalSplitSize2Sym {
    fn set_base_configuration(&mut self, config: &Configuration) {
        self.base_config.clone_from(config);
    }
    fn set_nb_trees_to_add(&mut self, nb: usize) {
        self.nb_trees_to_add = nb;
    }
    fn get_border(&self) -> Border {
        self.border
    }
}


#[derive(Clone)]
pub struct PavingOptimalSplitSize2ASym {
    pub config_buffer: Configuration,
    pub base_config: Configuration,
    pub nb_trees_to_add: usize,
    pub border: Border,
    pub nb_trees: usize,
}

impl PavingOptimalSplitSize2ASym {
    pub fn new(border: Border, nb_trees: usize) -> Self {
        Self {
            config_buffer: Configuration::pre_allocate(nb_trees),
            base_config: Configuration::pre_allocate(nb_trees),
            nb_trees_to_add: 0,
            border,
            nb_trees,
        }
    }

    fn evaluate_internal<E: Evaluator>(&mut self, tree_angle: (f64, f64), dy: f64) -> f64 {
        let pattern_config = Paving::create_initial_pattern_config((tree_angle.0, tree_angle.1 + 180.0), dy, PRECISION);

        let mut paving = Paving::new(self.nb_trees_to_add, PRECISION);

        self.config_buffer.clone_from(&self.base_config);

        let nb_patterns_to_add = self.nb_trees_to_add / 2;

        if self.config_buffer.forest.is_empty() {
            paving.pave_optimal_square(&pattern_config);
            self.config_buffer.clone_from(&paving.pool.config_buffer);
        }
        else {
            paving.pave_optimal_split(nb_patterns_to_add, &pattern_config, &mut self.config_buffer, self.border);
        }

        E::evaluate(&self.config_buffer)
    }
}

impl Objective<Vec<f64>> for PavingOptimalSplitSize2ASym {
    fn evaluate<E: Evaluator>(&mut self, params: Vec<f64>) -> f64 {
        if params.len() != 3 {
            panic!("PavingOptimalSplitSize2ASym expects 3 parameters (tree_angle1, tree_angle2, dy)");
        }
        self.evaluate_internal::<E>((params[0], params[1]), params[2])
    }
}

impl ImprovementObjective for PavingOptimalSplitSize2ASym {
    fn set_base_configuration(&mut self, config: &Configuration) {
        self.base_config.clone_from(config);
    }
    fn set_nb_trees_to_add(&mut self, nb: usize) {
        self.nb_trees_to_add = nb;
    }
    fn get_border(&self) -> Border {
        self.border
    }
}


#[derive(Clone)]
pub enum PavingOptimalSplit {
    Size1(PavingOptimalSplitSize1),
    Size2(PavingOptimalSplitSize2Sym),
    Size2ASym(PavingOptimalSplitSize2ASym),
}

impl PavingOptimalSplit {
    pub fn new(pattern_size: PatternSize, border: Border, nb_trees: usize) -> Self {
        match pattern_size {
            PatternSize::Size1 => Self::Size1(PavingOptimalSplitSize1::new(border, nb_trees)),
            PatternSize::Size2 => Self::Size2(PavingOptimalSplitSize2Sym::new(border, nb_trees)),
        }
    }
}

impl Objective<Vec<f64>> for PavingOptimalSplit {
    fn evaluate<E: Evaluator>(&mut self, params: Vec<f64>) -> f64 {
        match self {
            Self::Size1(obj) => obj.evaluate::<E>(params),
            Self::Size2(obj) => obj.evaluate::<E>(params),
            Self::Size2ASym(obj) => obj.evaluate::<E>(params),
        }
    }
}

impl ImprovementObjective for PavingOptimalSplit {
    fn set_base_configuration(&mut self, config: &Configuration) {
        match self {
            Self::Size1(obj) => obj.set_base_configuration(config),
            Self::Size2(obj) => obj.set_base_configuration(config),
            Self::Size2ASym(obj) => obj.set_base_configuration(config),
        }
    }
    fn set_nb_trees_to_add(&mut self, nb: usize) {
        match self {
            Self::Size1(obj) => obj.set_nb_trees_to_add(nb),
            Self::Size2(obj) => obj.set_nb_trees_to_add(nb),
            Self::Size2ASym(obj) => obj.set_nb_trees_to_add(nb),
        }
    }
    fn get_border(&self) -> Border {
        match self {
            Self::Size1(obj) => obj.get_border(),
            Self::Size2(obj) => obj.get_border(),
            Self::Size2ASym(obj) => obj.get_border(),
        }
    }
}
