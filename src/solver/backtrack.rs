use crate::eval::Evaluator;
use crate::prelude::Configuration;
use crate::utils::Paving;

pub struct BacktrackingSolver {
    pub max_steps: usize,
    pub step_size: f64,
    pub best_config_buffer: Configuration,
    pub current_config_buffer: Configuration,
}

impl BacktrackingSolver {
    pub fn new(max_steps: usize, step_size: f64) -> Self {
        let best_config_buffer = Configuration::pre_allocate(0);
        let current_config_buffer = Configuration::pre_allocate(0);
        Self {
            max_steps,
            step_size,
            best_config_buffer,
            current_config_buffer,
        }
    }

    pub fn pre_allocate(max_steps: usize, step_size: f64, nb_trees: usize) -> Self {
        let best_config_buffer = Configuration::pre_allocate(nb_trees);
        let current_config_buffer = Configuration::pre_allocate(nb_trees);
        Self {
            max_steps,
            step_size,
            best_config_buffer,
            current_config_buffer,
        }
    }

    /// Initialize a solution with a certain paving of the configuration that approximates the optimal square
    /// this should be called before solve
    ///
    /// # Arguments
    /// * `pattern_config` - The initial configuration to base the paving on
    /// * `nb_trees` - The number of trees to consider in the paving
    /// * `precision` - The precision to use in the paving
    /// * `pattern_dimensions_precision` - The precision for the pattern dimensions
    ///
    /// # Returns
    /// * None - The best configuration is stored in the solver instance
    ///
    pub fn initialize(
        &mut self,
        pattern_config: &Configuration,
        nb_trees: usize,
        precision: usize,
    ) {
        let mut paving = Paving::new(
            nb_trees,
            precision,
        );
        paving.pave_optimal_square(pattern_config);
        self.best_config_buffer
            .clone_from(&paving.pool.config_buffer);
        self.current_config_buffer
            .clone_from(&self.best_config_buffer);
    }

    pub fn get_best_configuration(&self) -> &Configuration {
        &self.best_config_buffer
    }

    pub fn get_best_score<F: Evaluator>(&self, eval: F) -> f64 {
        eval.evaluate(&self.best_config_buffer)
    }

    fn remove_trees(&mut self, on_x: bool, on_right: bool) -> usize{

        let initial_len = self.current_config_buffer.forest.len();

        let mut indexes: Vec<usize> = self.current_config_buffer
            .bonding_box_touching_trees(on_x, on_right)
            .collect();

        indexes.sort_unstable();
    
        for index in indexes.iter().rev() {
            self.current_config_buffer.forest.remove(*index);
        }

        self.current_config_buffer.rebuild_rtree();
        initial_len - self.current_config_buffer.forest.len()
    }

    
    pub fn backtrack(&mut self) {

        let (config_width, config_height) = self.current_config_buffer.bounding_box_dimensions();
        let on_x = config_width > config_height;
        let mut cpt = 0;
        let mut nb_trees_to_add = 2;

        // essayer toutes les possibilités pour le nb de colonnes/rows à enlever
        // et toutes les combinaisons pour on right on left, en effet quand on enlève
        // des collonnes et qu on ameliore la configuration, avec insert alors current_config
        // change et du coup les colonnes/rows touching changent aussi
        // au prochain coup quand on enleve de l autre cote on a deja une configuration differente
        while self.current_config_buffer.forest.len() > 0 {
            for _ in 0..cpt {
                nb_trees_to_add += self.remove_trees(on_x, true);
            }
            self.insert_trees(nb_trees_to_add);
            nb_trees_to_add = 0;

            for _ in 0..cpt {
                nb_trees_to_add += self.remove_trees(on_x, false);
            }
            self.insert_trees(nb_trees_to_add);
            nb_trees_to_add = 0;
            cpt += 1;
        }
    }

    fn insert_trees(&mut self, nb_trees_to_add: usize) {
        // insertion using different optimizers seeing which is best
        let (config_width, config_height) = self.current_config_buffer.bounding_box_dimensions();

        let on_x = config_width > config_height;

        // Tester toutes les méthodes d'insertion
        let one_tree_sa =
            self.insert_one_tree_sa(&mut self.current_config_buffer, nb_trees_to_add, on_x);
        let two_tree_sa =
            self.insert_two_trees_sa(&mut self.current_config_buffer, nb_trees_to_add, on_x);
        let one_tree_paving =
            self.insert_one_tree_paving(&mut self.current_config_buffer, nb_trees_to_add, on_x);
        let two_tree_paving =
            self.insert_two_trees_paving(&mut self.current_config_buffer, nb_trees_to_add, on_x);

        // Evaluate all configurations and keep the best one
        let mut best_config = &one_tree_sa;
        let mut best_score = eval.evaluate(best_config);
        for config in [&two_tree_sa, &one_tree_paving, &two_tree_paving] {
            let score = eval.evaluate(config);
            if score < best_score {
                best_score = score;
                best_config = config;
            }
        }
        self.current_config_buffer.clone_from(best_config);
    }

    /// Solve the configuration for a given evaluator and number of trees, tries
    pub fn solve(
        &mut self,
        init_config_pattern: &Configuration,
        nb_trees: usize,
    ) {

        let precision = 10;
        self.initialize(init_config_pattern, nb_trees, precision);

        for _ in 0..self.max_steps {
            self.backtrack();
        }
    }
}
