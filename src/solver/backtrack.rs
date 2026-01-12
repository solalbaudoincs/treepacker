use crate::log_info;
use crate::eval::{Evaluator};
use crate::objectives::{ImprovementObjective, PavingOptimalSplit};
use crate::optimizers::BayesianOptimizer;
use crate::prelude::Configuration;
use crate::utils::{Border, PRECISION, PatternSize, Paving};
use crate::utils::{OptimizerInsertionStrategy, InsertionStrategy};
#[cfg(feature = "gui")]
use crate::live::LiveMessage;
#[cfg(feature = "gui")]
use std::sync::mpsc::Sender;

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
    pub nb_trees: usize,
    pub max_steps: usize,
    pub step_size: f64,
    pub optimizer_max_iterations: usize,
    pub seed: u64,
    pub pool: BacktrackingPool,
    #[cfg(feature = "gui")]
    pub live_sender: Option<Sender<LiveMessage>>,
    #[cfg(feature = "gui")]
    pub live_iter: u64,
}

impl BacktrackingSolver {
    pub fn new(nb_trees: usize, max_steps: usize, step_size: f64, optimizer_max_iterations: usize, seed: u64) -> Self {
        let pool = BacktrackingPool::new(nb_trees);
        Self {
            nb_trees,
            max_steps,
            step_size,
            optimizer_max_iterations,
            seed,
            pool,
            #[cfg(feature = "gui")]
            live_sender: None,
            #[cfg(feature = "gui")]
            live_iter: 0,
        }
    }

    #[cfg(feature = "gui")]
    pub fn set_live_sender(&mut self, sender: Sender<LiveMessage>) {
        self.live_sender = Some(sender);
    }

    #[cfg(feature = "gui")]
    fn emit(&self, msg: LiveMessage) {
        if let Some(tx) = &self.live_sender {
            let _ = tx.send(msg);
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
        let borders = [Border::Top, Border::Bottom, Border::Left, Border::Right];
        let mut cpt = 1;

        loop {
            let mut improved = false;

            for &border in &borders {
                let mut trees_removed = 0;
                for _ in 0..cpt {
                    let n = self.remove_trees(border);
                    trees_removed += n;
                    if n == 0 { break; }
                }

                if trees_removed == 0 {
                    // Reset current buffer if we touched it (removed 0 trees might still involve operations, or just safe reset)
                    // Although logic says no change, we ensure state is explicit.
                    if self.pool.current_config_buffer.forest.len() != self.pool.best_config_buffer.forest.len() {
                        self.pool.current_config_buffer.clone_from(&self.pool.best_config_buffer);
                    }
                    continue;
                }

                let nb_trees_to_add = (self.nb_trees as isize - self.pool.current_config_buffer.forest.len() as isize).max(0) as usize;
                
                let score_before = self.get_best_score::<E>();
                self.insert_trees::<E>(nb_trees_to_add, border);
                let score_after = self.get_best_score::<E>();

                if score_after < score_before {
                    improved = true;
                    break;
                }
            }

            if improved {
                return;
            }

            cpt += 1;
        }
    }

    fn insert_trees<E: Evaluator>(
        &mut self, nb_trees_to_add: usize, border: Border
    ) {
        if nb_trees_to_add == 0 {
            return;
        }

        // Init buffers with current state
        self.pool.buffer_size2.clone_from(&self.pool.current_config_buffer);
        self.pool.buffer_size1.clone_from(&self.pool.current_config_buffer);


        // Strategy 2
        {
            let mut objective = PavingOptimalSplit
                ::pre_allocate(
                    self.pool.buffer_size2.forest.len() + nb_trees_to_add, 
                    PatternSize::Size2,
                    border, 
                );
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
            strategy.insert::<E>(&mut self.pool.buffer_size2, nb_trees_to_add, PatternSize::Size2);
        }
        // Strategy 1
        {
            let mut objective = PavingOptimalSplit
                ::pre_allocate(
                    self.pool.buffer_size1.forest.len() + nb_trees_to_add,
                    PatternSize::Size1,
                    border, 
                );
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
            strategy.insert::<E>(&mut self.pool.buffer_size1, nb_trees_to_add, PatternSize::Size1);
        }


        let score1 = E::evaluate(&self.pool.buffer_size1);
        let score2 = E::evaluate(&self.pool.buffer_size2);

        let use_size1 = score1 < score2;
        let best_score_strategies = if use_size1 { score1 } else { score2 };
        let best_pattern_str = if use_size1 { "Size1" } else { "Size2" };

        #[cfg(feature = "gui")]
        let current_snapshot = if use_size1 {
            self.pool.buffer_size1.clone()
        } else {
            self.pool.buffer_size2.clone()
        };

        let best_global_score = E::evaluate(&self.pool.best_config_buffer);

        // "Current" snapshot for the GUI: best attempt from this insertion step.
        #[cfg(feature = "gui")]
        self.emit(LiveMessage::CurrentConfig(current_snapshot.wrappers.clone()));

        if best_score_strategies < best_global_score {
            let msg = format!(
                "Configuration improved using pattern {} (add {} trees): {} < {}",
                best_pattern_str,
                nb_trees_to_add,
                best_score_strategies,
                best_global_score
            );
            log_info!("{}", msg);

            if use_size1 {
                self.pool.best_config_buffer.clone_from(&self.pool.buffer_size1);
            } else {
                self.pool.best_config_buffer.clone_from(&self.pool.buffer_size2);
            }

            #[cfg(feature = "gui")]
            {
                self.live_iter += 1;
                let new_best = E::evaluate(&self.pool.best_config_buffer);

                self.emit(LiveMessage::BestConfig(self.pool.best_config_buffer.wrappers.clone()));
                self.emit(LiveMessage::UpdateScore(self.live_iter as f64, new_best));
                self.emit(LiveMessage::Log(msg));
            }

        } else {
            let msg = format!(
                "Configuration did not improve using best pattern {} (add {} trees): {} >= {}",
                best_pattern_str,
                nb_trees_to_add,
                best_score_strategies,
                best_global_score
            );
            log_info!("{}", msg);

            #[cfg(feature = "gui")]
            {
                self.live_iter += 1;
                self.emit(LiveMessage::BestConfig(self.pool.best_config_buffer.wrappers.clone()));
                self.emit(LiveMessage::UpdateScore(self.live_iter as f64, best_global_score));
                self.emit(LiveMessage::Log(msg));
            }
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

        #[cfg(feature = "gui")]
        {
            self.emit(LiveMessage::BestConfig(self.pool.best_config_buffer.wrappers.clone()));
            self.emit(LiveMessage::CurrentConfig(self.pool.current_config_buffer.wrappers.clone()));
        }

        let initial_score = E::evaluate(&self.pool.best_config_buffer);
        log_info!("Initial score: {:.6}", initial_score);
        log_info!("Initial configuration has {} trees", self.pool.current_config_buffer.forest.len());

        #[cfg(feature = "gui")]
        {
            self.emit(LiveMessage::UpdateScore(self.live_iter as f64, initial_score));
            self.emit(LiveMessage::Log(format!(
                "Initial score: {:.6} ({} trees)",
                initial_score,
                self.pool.current_config_buffer.forest.len()
            )));
        }

        for _ in 0..self.max_steps {
            self.backtrack::<E>();
        }
    }
}
