// This module take a regulare configuration with two trees and paves a rectangle with them
use crate::prelude::{ChristmasTree, Configuration, TREE_RADIUS};

pub const PRECISION: usize = 10;

#[derive(Clone, Copy, Debug)]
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
    pub fn next(&self) -> Border {
        match self {
            Border::Left => Border::Top,
            Border::Top => Border::Right,
            Border::Right => Border::Bottom,
            Border::Bottom => Border::Left,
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
    /// * `tree_angles` - The angles for the two trees (angle1, angle2)
    /// * `dy` - The vertical displacement between the two trees
    /// * `precision` - The power of 10 to use for the precision of the displacement
    ///
    /// # Returns
    ///
    /// * `config` - The configuration containing the two trees
    pub fn create_initial_pattern_config(tree_angles: (f64, f64), dy: f64, precision: usize) -> Configuration {
        // Create the first tree at origin with the first angle
        let tree1 = ChristmasTree::new(0.0, 0.0, tree_angles.0);
        let mut config = Configuration::new(vec![tree1]);
        
        // Create the second tree with the second angle
        // Initial placement: far enough to avoid collision
        let initial_x = TREE_RADIUS * 3.0;
        let mut tree2 = ChristmasTree::new(initial_x, dy, tree_angles.1);
        
        // Squeeze logic: progressively move tree2 closer to tree1
        let mut step = 0.5;
        for _ in 0..precision {
            loop {
                tree2.center_x -= step;
                
                if !config.has_collision_with_trees(&[tree2]) && tree2.center_x > 0.0 {
                    // Continue moving closer
                } else {
                    // Collision detected, move back
                    tree2.center_x += step;
                    break;
                }
            }
            step /= 10.0;
        }

        config.add_tree(tree2);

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

    pub fn find_best_split_grid_layout(
        nb_patterns: usize,
        config_width: f64,
        config_height: f64,
        pattern_config: &Configuration,
        border: Border,
    ) -> (usize, usize) {
        
        match border {
            Border::Top | Border::Bottom => {
                // Stack patterns horizontally until we exceed config_width
                // For n patterns: total_width = pattern_width + dx * (n-1)
                let dx = Self::squeeze(pattern_config, pattern_config, true, false, PRECISION);
                let (pattern_min_x, _pattern_min_y, pattern_max_x, _pattern_max_y) = pattern_config.bounding_box();
                let pattern_width = pattern_max_x - pattern_min_x;
                
                // Solve: pattern_width + dx * (n-1) <= config_width
                // dx * (n-1) <= config_width - pattern_width
                // n-1 <= (config_width - pattern_width) / dx
                // n <= (config_width - pattern_width) / dx + 1
                
                let max_cols = if dx > 0.0 {
                     ((config_width - pattern_width) / dx).floor() as usize + 1
                } else {
                    (config_width / pattern_width).floor() as usize // Fallback if dx ~ 0 (stacking on top?)
                };
                
                let max_cols = max_cols.min(nb_patterns).max(1);
                let nb_rows = (nb_patterns + max_cols - 1) / max_cols; // ceil division
                
                (max_cols, nb_rows)
            }
            Border::Left | Border::Right => {
                // Stack patterns vertically until we exceed config_height
                // For n patterns: total_height = pattern_height + dy * (n-1)
                let dy = Self::squeeze(pattern_config, pattern_config, false, false, PRECISION);
                let (_pattern_min_x, pattern_min_y, _pattern_max_x, pattern_max_y) = pattern_config.bounding_box();
                let pattern_height = pattern_max_y - pattern_min_y;
                
                // Solve: pattern_height + dy * (n-1) <= config_height
                // n <= (config_height - pattern_height) / dy + 1
                
                let max_rows = if dy > 0.0 {
                    ((config_height - pattern_height) / dy).floor() as usize + 1
                } else {
                     (config_height / pattern_height).floor() as usize
                };
                
                let max_rows = max_rows.min(nb_patterns).max(1);
                let nb_cols = (nb_patterns + max_rows - 1) / max_rows; // ceil division
                
                (nb_cols, max_rows)
            }
        }
    }


    fn complete_split(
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
                self.complete_split_impl(
                    nb_cols, nb_rows, pattern_config, config, precision,
                    true,   // build_horizontal (row)
                    true,   // align_x
                    false,  // squeeze_y_positive (move up)
                    false,  // internal_y_positive
                );
            }
            Border::Top => {
                self.complete_split_impl(
                    nb_cols, nb_rows, pattern_config, config, precision,
                    true,   // build_horizontal (row)
                    true,   // align_x
                    true,   // squeeze_y_positive (move down)
                    true,   // internal_y_positive
                );
            }
            Border::Right => {
                self.complete_split_impl(
                    nb_cols, nb_rows, pattern_config, config, precision,
                    false,  // build_horizontal (column)
                    false,  // align_x (align_y instead)
                    false,  // squeeze_x_positive (move left)
                    false,  // internal_x_positive
                );
            }
            Border::Left => {
                self.complete_split_impl(
                    nb_cols, nb_rows, pattern_config, config, precision,
                    false,  // build_horizontal (column)
                    false,  // align_x (align_y instead)
                    true,   // squeeze_x_positive (move right)
                    true,   // internal_x_positive
                );
            }
        }
        
        config.rebuild_rtree();
    }

    fn complete_split_impl(
        &mut self,
        nb_cols: usize,
        nb_rows: usize,
        pattern_config: &Configuration,
        config: &mut Configuration,
        precision: usize,
        build_horizontal: bool,
        align_x: bool,
        squeeze_positive: bool,
        internal_positive: bool,
    ) {
        // Build row or column
        if build_horizontal {
            let inter_pattern_dx = Self::squeeze(pattern_config, pattern_config, true, false, precision);
            Self::build_row(nb_cols, inter_pattern_dx, pattern_config, &mut self.pool.tree_buffer);
        } else {
            let inter_pattern_dy = Self::squeeze(pattern_config, pattern_config, false, false, precision);
            Self::build_column(nb_rows, inter_pattern_dy, pattern_config, &mut self.pool.tree_buffer);
        }
        
        let line_config = Configuration::new(self.pool.tree_buffer.clone());

        // Align along the perpendicular axis
        let (offset_x, offset_y) = if align_x {
            let (base_min_x, _base_min_y, _base_max_x, _base_max_y) = config.bounding_box();
            let (line_min_x, _line_min_y, _line_max_x, _line_max_y) = line_config.bounding_box();
            (base_min_x - line_min_x, 0.0)
        } else {
            let (_base_min_x, base_min_y, _base_max_x, _base_max_y) = config.bounding_box();
            let (_line_min_x, line_min_y, _line_max_x, _line_max_y) = line_config.bounding_box();
            (0.0, base_min_y - line_min_y)
        };

        // Squeeze along the main axis
        let squeeze_axis_x = !build_horizontal;
        let config_offset = Self::squeeze(config, &line_config, squeeze_axis_x, squeeze_positive, precision);
        
        // Calculate internal spacing
        let internal_spacing = Self::squeeze(&line_config, &line_config, squeeze_axis_x, internal_positive, precision);
        
        // Stack lines
        let iterations = if build_horizontal { nb_rows } else { nb_cols };

        for i in 0..iterations {

            if config.forest.len() >= self.nb_trees {
                break;
            }

            for tree in self.pool.tree_buffer.iter() {
                let mut new_tree = tree.clone();
                if build_horizontal {
                    // Horizontal build: stack vertically
                    new_tree.center_x += offset_x;
                    new_tree.center_y += config_offset + internal_spacing * i as f64;
                } else {
                    // Vertical build: stack horizontally
                    new_tree.center_x += config_offset + internal_spacing * i as f64;
                    new_tree.center_y += offset_y;
                }
                config.forest.push(new_tree);
            }
        }
    }

    
    pub fn pave_optimal_split(
        &mut self, nb_patterns_to_add: usize, pattern_config: &Configuration, config: &mut Configuration, border: Border
    )  {
        let (config_width, config_height) 
            = config.bounding_box_dimensions();

        // Choose the orientation that gives the best fitting rectangle
        let (best_cols, best_rows) = Self::find_best_split_grid_layout(
            nb_patterns_to_add,
            config_width,
            config_height,
            pattern_config,
            border,
        );

        self.pool.config_buffer.clear();
        self.pool.tree_buffer.clear();
        

        self.complete_split(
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
        
        let (width, height) = self.pool.config_buffer.bounding_box_dimensions();

        let pattern_width = width / PRECISION as f64;
        let pattern_height = height / PRECISION as f64;
        (pattern_width, pattern_height)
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

        row_config.clear();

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
    /// * `base_config` - The base configuration (stationary)
    /// * `moving_config` - The moving configuration to squeeze against the base
    /// * `axis_x` - true for X-axis, false for Y-axis
    /// * `direction` - true to move towards +Inf (Right/Up), false to move towards -Inf (Left/Down)
    /// * `precision` - The power of 10 to use for the precision of the displacement
    /// # Returns
    /// * `f64` - The computed displacement
    /// 
    fn squeeze(
        base_config: &Configuration,
        moving_config: &Configuration,
        axis_x: bool, // true: X, false: Y
        positive_direction: bool, // true: Move towards +Inf (Right/Up), false: Move towards -Inf (Left/Down)
        precision: usize
    ) -> f64 {
        let (base_min_x, base_min_y, base_max_x, base_max_y) = base_config.bounding_box();
        let (mov_min_x, mov_min_y, mov_max_x, mov_max_y) = moving_config.bounding_box();

        let margin = TREE_RADIUS * 3.0;
        
        let mut shift = if axis_x {
            if positive_direction { // Move Right (Approach from Left)
                // Start Left: base_min - mov_max - margin
                base_min_x - mov_max_x - margin
            } else { // Move Left (Approach from Right)
                // Start Right: base_max - mov_min + margin
                base_max_x - mov_min_x + margin
            }
        } else {
             if positive_direction { // Move Up (Approach from Bottom)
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
                let move_by = if positive_direction { step } else { -step };
                
                for tree in &mut candidates {
                    if axis_x { tree.center_x += move_by; } else { tree.center_y += move_by; }
                }

                // If collision, back off and break
                if base_config.has_collision_with_trees(&candidates) {
                    let back_off = if positive_direction { -step } else { step };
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
                     if !positive_direction && candidates[0].center_x + TREE_RADIUS * 2.0 < base_min_x { break; }
                     if positive_direction && candidates[0].center_x - TREE_RADIUS * 2.0 > base_max_x { break; }
                } else {
                     if !positive_direction && candidates[0].center_y + TREE_RADIUS * 2.0 < base_min_y { break; }
                     if positive_direction && candidates[0].center_y - TREE_RADIUS * 2.0 > base_max_y { break; }
                }
            }
            step /= 10.0;
        }
        shift
    }
}
