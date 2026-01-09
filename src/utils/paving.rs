// This module take a regulare configuration with two trees and paves a rectangle with them
use crate::prelude::{ChristmasTree, Configuration, TREE_RADIUS};

pub const PRECISION: usize = 10;

#[derive(Clone, Copy)]
pub enum Border {
    Left,
    Right,
    Top,
    Bottom,
}

impl Border {
    pub fn opposite(&self) -> Border {
        match self {
            Border::Left => Border::Right,
            Border::Right => Border::Left,
            Border::Top => Border::Bottom,
            Border::Bottom => Border::Top,
        }
    }
}

pub struct PavingPool {
    pub tree_buffer: Vec<ChristmasTree>,
    pub config_buffer: Configuration,
}

impl PavingPool {
    pub fn new(nb_trees: usize) -> Self {
        Self {
            tree_buffer: Vec::with_capacity(nb_trees),
            config_buffer: Configuration::pre_allocate(nb_trees),
        }
    }
}

pub struct Paving {
    pub nb_trees: usize,
    pub pool: PavingPool,
    pub precision: usize,
}

impl Paving {
    pub fn new(
        nb_trees: usize,
        precision: usize,
    ) -> Self {
        Self {
            nb_trees,
            pool: PavingPool::new(nb_trees),
            precision,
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
    pub fn create_initial_pattern_config(tree: ChristmasTree, dy: f64, precision: usize) -> Configuration {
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
    /// with a line of trees paved from the pattern configuration forming a line
    pub fn pave_line(&mut self, pattern_config: &Configuration)  {
        
        Self::get_rectangle(
            1,
            self.nb_trees / 2,
            pattern_config,
            &mut self.pool.tree_buffer,
            &mut self.pool.config_buffer,
            PRECISION,
        );
    }

    fn find_best_split_grid_layout(
        nb_patterns: usize,
        config_width: f64,
        config_height: f64,
        pattern_width: f64,
        pattern_height: f64,
        border: Border,
    ) -> (usize, usize) {
        
        let mut best_cols = 1;
        let mut best_rows = 1;
        let mut best_ratio_diff = f64::INFINITY;
        
        match border {
            Border::Top | Border::Bottom => {
                // Add patterns vertically (stack below), keep width constant
                // Try different row counts
                for rows in 1..=nb_patterns {
                    let cols = (nb_patterns + rows - 1) / rows; // ceil to fit all patterns
                    
                    let total_width = config_width;
                    let total_height = config_height + rows as f64 * pattern_height;
                    
                    let ratio = total_width / total_height;
                    let ratio_diff = (ratio - 1.0).abs();
                    
                    if ratio_diff < best_ratio_diff {
                        best_ratio_diff = ratio_diff;
                        best_cols = cols;
                        best_rows = rows;
                    }
                }
            }
            Border::Left | Border::Right => {
                // Add patterns horizontally (extend right), keep height constant
                // Try different column counts
                for cols in 1..=nb_patterns {
                    let rows = (nb_patterns + cols - 1) / cols; // ceil to fit all patterns
                    
                    let total_width = config_width + cols as f64 * pattern_width;
                    let total_height = config_height;
                    
                    let ratio = total_width / total_height;
                    let ratio_diff = (ratio - 1.0).abs();
                    
                    if ratio_diff < best_ratio_diff {
                        best_ratio_diff = ratio_diff;
                        best_cols = cols;
                        best_rows = rows;
                    }
                }
            }
        }
        
        (best_cols, best_rows)
    }

    fn complete_config(
        &mut self,
        nb_cols: usize,
        nb_rows: usize,
        pattern_config: &Configuration,
        config: &mut Configuration,
        precision: usize,
        border: Border,
    ) {
        self.pool.tree_buffer.clear();

        match border {
            Border::Bottom => {
                
                let dy = Self::_compute_dy(pattern_config, pattern_config, precision);
                Self::build_column(nb_rows, dy, pattern_config, &mut self.pool.tree_buffer);
                
                let col_config = Configuration::new(self.pool.tree_buffer.clone());
                let dx = Self::_compute_dx(config, &col_config, precision);
                
                // Calculate vertical offset to place below existing config
                let (_, _, _, config_max_y) = config.bounding_box();
                let (_, col_min_y, _, _) = col_config.bounding_box();
                let dy_offset = config_max_y - col_min_y + Self::_compute_dy(config, &col_config, precision);
                
                // Stack columns horizontally
                let dx_internal = Self::_compute_dx(&col_config, &col_config, precision);
                for i in 0..nb_cols {
                    for tree in self.pool.tree_buffer.iter() {
                        let mut new_tree = tree.clone();
                        new_tree.center_x += dx + dx_internal * i as f64;
                        new_tree.center_y += dy_offset;
                        config.forest.push(new_tree);
                    }
                }
            }
            Border::Top => {
                
                let dy = Self::_compute_dy(pattern_config, pattern_config, precision);
                Self::build_column(nb_rows, dy, pattern_config, &mut self.pool.tree_buffer);
                
                let col_config = Configuration::new(self.pool.tree_buffer.clone());
                let dx = Self::_compute_dx(config, &col_config, precision);
                
                // Calculate vertical offset to place above existing config
                let (_, config_min_y, _, _) = config.bounding_box();
                let (_, _, _, col_max_y) = col_config.bounding_box();
                let dy_offset = config_min_y - col_max_y - Self::_compute_dy(&col_config, config, precision);
                
                // Stack columns horizontally
                let dx_internal = Self::_compute_dx(&col_config, &col_config, precision);
                for i in 0..nb_cols {
                    for tree in self.pool.tree_buffer.iter() {
                        let mut new_tree = tree.clone();
                        new_tree.center_x += dx + dx_internal * i as f64;
                        new_tree.center_y += dy_offset;
                        config.forest.push(new_tree);
                    }
                }
            }
            Border::Right => {
                
                let dx = Self::_compute_dx(pattern_config, pattern_config, precision);
                Self::build_row(nb_cols, dx, pattern_config, &mut self.pool.tree_buffer);
                
                let row_config = Configuration::new(self.pool.tree_buffer.clone());
                let dy = Self::_compute_dy(config, &row_config, precision);
                
                // Calculate horizontal offset to place to the right of existing config
                let (_, _, config_max_x, _) = config.bounding_box();
                let (row_min_x, _, _, _) = row_config.bounding_box();
                let dx_offset = config_max_x - row_min_x + Self::_compute_dx(config, &row_config, precision);
                
                // Stack rows vertically
                let dy_internal = Self::_compute_dy(&row_config, &row_config, precision);
                for i in 0..nb_rows {
                    for tree in self.pool.tree_buffer.iter() {
                        let mut new_tree = tree.clone();
                        new_tree.center_x += dx_offset;
                        new_tree.center_y += dy + dy_internal * i as f64;
                        config.forest.push(new_tree);
                    }
                }
            }
            Border::Left => {
                
                let dx = Self::_compute_dx(pattern_config, pattern_config, precision);
                Self::build_row(nb_cols, dx, pattern_config, &mut self.pool.tree_buffer);
                
                let row_config = Configuration::new(self.pool.tree_buffer.clone());
                let dy = Self::_compute_dy(config, &row_config, precision);
                
                // Calculate horizontal offset to place to the left of existing config
                let (config_min_x, _, _, _) = config.bounding_box();
                let (_, _, row_max_x, _) = row_config.bounding_box();
                let dx_offset = config_min_x - row_max_x - Self::_compute_dx(&row_config, config, precision);
                
                // Stack rows vertically
                let dy_internal = Self::_compute_dy(&row_config, &row_config, precision);
                for i in 0..nb_rows {
                    for tree in self.pool.tree_buffer.iter() {
                        let mut new_tree = tree.clone();
                        new_tree.center_x += dx_offset;
                        new_tree.center_y += dy + dy_internal * i as f64;
                        config.forest.push(new_tree);
                    }
                }
            }
        }
        
        config.rebuild_rtree();
    }

    pub fn pave_optimal_split(
        &mut self, nb_patterns_to_add: usize, pattern_config: &Configuration, config: &mut Configuration, border: Border
    )  {
        let (config_width, config_height) 
            = config.bounding_box_dimensions();

        let (pattern_width, pattern_height) 
            = self.estimate_pattern_dimensions(pattern_config);

        // Choose the orientation that gives the best fitting rectangle
        let (best_cols, best_rows) = Self::find_best_split_grid_layout(
            nb_patterns_to_add,
            config_width,
            config_height,
            pattern_width,
            pattern_height,
            border,
        );

        self.pool.config_buffer.clear();
        self.pool.tree_buffer.clear();
        
        self.complete_config(
            best_cols,
            best_rows,
            pattern_config,
            config,
            PRECISION,
            border,
        );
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
    fn find_best_square_grid_layout(nb_configs: usize, config_width: f64, config_height: f64) -> (usize, usize) {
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


    /// This method takes a configuration with two trees and returns a vector of configurations
    /// with the two trees paving a rectangle
    ///
    /// # Arguments
    ///
    /// * `nb_trees` - The number of trees to pave a rectangle
    ///
    pub fn pave_optimal_square(&mut self, pattern_config: &Configuration) {
        // Calculate the dimensions of the two-trees pattern
        let (two_tree_pattern_width, two_tree_pattern_height) 
            = self.estimate_pattern_dimensions(pattern_config);

        // We have nb_trees / 2 two-tree configurations to place
        let nb_two_tree_configs = self.nb_trees / 2;
        
        // Find the optimal grid layout (most square-like)
        let (best_cols, best_rows) = Self::find_best_square_grid_layout(
            nb_two_tree_configs,
            two_tree_pattern_width,
            two_tree_pattern_height,
        );
        
        // Build the configuration with the optimal layout
        self.pave_rectangle(best_cols, best_rows, pattern_config);
    }

    /// This method paves a rectangle with given number of columns and rows
    /// using the two-trees configuration
    /// 
    /// # Arguments
    /// * `nb_cols`
    /// * `nb_rows`
    ///
    pub fn pave_rectangle(&mut self, nb_cols: usize, nb_rows: usize, pattern_config: &Configuration) {
        self.pool.config_buffer.clear();
        self.pool.tree_buffer.clear();
        
        Self::get_rectangle(
            nb_cols,
            nb_rows,
            pattern_config,
            &mut self.pool.tree_buffer,
            &mut self.pool.config_buffer,
            PRECISION,
        );
    }

    /// Estimates the dimensions of the pattern formed by the two-trees configuration
    /// when stacked 
    /// 
    /// # Returns
    ///* `(pattern_width, pattern_height)` - The estimated width and height of the pattern
    fn estimate_pattern_dimensions(&mut self, pattern_config: &Configuration) -> (f64, f64) {

        self.pave_rectangle(PRECISION, PRECISION, pattern_config);
        
        let (pattern_width, pattern_height) = self.pool.config_buffer.bounding_box_dimensions();

        let two_tree_pattern_width = pattern_width / PRECISION as f64;
        let two_tree_pattern_height = pattern_height / PRECISION as f64;
        (two_tree_pattern_width, two_tree_pattern_height)
    }
    
    /// Modifies the configuration to contain a line of trees from the configuration of two trees
    /// Expects a clear configuration and row_config vector
    ///
    /// # Arguments
    ///
    /// * `nb_configs` - The number of two trees configurations in the line
    /// * `dx` - The horizontal displacement between two trees configurations
    /// * `pattern_config` - The configuration of two trees
    /// * `row_config` - We also create a line of trees to use it latter
    fn build_row(
        nb_cols: usize,
        dx: f64,
        pattern_config: &Configuration,
        row_config: &mut Vec<ChristmasTree>,
    ) {

        for i in 0..nb_cols {
            for tree in pattern_config.forest.clone() {
                let mut new_tree = tree;
                new_tree.center_x += dx * i as f64;
                row_config.push(new_tree);
            }
        }
    }

    /// Modifies the configuration to contain a column of trees from the configuration of pattern
    ///
    /// # Arguments
    ///
    /// * `nb_rows` - The number of pattern configurations in the column
    /// * `dy` - The vertical displacement between pattern configurations
    /// * `pattern_config` - The configuration of the pattern
    /// * `col_config` - The column buffer to fill
    fn build_column(
        nb_rows: usize,
        dy: f64,
        pattern_config: &Configuration,
        col_config: &mut Vec<ChristmasTree>,
    ) {
        for i in 0..nb_rows {
            for tree in pattern_config.forest.clone() {
                let mut new_tree = tree;
                new_tree.center_y += dy * i as f64;
                col_config.push(new_tree);
            }
        }
    }

    /// Modifies the configuration to contain a rectangle of trees from the line configuration
    /// Expects a configuration a clear configuration and a row_config vector
    /// 
    /// # Arguments
    /// * `nb_cols` - The number of columns to stack
    /// * `nb_rows` - The number of rows to stack
    /// * `pattern_config` - The configuration of two trees
    /// * `row_config` - The line of trees to stack
    /// * `config` - The configuration to modify
    /// * `precision` - The power of 10 to use for the precision of the displacement
    ///
    fn get_rectangle(
        nb_cols: usize,
        nb_rows: usize,
        pattern_config: &Configuration,
        row_config: &mut Vec<ChristmasTree>,
        config: &mut Configuration,
        precision: usize,
    ) {
        row_config.clear();
        config.clear();

        let dx = Self::_compute_dx(pattern_config, pattern_config, precision);        
        Self::build_row(nb_cols, dx, pattern_config, row_config);

        // Add the row to the configuration
        config.forest.extend_from_slice(&row_config[..]);
        config.rebuild_rtree();

        // At this point, config contains one row of trees
        let dy = Self::_compute_dy(config, config, precision);

        // Now stack the rows, skipping the first row already added
        for i in 1..nb_rows {
            for tree in row_config.iter() {
                let mut new_tree = tree.clone();
                new_tree.center_y += dy * i as f64;
                config.forest.push(new_tree);
            }
        }

        config.rebuild_rtree();
    }

    /// Computes the horizontal displacement between two configurations
    ///
    /// # Arguments
    ///
    /// * `config1` - The first (existing) configuration
    /// * `config2` - The second configuration to place next to config1
    /// * `precision` - The power of 10 to use for the precision of the displacement
    ///
    /// # Returns
    ///
    /// * `dx` - The horizontal displacement to avoid collision
    fn _compute_dx(base_config: &Configuration, new_config: &Configuration, precision: usize) -> f64 {
        let (pattern_min_x, _, pattern_max_x, _) = new_config.bounding_box();
        let pattern_width = pattern_max_x - pattern_min_x;

        let mut candidates = new_config.forest.clone();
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
                if !base_config.has_collision_with_trees(&candidates) {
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
        spacing
    }

    /// Computes the vertical displacement between two configurations
    ///
    /// # Arguments
    /// * `config1` - The first (existing) configuration
    /// * `config2` - The second configuration to place below config1
    /// * `precision` - The power of 10 to use for the precision of the displacement
    /// 
    /// # Returns
    /// * `dy` - The vertical displacement to avoid collision
    fn _compute_dy(base_config: &Configuration, new_config: &Configuration, precision: usize) -> f64 {
        let (_, pattern_min_y, _, pattern_max_y) = new_config.bounding_box();
        let pattern_height = pattern_max_y - pattern_min_y;

        let mut candidates = new_config.forest.clone();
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

                if !base_config.has_collision_with_trees(&candidates) {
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

        spacing
    }
}
