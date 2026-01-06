// This module take a regulare configuration with two trees and paves a rectangle with them
use crate::prelude::{ChristmasTree, Configuration, TREE_RADIUS};

pub struct PavingPool {
    pub line_buffer: Vec<ChristmasTree>,
    pub config_buffer: Configuration,
}

impl PavingPool {
    pub fn new(nb_trees: usize) -> Self {
        Self {
            line_buffer: Vec::with_capacity(nb_trees),
            config_buffer: Configuration::pre_allocate(nb_trees),
        }
    }
}

pub struct Paving {
    pub two_trees_config: Configuration,
    pub nb_trees: usize,
    pub pool: PavingPool,
    pub precision: usize,
    pub pattern_dimensions_precision: Option<usize>,
}

impl Paving {
    pub fn new(
        two_trees_config: Configuration,
        nb_trees: usize,
        precision: usize,
        pattern_dimensions_precision: Option<usize>,
    ) -> Self {
        Self {
            two_trees_config,
            nb_trees,
            pool: PavingPool::new(nb_trees),
            precision,
            pattern_dimensions_precision,
        }
    }

    /// Creates an initial configuration with two trees positioned according to the given parameters
    ///
    /// # Arguments
    ///
    /// * `tree` - The first tree
    /// * `config_angle` - The angle to rotate the entire configuration
    /// * `dy` - The vertical displacement between the two trees
    /// * `precision` - The power of 10 to use for the precision of the displacement
    ///
    /// # Returns
    ///
    /// * `config` - The configuration containing the two trees
    pub fn create_initial_two_trees_config(tree: ChristmasTree, dy: f64, precision: usize) -> Configuration {
        let mut config = Configuration::new(vec![tree.clone()]);
        
        // Calculate optimal dx using squeeze logic
        
        // Create the second tree rotated 180 degrees
        let mut tree2 = tree.clone();
        
        // Initial placement: far enough to avoid collision
        let mut shift_x = tree.center_x + TREE_RADIUS * 3.0;
        tree2.center_x += shift_x;
        tree2.center_y += dy;
        tree2.angle += 180.0;
        
        // Squeeze logic: progressively move tree2 closer to tree1
        let mut step = 0.5;
        for _ in 0..precision {
            loop {
                tree2.center_x -= step;
                
                if !config.has_collision_with_trees(&[tree2]) && tree2.center_x > tree.center_x {
                    shift_x -= step;
                } else {
                    // Collision detected, move back
                    tree2.center_x += step;
                    break;
                }
            }
            step /= 10.0;
        }

        config.add_tree(tree2);

        println!("Initial two-trees configuration : {}, {}", config.forest[0], config.forest[1]);

        config
    }

    /// This method takes a configuration with two trees and returns a configuration
    /// with a line of trees paved from the two trees configuration forming a line
    pub fn pave_line(&mut self)  {

        self.pool.config_buffer.clear();
        self.pool.line_buffer.clear();
        
        Self::get_rectangle(
            1,
            self.nb_trees / 2,
            &self.two_trees_config,
            &mut self.pool.line_buffer,
            &mut self.pool.config_buffer,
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
    pub fn pave_optimal_square(&mut self) {
        // Calculate the dimensions of the two-trees pattern
        let (two_tree_pattern_width, two_tree_pattern_height) = self.estimate_pattern_dimensions();

        // We have nb_trees / 2 two-tree configurations to place
        let nb_two_tree_configs = self.nb_trees / 2;
        
        // Find the optimal grid layout (most square-like)
        let (best_cols, best_rows) = Self::find_best_grid_layout(
            nb_two_tree_configs,
            two_tree_pattern_width,
            two_tree_pattern_height,
        );
        
        // Build the configuration with the optimal layout
        self.pave_rectangle(best_cols, best_rows);
    }

    /// This method paves a rectangle exactly fitting the dimensions given
    /// with the maximum number of trees possible. Returns the number of trees placed,
    /// in order to keep track if we have already placed all trees.
    /// 
    /// # Arguments
    /// * `width` - The width of the rectangle
    /// * `height` - The height of the rectangle
    ///
    /// # Returns
    /// * `usize` - The number of trees placed in the rectangle
    pub fn pave_exact_rectangle(&mut self, width: f64, height: f64) -> usize {
        self.pool.config_buffer.clear();
        self.pool.line_buffer.clear();
        // Calculate how many two-tree configurations fit in the given dimensions

        let (approximated_two_tree_pattern_width, approximated_two_tree_pattern_height) =
            self.estimate_pattern_dimensions();

        let nb_cols = (width / approximated_two_tree_pattern_width).floor() as usize; // number of two-tree configs along width, we under
        let nb_rows = (height / approximated_two_tree_pattern_height).floor() as usize;

        Self::get_rectangle(
            nb_cols,
            nb_rows,
            &self.two_trees_config,
            &mut self.pool.line_buffer,
            &mut self.pool.config_buffer,
            self.precision,
        );

        self.pool.config_buffer.forest.len()
    }

    /// This method paves a rectangle with given number of columns and rows
    /// using the two-trees configuration
    /// 
    /// # Arguments
    /// * `nb_cols`
    /// * `nb_rows`
    ///
    pub fn pave_rectangle(&mut self, nb_cols: usize, nb_rows: usize) {
        self.pool.config_buffer.clear();
        self.pool.line_buffer.clear();
        
        Self::get_rectangle(
            nb_cols,
            nb_rows,
            &self.two_trees_config,
            &mut self.pool.line_buffer,
            &mut self.pool.config_buffer,
            self.precision,
        );
    }

    /// Estimates the dimensions of the pattern formed by the two-trees configuration
    /// when stacked 
    /// 
    /// # Returns
    ///* `(pattern_width, pattern_height)` - The estimated width and height of the pattern
    fn estimate_pattern_dimensions(&mut self) -> (f64, f64) {

        let pattern_precision = match self.pattern_dimensions_precision {
            Some(p) => p,
            None => panic!("Pattern dimensions precision must be specified to estimate pattern dimensions, try setting it when creating the Paving instance."),
        };

        self.pave_rectangle(pattern_precision, pattern_precision);
        
        let (pattern_width, pattern_height) = self.pool.config_buffer.bounding_box_dimensions();

        let two_tree_pattern_width = pattern_width / pattern_precision as f64;
        let two_tree_pattern_height = pattern_height / pattern_precision as f64;
        (two_tree_pattern_width, two_tree_pattern_height)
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
            let rows = nb_configs / cols + 1 * (nb_configs % cols != 0) as usize; // +1 to account for remainder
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
    /// Expects a clear configuration and row_config vector
    ///
    /// # Arguments
    ///
    /// * `nb_configs` - The number of two trees configurations in the line
    /// * `dx` - The horizontal displacement between two trees configurations
    /// * `two_trees_config` - The configuration of two trees
    /// * `row_config` - We also create a line of trees to use it latter
    fn build_row(
        nb_cols: usize,
        dx: f64,
        two_trees_config: &Configuration,
        row_config: &mut Vec<ChristmasTree>,
    ) {

        for i in 0..nb_cols {
            for tree in two_trees_config.forest.clone() {
                let mut new_tree = tree;
                new_tree.center_x += dx * i as f64;
                row_config.push(new_tree);
            }
        }
    }

    /// Modifies the configuration to contain a rectangle of trees from the line configuration
    /// Expects a configuration a clear configuration and a row_config vector
    /// 
    /// # Arguments
    /// * `nb_cols` - The number of columns to stack
    /// * `nb_rows` - The number of rows to stack
    /// * `two_trees_config` - The configuration of two trees
    /// * `row_config` - The line of trees to stack
    /// * `config` - The configuration to modify
    /// * `precision` - The power of 10 to use for the precision of the displacement
    ///
    fn get_rectangle(
        nb_cols: usize,
        nb_rows: usize,
        two_trees_config: &Configuration,
        row_config: &mut Vec<ChristmasTree>,
        config: &mut Configuration,
        precision: usize,
    ) {

        if !row_config.is_empty() || !config.forest.is_empty() {
            panic!("Error: row_config and config must be clear before building the rectangle.");
        }
        let dx = Self::_compute_dx(two_trees_config, precision);        
        Self::build_row(nb_cols, dx, two_trees_config, row_config);

        // Add the row to the configuration
        config.forest.extend_from_slice(&row_config[..]);
        config.rebuild_rtree();

        // At this point, config contains one row of trees
        let dy = Self::_compute_dy(config, precision);

        // Now stack the rows
        for i in 1..nb_rows {
            for tree in row_config.iter() {
                let mut new_tree = tree.clone();
                new_tree.center_y += dy * i as f64;
                config.forest.push(new_tree);
            }
        }

        config.rebuild_rtree();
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
    /// * `dx` - The displacement between origins of repeated configurations
    fn _compute_dx(config: &Configuration, precision: usize) -> f64 {
        let (pattern_min_x, _, pattern_max_x, _) = config.bounding_box();
        let pattern_width = pattern_max_x - pattern_min_x;

        let mut candidates = config.forest.clone();

        // Initial placement: Avoid touching trees
        // Start with pattern_width + some margin
        let mut spacing = pattern_width + TREE_RADIUS * 3.0;

        for tree in &mut candidates {
            tree.center_x += spacing;
        }

        // Squeeze logic
        let mut step = 0.5;
        for _ in 0..precision {
            loop {
                for tree in &mut candidates {
                    tree.center_x -= step;
                }
                if !config.has_collision_with_trees(&candidates) {
                    spacing -= step;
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
        spacing // small epsilon to avoid precision issues
    }

    /// Computes the displacement to place the configuration in a column
    ///
    /// # Arguments
    /// * `config`
    /// * `precision` - The power of 10 to use for the precision of the displacement
    /// 
    /// # Returns
    /// * `dy` - The displacement between origins of repeated configurations
    fn _compute_dy(config: &Configuration, precision: usize) -> f64 {
        let (_, pattern_min_y, _, pattern_max_y) = config.bounding_box();
        let pattern_height = pattern_max_y - pattern_min_y;

        let mut candidates = config.forest.clone();

        // Initial placement: Avoid touching trees
        // Start with pattern_height + some margin
        let mut spacing = pattern_height + TREE_RADIUS * 3.0;

        for tree in &mut candidates {
            tree.center_y += spacing;
        }


        // Squeeze logic
        let mut step = 0.5;
        for _ in 0..precision {
            loop {
                for tree in &mut candidates {
                    tree.center_y -= step;
                }

                if !config.has_collision_with_trees(&candidates) {
                    spacing -= step;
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

        spacing // small epsilon to avoid precision issues
    }
}
