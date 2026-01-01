// This module take a regulare configuration with two trees and paves a rectangle with them
use crate::eval::Evaluator;
use crate::prelude::{ChristmasTree, Configuration, MAX_TREE_HEIGHT, MAX_TREE_WIDTH};

pub struct PavingSolverPool {
    pub line_buffer: Vec<Vec<ChristmasTree>>,
    pub config_buffer: Vec<Configuration>,
    pub best_config_buffer: Vec<Configuration>,
}

impl PavingSolverPool {
    pub fn new(nb_configs: usize) -> Self {
        Self {
            line_buffer: (0..nb_configs)
                .map(|nb_trees| Vec::with_capacity(nb_trees))
                .collect(),
            config_buffer: (0..nb_configs)
                .map(|nb_trees| Configuration::pre_allocate(nb_trees))
                .collect(),
            best_config_buffer: (0..nb_configs)
                .map(|nb_trees| Configuration::pre_allocate(nb_trees))
                .collect(),
        }
    }
}

pub struct PavingSolver<E: Evaluator> {
    pub max_iterations: usize,
    pub two_trees: Configuration,
    pub pool: PavingSolverPool,
    pub evaluator: E,
    pub precision: usize,
}

impl<E: Evaluator> PavingSolver<E> {
    pub fn new(
        max_iterations: usize,
        two_trees: Configuration,
        evaluator: E,
        precision: usize,
    ) -> Self {
        Self {
            max_iterations,
            two_trees,
            pool: PavingSolverPool::new(200),
            evaluator,
            precision,
        }
    }

    /// This method takes a configuration with two trees and returns a vector of configurations
    /// with the two trees paving a rectangle
    ///
    /// # Arguments
    ///
    /// * `nb_trees` - The number of trees to pave a rectangle
    ///
    pub fn solve(&mut self, nb_trees: usize) {
        for nb_two_trees in 1..=nb_trees / 2 {
            // We only create rectangles if the number of trees is a multiple of the line width
            // Width = nb_two_trees * 2
            self.pool.config_buffer[nb_trees].clear();
            self.pool.line_buffer[nb_trees].clear();

            if nb_trees % (nb_two_trees * 2) == 0 {
                Self::get_line(
                    nb_two_trees,
                    &self.two_trees,
                    &mut self.pool.config_buffer[nb_trees],
                    &mut self.pool.line_buffer[nb_trees],
                    self.precision,
                );
                Self::get_rectangle(
                    nb_trees,
                    &self.pool.line_buffer[nb_trees],
                    &mut self.pool.config_buffer[nb_trees],
                    self.precision,
                );
                let score = self
                    .evaluator
                    .evaluate(&mut self.pool.config_buffer[nb_trees]);
                let best_score = self
                    .evaluator
                    .evaluate(&mut self.pool.best_config_buffer[nb_trees]);

                println!("Generated config for {} trees: score = {}", nb_trees, score);

                if score < best_score {
                    println!(
                        "New best score for {} trees: {} (was {})",
                        nb_trees, score, best_score
                    );
                    self.pool.best_config_buffer[nb_trees]
                        .clone_from(&self.pool.config_buffer[nb_trees]);
                } else if best_score.is_infinite() && score.is_finite() {
                    // Handle NaN or explicit update if logic above failed for some reason
                    println!("First valid score for {} trees: {}", nb_trees, score);
                    self.pool.best_config_buffer[nb_trees]
                        .clone_from(&self.pool.config_buffer[nb_trees]);
                }
            }
        }
    }

    /// Modifies the configuration to contain a line of trees from the configuration of two trees
    ///
    /// # Arguments
    ///
    /// * `nb_two_trees` - The number of two trees configurations in the line
    /// * `two_trees_config` - The configuration of two trees
    /// * `config` - The configuration to modify
    /// * `line` - We also create a line of trees to use it latter
    ///
    fn get_line(
        nb_two_trees: usize,
        two_trees_config: &Configuration,
        config: &mut Configuration,
        line: &mut Vec<ChristmasTree>,
        precision: usize,
    ) {
        let dx = Self::compute_dx(two_trees_config, precision);
        for i in 0..nb_two_trees {
            for tree in two_trees_config.forest.clone() {
                let mut new_tree = tree.clone();
                new_tree.center_x += dx * i as f64;
                line.push(new_tree);
                config.add_tree(new_tree);
            }
        }
    }

    /// Computes the displacement to place the two trees configuration in the line
    ///
    /// # Arguments
    ///
    /// * `two_trees_config` - The configuration of two trees
    /// * `precision` - The power of 10 to use for the precision of the displacement
    ///
    /// # Returns
    ///
    /// * `dx` - The displacement to place the two trees configuration in the line
    fn compute_dx(two_trees_config: &Configuration, precision: usize) -> f64 {
        let (_, _, pattern_max_x, _) = two_trees_config.bounding_box();

        let mut candidates = two_trees_config.forest.clone();

        // Initial placement: Avoid touching trees
        let mut shift_x = pattern_max_x + MAX_TREE_WIDTH;

        for tree in &mut candidates {
            tree.center_x += shift_x;
        }

        // Squeeze logic
        let mut step = 0.5;
        for _ in 0..precision {
            loop {
                // Check if valid
                for tree in &mut candidates {
                    tree.center_x -= step;
                }
                if !two_trees_config.check_collision_with_trees(&candidates) {
                    shift_x -= step;
                } else {
                    // Return to the previous position
                    for tree in &mut candidates {
                        tree.center_x += step;
                    }
                    break;
                }
            }
            step /= 10.0;
        }

        shift_x
    }

    fn get_rectangle(
        nb_trees_total: usize,
        line_config: &Vec<ChristmasTree>,
        config: &mut Configuration,
        precision: usize,
    ) {
        let dy = Self::compute_dy(config, precision);
        let nb_lines = nb_trees_total / line_config.len();
        for i in 0..nb_lines {
            for tree in line_config {
                let mut new_tree = tree.clone();
                new_tree.center_y += dy * (i + 1) as f64;
                config.add_tree(new_tree);
            }
        }
    }

    fn compute_dy(line_config: &Configuration, precision: usize) -> f64 {
        let (_, _, _, pattern_max_y) = line_config.bounding_box();

        let mut candidates = line_config.forest.clone();

        // Initial placement: Avoid touching trees
        let mut shift_y = pattern_max_y + MAX_TREE_HEIGHT;

        for tree in &mut candidates {
            tree.center_y += shift_y;
        }

        // Squeeze logic
        let mut step = 0.5;
        for _ in 0..precision {
            loop {
                // Check if valid
                for tree in &mut candidates {
                    tree.center_y -= step;
                }

                if !line_config.check_collision_with_trees(&candidates) {
                    println!("Shift y: {}", shift_y);
                    shift_y -= step;
                } else {
                    // Return to the previous position
                    for tree in &mut candidates {
                        tree.center_y += step;
                    }
                    break;
                }
            }
            step /= 10.0;
        }

        shift_y
    }
}
