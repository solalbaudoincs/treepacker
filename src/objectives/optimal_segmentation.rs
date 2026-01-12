use crate::eval::{Evaluator};
use crate::prelude::Configuration;
use crate::prelude::ChristmasTree;
use crate::utils::{Paving, PRECISION, Border, PatternSize};
use crate::objectives::{Objective};
use crate::objectives::ImprovementObjective;

#[derive(Clone)]
pub struct PavingOptimalSplit {
    pub config_buffer: Configuration,
    pub opposite_config_buffer: Configuration,
    pub nb_trees_to_add: usize,
    pub base_config: Configuration,
    pub pattern_size: PatternSize,
    pub border: Border,
}

impl PavingOptimalSplit {
    pub fn new(pattern_size: PatternSize, border: Border) -> Self {
        let config_buffer = Configuration::pre_allocate(0);
        let opposite_config_buffer = Configuration::pre_allocate(0);
        let base_config = Configuration::pre_allocate(0);
        Self {
            config_buffer,
            opposite_config_buffer,
            nb_trees_to_add: 0,
            base_config,
            pattern_size,
            border,
        }
    }

    pub fn pre_allocate(nb_trees: usize, pattern_size: PatternSize, border: Border) -> Self {
        let config_buffer = Configuration::pre_allocate(nb_trees);
        let opposite_config_buffer = Configuration::pre_allocate(nb_trees);
        let base_config = Configuration::pre_allocate(nb_trees);
        Self {
            config_buffer,
            opposite_config_buffer,
            nb_trees_to_add: 0,
            base_config,
            pattern_size,
            border,
        }
    }

    fn init_pattern(&self, params: &[f64]) -> Configuration {
        match self.pattern_size {
            PatternSize::Size1 => {
                let tree_angle = params[0];
                Configuration::new(vec![ChristmasTree::new(0.0, 0.0, tree_angle)])
            }
            PatternSize::Size2 => {
                let tree_angle = params[0];
                let dy = params[1];
                let tree = ChristmasTree::new(0.0, 0.0, tree_angle);
                Paving::create_initial_pattern_config(tree, dy, PRECISION)
            }
        }
    }

    fn _evaluate<E: Evaluator>(&mut self, params: &[f64]) -> f64 {
        let pattern_config = self.init_pattern(params);

        let mut paving = Paving::new(self.nb_trees_to_add, PRECISION);
        
        let nb_patterns = match self.pattern_size {
            PatternSize::Size1 => self.nb_trees_to_add,
            PatternSize::Size2 => self.nb_trees_to_add / 2,
        };
        
        self.config_buffer.clone_from(&self.base_config);

        paving.pave_optimal_split(nb_patterns, &pattern_config, &mut self.config_buffer, self.border);

        E::evaluate(&self.config_buffer)
    }
}

impl Objective<Vec<f64>> for PavingOptimalSplit {
    fn evaluate<E: Evaluator>(&mut self, params: Vec<f64>) -> f64 {
        let expected_params = match self.pattern_size {
            PatternSize::Size1 => 1,
            PatternSize::Size2 => 2,
        };
        if params.len() != expected_params {
            panic!("PavingOptimalSplit with {:?} expects exactly {} parameter(s)", 
                   self.pattern_size, expected_params);
        }
        self._evaluate::<E>(&params)
    }
}

impl ImprovementObjective for PavingOptimalSplit {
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
