use crate::eval::Evaluator;
use crate::log_info;
use crate::optimizer::init::Initializer;
use crate::optimizer::insertion::InsertionStrategy;
use crate::optimizer::objectives::Objective;
use crate::prelude::*;
use crate::utils::Border;

#[cfg(feature = "gui")]
use crate::prelude::LiveMessage;
#[cfg(feature = "gui")]
use std::sync::mpsc::Sender;

pub struct BacktrackingSolver {
    pub nb_trees: usize,
    pub max_steps: usize,
    pub step_size: f64,
    pub optimizer_max_iterations: usize,
    pub seed: u64,
    #[cfg(feature = "gui")]
    pub live_sender: Option<Sender<LiveMessage>>,
    #[cfg(feature = "gui")]
    pub live_iter: u64,
}

impl BacktrackingSolver {
    pub fn new(
        nb_trees: usize,
        max_steps: usize,
        step_size: f64,
        optimizer_max_iterations: usize,
        seed: u64,
    ) -> Self {
        Self {
            nb_trees,
            max_steps,
            step_size,
            optimizer_max_iterations,
            seed,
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

    pub fn get_score<E: Evaluator>(&self, config_buffer: &Configuration) -> f64 {
        E::evaluate(config_buffer)
    }

    pub fn remove_trees(&mut self, border: Border, config_buffer: &mut Configuration) -> usize {
        let initial_len = config_buffer.forest.len();
        let mut indexes: Vec<usize> = config_buffer.bonding_box_touching_trees(border).collect();

        indexes.sort_unstable();

        for index in indexes.iter().rev() {
            config_buffer.forest.remove(*index);
        }

        config_buffer.rebuild_rtree();
        initial_len - config_buffer.forest.len()
    }

    pub fn backtrack<E: Evaluator, Obj: Objective<Vec<f64>>, I: InsertionStrategy<Obj = Obj>>(
        &mut self,
        config_buffer: &mut Configuration,
        best_config_buffer: &mut Configuration,
        insertion_strategy: &mut I,
        objective: &Obj,
    ) {
        let borders = [Border::Top, Border::Bottom, Border::Left, Border::Right];
        let mut cpt = 1;

        loop {
            let mut improved = false;

            for &border in &borders {
                for _ in 0..cpt {
                    let n = self.remove_trees(border, config_buffer);
                    if n == 0 {
                        break;
                    }
                }

                let nb_trees_to_add =
                    (self.nb_trees as isize - config_buffer.forest.len() as isize).max(0) as usize;

                let score_before = self.get_score::<E>(best_config_buffer);
                self.insert_trees::<E, Obj, I>(
                    nb_trees_to_add,
                    border,
                    config_buffer,
                    best_config_buffer,
                    insertion_strategy,
                    objective,
                );
                let score_after = self.get_score::<E>(best_config_buffer);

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

    /// Inserts some trees based on an insertion strat and an objective, if we find a new best then we update the best_config_buffer
    ///
    /// # Args:
    /// * `nb_trees_to_add` - Number of trees to add
    /// * `border` - Border where to add trees
    /// * `config_buffer` - Current configuration buffer where to add trees
    /// * `best_config_buffer` - Best configuration buffer to compare against
    /// * `insertion_strategy` - Insertion strategy to use
    /// * `objective` - Objective to evaluate configurations
    ///
    /// # Returns:
    /// * `bool` - Whether the insertion improved the best configuration
    ///
    fn insert_trees<E: Evaluator, Obj: Objective<Vec<f64>>, I: InsertionStrategy<Obj = Obj>>(
        &mut self,
        nb_trees_to_add: usize,
        border: Border,
        config_buffer: &mut Configuration,
        best_config_buffer: &mut Configuration,
        insertion_strategy: &mut I,
        objective: &Obj,
    ) -> bool {
        if nb_trees_to_add == 0 {
            return false;
        }

        insertion_strategy.insert(nb_trees_to_add, border, config_buffer, objective);
        let score = E::evaluate(config_buffer);

        #[cfg(feature = "gui")]
        let best_score = E::evaluate(best_config_buffer);

        // "Current" snapshot for the GUI: best attempt from this insertion step.
        #[cfg(feature = "gui")]
        self.emit(LiveMessage::CurrentConfig(config_buffer.wrappers.clone()));

        let improved = score < best_score;

        if improved {
            let msg = format!(
                "Configuration improved using strategy {} (add {} trees): {} < {}",
                insertion_strategy.name(),
                nb_trees_to_add,
                score,
                best_score
            );
            log_info!("{}", msg);
            best_config_buffer.clone_from(config_buffer);

            #[cfg(feature = "gui")]
            {
                self.live_iter += 1;
                let new_best = E::evaluate(best_config_buffer);

                self.emit(LiveMessage::BestConfig(best_config_buffer.wrappers.clone()));
                self.emit(LiveMessage::UpdateScore(self.live_iter as f64, new_best));
                self.emit(LiveMessage::Log(msg));
            }
        } else {
            let msg = format!(
                "Configuration did not improve using strategy {} (add {} trees): {} >= {}",
                insertion_strategy.name(),
                nb_trees_to_add,
                score,
                best_score
            );
            log_info!("{}", msg);

            #[cfg(feature = "gui")]
            {
                self.live_iter += 1;
                self.emit(LiveMessage::BestConfig(best_config_buffer.wrappers.clone()));
                self.emit(LiveMessage::UpdateScore(self.live_iter as f64, best_score));
                self.emit(LiveMessage::Log(msg));
            }
        }

        // Reset current configuration to the best one found so far (revert if no improvement)
        config_buffer.clone_from(best_config_buffer);
        improved
    }

    /// Solve the configuration for a given evaluator and number of trees, tries
    pub fn run<
        E: Evaluator,
        ObjInit: Objective<Vec<f64>>,
        ObjInsert: Objective<Vec<f64>>,
        I: Initializer<Obj = ObjInit>,
        Strat: InsertionStrategy<Obj = ObjInsert>,
    >(
        &mut self,
        initializer: &mut I,
        init_objective: &mut ObjInit,
        insert_objective: &ObjInsert,
        insertion_strategy: &mut Strat,
        nb_trees: usize,
    ) {
        // Create local configuration buffers
        let mut config_buffer = Configuration::default();
        let mut best_config_buffer = Configuration::default();

        initializer.initialize(nb_trees, init_objective, &mut config_buffer);
        best_config_buffer.clone_from(&config_buffer);

        #[cfg(feature = "gui")]
        {
            self.emit(LiveMessage::BestConfig(best_config_buffer.wrappers.clone()));
            self.emit(LiveMessage::CurrentConfig(config_buffer.wrappers.clone()));
        }

        let initial_score = E::evaluate(&best_config_buffer);
        log_info!("Initial score: {:.6}", initial_score);
        log_info!(
            "Initial configuration has {} trees",
            config_buffer.forest.len()
        );

        #[cfg(feature = "gui")]
        {
            self.emit(LiveMessage::UpdateScore(
                self.live_iter as f64,
                initial_score,
            ));
            self.emit(LiveMessage::Log(format!(
                "Initial score: {:.6} ({} trees)",
                initial_score,
                config_buffer.forest.len()
            )));
        }

        for _ in 0..self.max_steps {
            self.backtrack::<E, ObjInsert, Strat>(
                &mut config_buffer,
                &mut best_config_buffer,
                insertion_strategy,
                insert_objective,
            );
        }
    }
}
