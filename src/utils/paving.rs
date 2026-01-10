// This module take a regulare configuration with two trees and paves a rectangle with them
use crate::prelude::{ChristmasTree, Configuration, TREE_RADIUS};
use crate::log_info;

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

        log_info!("Initial two-trees configuration : {}, {}", config.forest[0], config.forest[1]);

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
                
                let dy = Self::squeeze(pattern_config, pattern_config, false, true, precision);
                Self::build_column(nb_rows, dy, pattern_config, &mut self.pool.tree_buffer);
                
                let col_config = Configuration::new(self.pool.tree_buffer.clone());
                // Align X: Squeeze from Right (Standard)
                let dx_offset = Self::squeeze(config, &col_config, true, false, precision);

                // Align Y: Squeeze from Bottom (Move Up)
                // Note: col_config is moved locally by dy_offset in Y-axis logic but
                // squeeze returns total shift from original pos.
                // However, squeeze logic applies shift to CLONE.
                // So result is absolute shift to apply to col_config.
                let dy_offset = Self::squeeze(config, &col_config, false, true, precision);
                
                // Stack columns horizontally
                // Internal dx: Squeeze col against col from Right
                let dx_internal = Self::squeeze(&col_config, &col_config, true, false, precision);
                
                for i in 0..nb_cols {
                    for tree in self.pool.tree_buffer.iter() {
                        let mut new_tree = tree.clone();
                        new_tree.center_x += dx_offset + dx_internal * i as f64;
                        new_tree.center_y += dy_offset;
                        config.forest.push(new_tree);
                    }
                }
            }
            Border::Top => {
                
                let dy = Self::squeeze(pattern_config, pattern_config, false, false, precision);
                Self::build_column(nb_rows, dy, pattern_config, &mut self.pool.tree_buffer);
                
                let col_config = Configuration::new(self.pool.tree_buffer.clone());
                let dx_offset = Self::squeeze(config, &col_config, true, false, precision); // Align X (Right Squeeze)
                let dy_offset = Self::squeeze(config, &col_config, false, false, precision); // Align Y (Top Squeeze / Move Down)
                
                let dx_internal = Self::squeeze(&col_config, &col_config, true, false, precision);

                for i in 0..nb_cols {
                    for tree in self.pool.tree_buffer.iter() {
                        let mut new_tree = tree.clone();
                        new_tree.center_x += dx_offset + dx_internal * i as f64;
                        new_tree.center_y += dy_offset;
                        config.forest.push(new_tree);
                    }
                }
            }
            Border::Right => {
                
                let dx = Self::squeeze(pattern_config, pattern_config, true, false, precision);
                Self::build_row(nb_cols, dx, pattern_config, &mut self.pool.tree_buffer);
                
                let row_config = Configuration::new(self.pool.tree_buffer.clone());
                let dy_offset = Self::squeeze(config, &row_config, false, false, precision); // Align Y (Top Squeeze / Move Down)
                let dx_offset = Self::squeeze(config, &row_config, true, false, precision); // Align X (Right Squeeze / Move Left)
                
                let dy_internal = Self::squeeze(&row_config, &row_config, false, false, precision);

                for i in 0..nb_rows {
                    for tree in self.pool.tree_buffer.iter() {
                        let mut new_tree = tree.clone();
                        new_tree.center_x += dx_offset;
                        new_tree.center_y += dy_offset + dy_internal * i as f64;
                        config.forest.push(new_tree);
                    }
                }
            }
            Border::Left => {
                
                let dx = Self::squeeze(pattern_config, pattern_config, true, true, precision);
                Self::build_row(nb_cols, dx, pattern_config, &mut self.pool.tree_buffer);
                
                let row_config = Configuration::new(self.pool.tree_buffer.clone());
                let dy_offset = Self::squeeze(config, &row_config, false, false, precision); // Align Y (Top Squeeze / Move Down)
                let dx_offset = Self::squeeze(config, &row_config, true, true, precision); // Align X (Left Squeeze / Move Right)
                
                let dy_internal = Self::squeeze(&row_config, &row_config, false, false, precision); // Stack Down

                for i in 0..nb_rows {
                    for tree in self.pool.tree_buffer.iter() {
                        let mut new_tree = tree.clone();
                        new_tree.center_x += dx_offset;
                        new_tree.center_y += dy_offset + dy_internal * i as f64;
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

        let dx = Self::squeeze(pattern_config, pattern_config, true, false, precision); // Right Squeeze
        Self::build_row(nb_cols, dx, pattern_config, row_config);

        // Add the row to the configuration
        config.forest.extend_from_slice(&row_config[..]);
        config.rebuild_rtree();

        // At this point, config contains one row of trees
        let dy = Self::squeeze(config, config, false, false, precision); // Top Squeeze (Stack Up or Down?) 
        // Original _compute_dy was Top Squeeze (Start+, Move-). Returned +spacing.
        // build_column/row used +spacing.
        // So Stacks Up/Right.
        // My squeeze returns +spacing for Right/Up squeezes (Wait, squeeze returns SIGNED shift).
        // Right Squeeze (Move Left/-) -> Starts at +100. Ends at +10. Returns +10.
        // So `dx` is +10. `build_row` adds dx*i. So stacks Right. Correct.
        // Top Squeeze (Move Down/-) -> Starts at +100. Ends at +10. Returns +10.
        // dy is +10. Stacks Up. Correct.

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
    fn squeeze(
        base_config: &Configuration,
        moving_config: &Configuration,
        axis_x: bool, // true: X, false: Y
        direction: bool, // true: Move towards +Inf (Right/Up), false: Move towards -Inf (Left/Down)
        precision: usize
    ) -> f64 {
        let (base_min_x, base_min_y, base_max_x, base_max_y) = base_config.bounding_box();
        let (mov_min_x, mov_min_y, mov_max_x, mov_max_y) = moving_config.bounding_box();

        let margin = TREE_RADIUS * 3.0;
        
        let mut shift = if axis_x {
            if direction { // Move Right (Approach from Left)
                // Start Left: base_min - mov_max - margin
                base_min_x - mov_max_x - margin
            } else { // Move Left (Approach from Right)
                // Start Right: base_max - mov_min + margin
                base_max_x - mov_min_x + margin
            }
        } else {
             if direction { // Move Up (Approach from Bottom)
                // Start Bottom: base_min - mov_max - margin
                base_min_y - mov_max_y - margin
             } else { // Move Down (Approach from Top)
                // Start Top: base_max - mov_min + margin
                base_max_y - mov_min_y + margin
             }
        };

        let mut candidates = moving_config.forest.clone();
        // Apply initial shift
        for tree in &mut candidates {
            if axis_x { tree.center_x += shift; } else { tree.center_y += shift; }
        }

        let mut step = 0.5;
        for _ in 0..precision {
            loop {
                // Try moving in direction
                let move_by = if direction { step } else { -step };
                
                for tree in &mut candidates {
                    if axis_x { tree.center_x += move_by; } else { tree.center_y += move_by; }
                }

                // If collision, back off and break
                if base_config.has_collision_with_trees(&candidates) {
                    let back_off = if direction { -step } else { step };
                    for tree in &mut candidates {
                        if axis_x { tree.center_x += back_off; } else { tree.center_y += back_off; }
                    }
                    break;
                }
                
                // No collision, keep shift updated
                shift += move_by;

                // Safety break for disjoint configs
                // If we pass the object completely, stop?
                // For "Move Left": if max_x < base_min_x
                if axis_x {
                     if !direction && candidates[0].center_x + TREE_RADIUS * 2.0 < base_min_x { break; }
                     if direction && candidates[0].center_x - TREE_RADIUS * 2.0 > base_max_x { break; }
                } else {
                     if !direction && candidates[0].center_y + TREE_RADIUS * 2.0 < base_min_y { break; }
                     if direction && candidates[0].center_y - TREE_RADIUS * 2.0 > base_max_y { break; }
                }
            }
            step /= 10.0;
        }
        shift
    }
}
