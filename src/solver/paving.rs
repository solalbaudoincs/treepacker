// This module take a regulare configuration with two trees and paves a rectangle with them
use crate::eval::Evaluator;
use crate::prelude::{ChristmasTree, Configuration, TREE_RADIUS};

pub struct PavingSolverPool {
    pub line_buffer: Vec<ChristmasTree>,
    pub config_buffer: Configuration,
}

impl PavingSolverPool {
    pub fn new(nb_trees: usize) -> Self {
        Self {
            line_buffer: Vec::with_capacity(nb_trees/2),
            config_buffer: Configuration::pre_allocate(nb_trees),
        }
    }
}

pub struct PavingSolver<E: Evaluator> {
    pub two_trees_config: Configuration,
    pub nb_trees: usize,
    pub pool: PavingSolverPool,
    pub evaluator: E,
    pub precision: usize,
    pub dx: Option<f64>,
    pub dy: Option<f64>,
}

impl<E: Evaluator> PavingSolver<E> {
    pub fn new(
        two_trees_config: Configuration,
        nb_trees: usize,
        evaluator: E,
        precision: usize,
    ) -> Self {
        Self {
            two_trees_config,
            nb_trees,
            pool: PavingSolverPool::new(nb_trees),
            evaluator,
            precision,
            dx: None,
            dy: None,
        }
    }

    pub fn create_initial_two_trees_config(tree: ChristmasTree, precision: usize) -> Configuration {
        let mut config = Configuration::new(vec![tree.clone()]);
        
        // Calculate optimal dx using squeeze logic
        let tree2 = Self::_compute_two_trees_config(&config, precision);
        config.add_tree(tree2);

        config
    }
    
    /// Computes the optimal horizontal displacement between two trees
    ///
    /// # Arguments
    ///
    /// * `tree` - The first tree
    /// * `precision` - The power of 10 to use for the precision of the displacement
    ///
    /// # Returns
    ///
    /// * `tree2` - The second tree positioned optimally next to the first
    fn _compute_two_trees_config(config: &Configuration, precision: usize) -> ChristmasTree {

        let tree1 = config.forest[0].clone();
        
        // Create the second tree rotated 180 degrees
        let mut tree2 = tree1.clone();
        
        // Initial placement: far enough to avoid collision
        let mut shift_x = tree1.center_x + TREE_RADIUS * 3.0;
        tree2.center_x += shift_x;
        tree2.angle += 180.0;
        
        // Squeeze logic: progressively move tree2 closer to tree1
        let mut step = 0.5;
        for _ in 0..precision {
            loop {
                tree2.center_x -= step;
                
                if !config.check_collision_with_trees(&[tree2]) {
                    shift_x -= step;
                } else {
                    // Collision detected, move back
                    tree2.center_x += step;
                    break;
                }
            }
            step /= 10.0;
        }
        
        tree2
    }

    /// This method takes a configuration with two trees and returns a configuration
    /// with a line of trees paved from the two trees configuration forming a line
    pub fn pave_line(&mut self)  {
        self.pool.line_buffer.clear();
        
        Self::get_rows(
            self.nb_trees / 2,
            &self.two_trees_config,
            &mut self.pool.line_buffer,
            self.precision,
        );
    }

    /// This method takes a configuration with two trees and returns a vector of configurations
    /// with the two trees paving a rectangle
    ///
    /// # Arguments
    ///
    /// * `nb_trees` - The number of trees to pave a rectangle
    ///
    pub fn pave_rectangle(&mut self) {
        // Calculate the dimensions of the two-trees pattern
        let (pattern_width, pattern_height) = self.two_trees_config.bounding_box_dimensions();
        
        // We have nb_trees / 2 two-tree configurations to place
        let nb_two_tree_configs = self.nb_trees / 2;
        
        // Find the optimal grid layout (most square-like)
        let (best_cols, best_rows) = Self::find_best_grid_layout(
            nb_two_tree_configs,
            pattern_width,
            pattern_height,
        );
        
        println!("Optimal layout for {} trees: {} cols x {} rows (two-tree configs)", 
                 self.nb_trees, best_cols, best_rows);
        
        // Build the configuration with the optimal layout
        self.pool.config_buffer.clear();
        self.pool.line_buffer.clear();
        
        // Create a line with best_cols two-tree configs
        Self::get_rows(
            best_cols,
            &self.two_trees_config,
            &mut self.pool.line_buffer,
            self.precision,
        );
        
        // Check score after line creation
        let mut line_config = Configuration::new(self.pool.line_buffer.clone());
        let line_score = self.evaluator.evaluate(&mut line_config);
        
        if line_score.is_infinite() {
            println!("[ERROR] Line configuration failed (inf score) after get_rows for {} trees!", self.nb_trees);
        }
        
        // Stack best_rows lines to form the rectangle
        Self::get_rectangle(
            best_rows,
            &self.two_trees_config,
            &self.pool.line_buffer,
            &mut self.pool.config_buffer,
            self.precision,
        );
        
        let score = self
            .evaluator
            .evaluate(&mut self.pool.config_buffer);
        
        if score.is_infinite() {
            println!("[ERROR] Rectangle configuration failed (inf score) after get_rectangle for {} trees!", self.nb_trees);
        }
        
        println!("Generated config for {} trees: score = {}", self.nb_trees, score);
        
    }
    
    /// Find the best grid layout (cols x rows) to make the most square-like shape
    /// 
    /// # Arguments
    /// 
    /// * `nb_configs` - Total number of two-tree configurations to place
    /// * `config_width` - Width of one two-tree configuration
    /// * `config_height` - Height of one two-tree configuration
    ///
    /// # Returns
    ///
    /// * `(cols, rows)` - The number of columns and rows that make the most square shape
    fn find_best_grid_layout(nb_configs: usize, config_width: f64, config_height: f64) -> (usize, usize) {
        let mut best_cols = 1;
        let mut best_rows = nb_configs;
        let mut best_ratio_diff = f64::INFINITY;
        
        // Try all divisors of nb_configs
        for cols in 1..=nb_configs {
            let rows = nb_configs / cols;
            let total_width = cols as f64 * config_width;
            let total_height = rows as f64 * config_height;
            
            // Calculate how far from square (ratio 1:1) this layout is
            let ratio = total_width / total_height;
            let ratio_diff = (ratio - 1.0).abs();
            
            if ratio_diff < best_ratio_diff {
                best_ratio_diff = ratio_diff;
                best_cols = cols;
                best_rows = rows;
            }
        }
        
        (best_cols, best_rows)
    }

    /// Modifies the configuration to contain a line of trees from the configuration of two trees
    ///
    /// # Arguments
    ///
    /// * `nb_configs` - The number of two trees configurations in the line
    /// * `two_trees_config` - The configuration of two trees
    /// * `line` - We also create a line of trees to use it latter
    ///
    fn get_rows(
        nb_rows: usize,
        two_trees_config: &Configuration,
        line: &mut Vec<ChristmasTree>,
        precision: usize,
    ) {
        let dx = Self::_compute_dx(two_trees_config, precision);
        for i in 0..nb_rows {
            for tree in two_trees_config.forest.clone() {
                let mut new_tree = tree.clone();
                new_tree.center_x += dx * i as f64;
                line.push(new_tree);
            }
        }
    }

    fn get_rectangle(
        nb_rows: usize,
        two_trees_config: &Configuration,
        line_config: &Vec<ChristmasTree>,
        config: &mut Configuration,
        precision: usize,
    ) {

        let dy = Self::_compute_dy(two_trees_config, precision);
        for i in 0..nb_rows {
            for tree in line_config {
                let mut new_tree = tree.clone();
                new_tree.center_y += dy * (i + 1) as f64;
                config.add_tree(new_tree);
            }
        }
    }

    /// Computes the displacement to place the configuration in the line
    ///
    /// # Arguments
    ///
    /// * `config` - The configuration of trees
    /// * `precision` - The power of 10 to use for the precision of the displacement
    ///
    /// # Returns
    ///
    /// * `dx` - The displacement to place the two trees configuration in the line
    fn _compute_dx(config: &Configuration, precision: usize) -> f64 {
        let (_, _, pattern_max_x, _) = config.bounding_box();

        let mut candidates = config.forest.clone();

        // Initial placement: Avoid touching trees
        let mut shift_x = pattern_max_x + TREE_RADIUS * 3.0;

        for tree in &mut candidates {
            tree.center_x += shift_x;
        }

        // Squeeze logic
        let mut step = 0.5;
        for _ in 0..precision {
            loop {
                for tree in &mut candidates {
                    tree.center_x -= step;
                }
                if !config.check_collision_with_trees(&candidates) {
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

    /// Computes the displacement to place the configuration in a column
    ///
    /// # Arguments
    /// * `config`
    /// * `precision` - The power of 10 to use for the precision of the displacement
    /// 
    /// # Returns
    /// * `dy` - The displacement to place the two trees configuration in the column
    fn _compute_dy(config: &Configuration, precision: usize) -> f64 {
        let (_, _, _, pattern_max_y) = config.bounding_box();

        let mut candidates = config.forest.clone();

        // Initial placement: Avoid touching trees
        let mut shift_y = pattern_max_y + TREE_RADIUS * 3.0;

        for tree in &mut candidates {
            tree.center_y += shift_y;
        }


        // Squeeze logic
        let mut step = 0.5;
        for _ in 0..precision {
            loop {
                for tree in &mut candidates {
                    tree.center_y -= step;
                }

                if !config.check_collision_with_trees(&candidates) {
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
