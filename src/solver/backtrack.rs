use crate::log_info;
use crate::eval::{Evaluator};
use crate::objectives::{ImprovementObjective, OneTreePavingOptimalSplit, TwoTreePavingOptimalSplit};
use crate::optimizers::BayesianOptimizer;
use crate::prelude::Configuration;
use crate::utils::{Border, PRECISION, PatternSize, Paving};
use crate::utils::{OptimizerInsertionStrategy, InsertionStrategy};

pub struct BacktrackingPool {
    pub best_config_buffer: Configuration,
    pub current_config_buffer: Configuration,
    pub buffer_size1: Configuration,
    pub buffer_size2: Configuration,
}

impl BacktrackingPool {
    pub fn new(
        nb_trees: usize,
    ) -> Self {
        let best_config_buffer = Configuration::pre_allocate(nb_trees);
        let current_config_buffer = Configuration::pre_allocate(nb_trees);
        let buffer_size1 = Configuration::pre_allocate(nb_trees);
        let buffer_size2 = Configuration::pre_allocate(nb_trees);
        Self {
            best_config_buffer,
            current_config_buffer,
            buffer_size1,
            buffer_size2,
        }
    }

    pub fn clear(&mut self) -> () {
        self.best_config_buffer.forest.clear();
        self.current_config_buffer.forest.clear();
        self.buffer_size1.forest.clear();
        self.buffer_size2.forest.clear();
    }
}

pub struct BacktrackingSolver {
    pub max_steps: usize,
    pub step_size: f64,
    pub optimizer_max_iterations: usize,
    pub seed: u64,
    pub pool: BacktrackingPool,
}

impl BacktrackingSolver {
    pub fn new(max_steps: usize, step_size: f64, optimizer_max_iterations: usize, seed: u64) -> Self {
        let pool = BacktrackingPool::new(0);
        Self {
            max_steps,
            step_size,
            optimizer_max_iterations,
            seed,
            pool,
        }
    }

    pub fn pre_allocate(&mut self, nb_trees: usize) -> () {
        self.pool = BacktrackingPool::new(nb_trees);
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
        self.pool
            .best_config_buffer
            .clone_from(&paving.pool.config_buffer);
        self.pool
            .current_config_buffer
            .clone_from(&self.pool.best_config_buffer);
    }

    pub fn get_best_configuration(&self) -> &Configuration {
        &self.pool.best_config_buffer
    }

    pub fn get_best_score<E: Evaluator>(&self) -> f64 {
        E::evaluate(&self.pool.best_config_buffer)
    }

    pub fn remove_trees(&mut self, border: Border) -> usize{

        let initial_len = self.pool.current_config_buffer.forest.len();

        let mut indexes: Vec<usize> = self.pool.current_config_buffer
            .bonding_box_touching_trees(border)
            .collect();

        indexes.sort_unstable();
    
        for index in indexes.iter().rev() {
            self.pool.current_config_buffer.forest.remove(*index);
        }

        self.pool.current_config_buffer.rebuild_rtree();
        initial_len - self.pool.current_config_buffer.forest.len()
    }

    pub fn backtrack<E: Evaluator>(
        &mut self
    ) {

        let (config_width, config_height) = self.pool.current_config_buffer.bounding_box_dimensions();
        let is_wider = config_width > config_height;
        let border = if is_wider { Border::Bottom } else { Border::Left };
        let mut cpt = 0;
        let mut nb_trees_to_add = 2;

        // essayer toutes les possibilités pour le nb de colonnes/rows à enlever
        // et toutes les combinaisons pour on right on left, en effet quand on enlève
        // des collonnes et qu on ameliore la configuration, avec insert alors current_config
        // change et du coup les colonnes/rows touching changent aussi
        // au prochain coup quand on enleve de l autre cote on a deja une configuration differente
        while self.pool.current_config_buffer.forest.len() > 0 {
            for _ in 0..cpt {
                nb_trees_to_add += self.remove_trees(border);
            }
            self.insert_trees::<E>(nb_trees_to_add, border);
            nb_trees_to_add = 0;

            for _ in 0..cpt {
                nb_trees_to_add += self.remove_trees(border.opposite());
            }
            self.insert_trees::<E>(nb_trees_to_add, border.opposite());
            nb_trees_to_add = 0;
            cpt += 1;
        }
    }

    fn insert_trees<E: Evaluator>(
        &mut self, nb_trees_to_add: usize, border: Border
    ) {
        // Try both insertion strategies (pattern size 1 and pattern size 2) and keep the best one
        let (config_width, config_height) = self.pool.current_config_buffer.bounding_box_dimensions();

        // Calculate rectangle dimensions based on what's missing to make a square
        let target_dimension = config_width.max(config_height);
        let rectangle_dimensions = match border {
            Border::Left | Border::Right => {
                // Adding on left/right, so we need to extend width
                let missing_width = target_dimension - config_width;
                (missing_width, config_height)
            },
            Border::Top | Border::Bottom => {
                // Adding on top/bottom, so we need to extend height
                let missing_height = target_dimension - config_height;
                (config_width, missing_height)
            },
        };

        log_info!("Target rectangle dimensions: {:?}", rectangle_dimensions);

        // Init buffers with current state
        self.pool.buffer_size1.clone_from(&self.pool.current_config_buffer);
        self.pool.buffer_size2.clone_from(&self.pool.current_config_buffer);

        // Strategy 2
        {
            log_info!("Trying insertion strategy with PatternSize::Size2");
            let mut objective = TwoTreePavingOptimalSplit
                ::pre_allocate(self.pool.buffer_size2.forest.len() + nb_trees_to_add);
            objective.set_base_configuration(&self.pool.buffer_size2);
            objective.set_nb_trees_to_add(nb_trees_to_add);

            let optimizer = BayesianOptimizer
                ::new(self.optimizer_max_iterations, self.seed, objective.clone());
            let ranges = vec![(0.0, 360.0), (-0.7, 0.7)];
            let mut strategy = OptimizerInsertionStrategy::new(
                optimizer,
                ranges,
                PatternSize::Size2,
            );
            log_info!("Using insertion strategy: {}", strategy.name());
            strategy.insert::<E>(&mut self.pool.buffer_size2, nb_trees_to_add, border, PatternSize::Size2);
        }
        // Strategy 1
        {
            log_info!("Trying insertion strategy with PatternSize::Size1");
            let mut objective = OneTreePavingOptimalSplit
                ::pre_allocate(self.pool.buffer_size1.forest.len() + nb_trees_to_add);
            objective.set_base_configuration(&self.pool.buffer_size1);
            objective.set_nb_trees_to_add(nb_trees_to_add);

            let optimizer = BayesianOptimizer
                ::new(self.optimizer_max_iterations, self.seed, objective.clone());
            let ranges = vec![(0.0, 360.0)];
            let mut strategy = OptimizerInsertionStrategy::new(
                optimizer,
                ranges,
                PatternSize::Size1,
            );
            log_info!("Using insertion strategy: {}", strategy.name());
            strategy.insert::<E>(&mut self.pool.buffer_size1, nb_trees_to_add, border, PatternSize::Size1);
        }


        let score1 = E::evaluate(&self.pool.buffer_size1);
        let score2 = E::evaluate(&self.pool.buffer_size2);

        log_info!("Score1: {}, Score2: {}", score1, score2);

        let best_buffer = if score1 < score2 {
            &self.pool.buffer_size1
        } else {
            &self.pool.buffer_size2
        };

        let best_score_strategies = if score1 < score2 { score1 } else { score2 };
        let best_global_score = E::evaluate(&self.pool.best_config_buffer);

        if best_score_strategies < best_global_score {
            log_info!("Configuration improved: {} < {}", best_score_strategies, best_global_score);
            self.pool.best_config_buffer.clone_from(best_buffer);
        } else {
            log_info!("Configuration did not improve");
        }
        
        // Reset current configuration to the best one found so far (revert if no improvement)
        self.pool.current_config_buffer.clone_from(&self.pool.best_config_buffer);
    }

    /// Solve the configuration for a given evaluator and number of trees, tries
    pub fn solve<E: Evaluator>(
        &mut self,
        init_config_pattern: &Configuration,
        nb_trees: usize,
    ) {
        self.pool.clear();
        self.initialize(init_config_pattern, nb_trees, PRECISION);

        let initial_score = E::evaluate(&self.pool.best_config_buffer);
        log_info!("Initial score: {:.6}", initial_score);
        log_info!("Initial configuration has {} trees", self.pool.current_config_buffer.forest.len());

        for _ in 0..self.max_steps {
            self.backtrack::<E>();
        }
    }
}
