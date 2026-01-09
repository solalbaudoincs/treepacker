use crate::eval::{Evaluator};
use crate::prelude::Configuration;
use crate::prelude::ChristmasTree;
use crate::utils::{Paving, PRECISION, Border};
use crate::objectives::{Objective};
use crate::objectives::ImprovementObjective;

#[derive(Clone)]
pub struct TwoTreePavingOptimalSplit {
    pub config_buffer: Configuration,
    pub opposite_config_buffer: Configuration,
    pub nb_trees_to_add: usize,
    pub base_config: Configuration,
}

impl TwoTreePavingOptimalSplit {
    pub fn new(
    ) -> Self {
        let config_buffer = Configuration::pre_allocate(0);
        let opposite_config_buffer = Configuration::pre_allocate(0);
        let base_config = Configuration::pre_allocate(0);
        Self {
            config_buffer,
            opposite_config_buffer,
            nb_trees_to_add: 0,
            base_config,
        }
    }

    pub fn pre_allocate(nb_trees: usize) -> Self {
        let config_buffer = Configuration::pre_allocate(nb_trees);
        let opposite_config_buffer = Configuration::pre_allocate(nb_trees);
        let base_config = Configuration::pre_allocate(nb_trees);
        Self {
            config_buffer,
            opposite_config_buffer,
            nb_trees_to_add: 0,
            base_config,
        }
    }

    fn _evaluate<E: Evaluator>(&mut self, tree_angle: f64, dy: f64) -> f64 {
        // Use self.base_config as the reference to improve upon
        // Note: In the previous code, 'config' variable was passed in and modified if it was better.
        // Here, we just return the score. The caller handles applying the best result using the best params.

        let tree = ChristmasTree::new(0.0, 0.0, tree_angle);
        
        // pattern_config is the small block we are trying to tile
        let pattern_config = Paving::
            create_initial_pattern_config(tree, dy, PRECISION);

        let mut paving = Paving::
            new(self.nb_trees_to_add, PRECISION);
        
        let nb_patterns = self.nb_trees_to_add / 2;
        let (pattern_width, pattern_height) = pattern_config.bounding_box_dimensions();
        let is_wider = pattern_width >= pattern_height;
        let border = if is_wider { Border::Bottom } else { Border::Left };
        
        // Pave into buffers. Note: pave_optimal_split uses 'pattern_config' as the source tile, 
        // and appends to 'target_config' (which should be base_config + new trees? NO.)
        
        // Correction from previous read: pave_optimal_split takes (nb, pattern, TARGET, border).
        // It seems it generates trees INTO target.
        // So we need to start with base_config state in our buffers.
        
        self.config_buffer.clone_from(&self.base_config);
        self.opposite_config_buffer.clone_from(&self.base_config);

        paving.pave_optimal_split(nb_patterns, &pattern_config, &mut self.config_buffer, border);
        
        // Note: The original code used `&config` (the potential full result?) in the second call. 
        // Assuming it meant same pattern_config for now as logic suggests symmetry testing.
        paving.pave_optimal_split(nb_patterns, &pattern_config, &mut self.opposite_config_buffer, border.opposite());

        let score1 = E::evaluate(&self.config_buffer);
        let score2 = E::evaluate(&self.opposite_config_buffer);

        // We return the best score found
        if score1 < score2 {
            println!("score : {}", score1);
            score1
        } else {
            println!("score : {}", score2);
            score2
        }
    }
}

impl Objective<Vec<f64>> for TwoTreePavingOptimalSplit {
    
    fn evaluate<E: Evaluator>(&mut self, params: Vec<f64>) -> f64 {
        if params.len() != 2 {
            panic!("TwoTreePavingOptimalSplit expects exactly 2 parameters (tree_angle, dy)");
        }
        self._evaluate::<E>(params[0], params[1])
    }
}


impl ImprovementObjective for TwoTreePavingOptimalSplit {
    fn set_base_configuration(&mut self, config: &Configuration) {
        self.base_config.clone_from(config);
    }
    fn set_nb_trees_to_add(&mut self, nb: usize) {
        self.nb_trees_to_add = nb;
    }
}




#[derive(Clone)]
pub struct OneTreePavingOptimalSplit {
    pub config_buffer: Configuration,
    pub opposite_config_buffer: Configuration,
    pub nb_trees_to_add: usize,
    pub base_config: Configuration,
}

impl OneTreePavingOptimalSplit {
    pub fn new(
    ) -> Self {
        let config_buffer = Configuration::pre_allocate(0);
        let opposite_config_buffer = Configuration::pre_allocate(0);
        let base_config = Configuration::pre_allocate(0);
        Self {
            config_buffer,
            opposite_config_buffer,
            nb_trees_to_add: 0,
            base_config,
        }
    }

    pub fn pre_allocate(nb_trees: usize) -> Self {
        let config_buffer = Configuration::pre_allocate(nb_trees);
        let opposite_config_buffer = Configuration::pre_allocate(nb_trees);
        let base_config = Configuration::pre_allocate(nb_trees);
        Self {
            config_buffer,
            opposite_config_buffer,
            nb_trees_to_add: 0,
            base_config,
        }
    }

    fn _evaluate<E: Evaluator>(&mut self, tree_angle: f64) -> f64 {
        let pattern_config = Configuration
            ::new(vec![ChristmasTree::new(0.0, 0.0, tree_angle)]);

        let mut paving = Paving::
            new(self.nb_trees_to_add, PRECISION);
        
        let nb_patterns_to_add = self.nb_trees_to_add;
        let (pattern_width, pattern_height) = self.base_config.bounding_box_dimensions(); // Use base_config dimensions
        let is_wider = pattern_width >= pattern_height;
        let border = if is_wider { Border::Left } else { Border::Bottom };
        
        // Prepare buffers with base state
        self.config_buffer.clone_from(&self.base_config);
        self.opposite_config_buffer.clone_from(&self.base_config);

        paving.pave_optimal_split(nb_patterns_to_add, &pattern_config, &mut self.config_buffer, border);
        paving.pave_optimal_split(nb_patterns_to_add, &pattern_config, &mut self.opposite_config_buffer, border.opposite());

        let score1 = E::evaluate(&self.config_buffer);
        let score2 = E::evaluate(&self.opposite_config_buffer);

        if score1 < score2 {
            println!("score : {}", score1);
            score1
        } else {
             println!("score : {}", score2);
            score2
        }
    }
}

impl Objective<Vec<f64>> for OneTreePavingOptimalSplit {
    
    fn evaluate<E: Evaluator>(&mut self, params: Vec<f64>) -> f64 {
        if params.len() != 1 {
            panic!("OneTreePavingOptimalSplit expects exactly 1 parameter (tree_angle)");
        }
        self._evaluate::<E>(params[0])
    }
}

impl ImprovementObjective for OneTreePavingOptimalSplit {
    fn set_base_configuration(&mut self, config: &Configuration) {
        self.base_config.clone_from(config);
    }
    fn set_nb_trees_to_add(&mut self, nb: usize) {
        self.nb_trees_to_add = nb;
    }
}
