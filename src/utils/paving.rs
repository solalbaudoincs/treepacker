//! Paving primitives: turn a two-tree configuration into full rectangular
//! paving layouts (lines, rectangles, optimally-shaped squares) and handle
//! splitting configurations along a chosen [`Border`].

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

pub struct Paving {
    pub nb_trees: usize,
    pub precision: usize,
}

impl Paving {
    pub fn new(nb_trees: usize, precision: usize) -> Self {
        Self {
            nb_trees,
            precision,
        }
    }

    /// Create an initial two-tree `Configuration` and place the second tree relative to the first.
    ///
    /// This function returns a newly allocated `Configuration` containing two `ChristmasTree`
    /// objects. The first tree is placed at (0.0, 0.0) with `tree_angles.0`. The second tree is
    /// initially placed at a safe X offset and near `dy` vertically, then progressively moved
    /// closer using a decimal refinement controlled by `precision` until it just avoids
    /// collisions with the first. Inputs are not modified in-place.
    ///
    /// # Arguments
    /// - `tree_angles`: angles for the two trees (angle1, angle2)
    /// - `dy`: vertical offset for the second tree
    /// - `precision`: number of refinement steps (power-of-10 precision)
    ///
    /// # Returns
    /// - `Configuration` containing the two positioned trees
    pub fn create_initial_pattern_config(
        tree_angles: (f64, f64),
        dy: f64,
        precision: usize,
    ) -> Configuration {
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

    /// Merge multiple configurations into one by aligning and squeezing them horizontally on the right.
    pub fn merge_configurations(
        &mut self,
        configs_to_merge: &[Configuration],
        config: &mut Configuration,
    ) {
        // Add the first configuration directly
        let first_config = &configs_to_merge[0];

        let dx = Self::squeeze(config, first_config, true, false, PRECISION);
        let (_, min_y1, _, _) = config.bounding_box();
        let (_, min_y2, _, _) = first_config.bounding_box();
        let dy = min_y2 - min_y1;

        for tree in first_config.forest.iter() {
            let mut new_tree = *tree;
            new_tree.center_x += dx;
            new_tree.center_y += dy;
            config.forest.push(new_tree);
        }

        for i in 0..configs_to_merge.len() - 1 {
            let dx = Self::squeeze(
                &configs_to_merge[i],
                &configs_to_merge[i + 1],
                true,
                false,
                PRECISION,
            );
            let (_, min_y1, _, _) = configs_to_merge[i].bounding_box();
            let (_, min_y2, _, _) = config.bounding_box();
            let dy = min_y2 - min_y1;

            for tree in configs_to_merge[i + 1].forest.iter() {
                let mut new_tree = *tree;
                new_tree.center_x += dx;
                new_tree.center_y += dy;
                config.forest.push(new_tree);
            }
        }
        config.rebuild_rtree();
    }

    /// Build a horizontal line of repeated `pattern_config` elements and write into `config`.
    ///
    /// The destination `config` is modified in-place (trees are appended/overwritten depending on its prior state).
    ///  This method uses the provided `tree_buffer` to compute
    /// pattern spacing and delegates to `get_rectangle` for the actual placement.
    ///
    /// # Arguments
    /// - `pattern_config`: two-tree pattern to repeat
    /// - `config`: destination `Configuration` modified in-place
    /// - `tree_buffer`: scratch buffer for tree manipulation
    pub fn pave_line(
        &mut self,
        pattern_config: &Configuration,
        config: &mut Configuration,
        tree_buffer: &mut Vec<ChristmasTree>,
    ) {
        self.get_rectangle(
            1,
            self.nb_trees / 2,
            pattern_config,
            tree_buffer,
            config,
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
                let (pattern_min_x, _pattern_min_y, pattern_max_x, _pattern_max_y) =
                    pattern_config.bounding_box();
                let pattern_width = pattern_max_x - pattern_min_x;

                let max_cols = if dx > 0.0 {
                    ((config_width - pattern_width) / dx).floor() as usize + 1
                } else {
                    (config_width / pattern_width).floor() as usize // Fallback if dx ~ 0 (stacking on top?)
                };

                let max_cols = max_cols.min(nb_patterns).max(1);
                let nb_rows = nb_patterns.div_ceil(max_cols); // ceil division

                (max_cols, nb_rows)
            }
            Border::Left | Border::Right => {
                // Stack patterns vertically until we exceed config_height
                // For n patterns: total_height = pattern_height + dy * (n-1)
                let dy = Self::squeeze(pattern_config, pattern_config, false, false, PRECISION);
                let (_pattern_min_x, pattern_min_y, _pattern_max_x, pattern_max_y) =
                    pattern_config.bounding_box();
                let pattern_height = pattern_max_y - pattern_min_y;

                let max_rows = if dy > 0.0 {
                    ((config_height - pattern_height) / dy).floor() as usize + 1
                } else {
                    (config_height / pattern_height).floor() as usize
                };

                let max_rows = max_rows.min(nb_patterns).max(1);
                let nb_cols = nb_patterns.div_ceil(max_rows); // ceil division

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
        tree_buffer: &mut Vec<ChristmasTree>,
    ) {
        tree_buffer.clear();

        match border {
            Border::Bottom => {
                self.complete_split_impl(
                    nb_cols,
                    nb_rows,
                    pattern_config,
                    config,
                    precision,
                    true,  // build_horizontal (row)
                    true,  // align_x
                    false, // squeeze_y_positive (move up)
                    false, // internal_y_positive
                    tree_buffer,
                );
            }
            Border::Top => {
                self.complete_split_impl(
                    nb_cols,
                    nb_rows,
                    pattern_config,
                    config,
                    precision,
                    true, // build_horizontal (row)
                    true, // align_x
                    true, // squeeze_y_positive (move down)
                    true, // internal_y_positive
                    tree_buffer,
                );
            }
            Border::Right => {
                self.complete_split_impl(
                    nb_cols,
                    nb_rows,
                    pattern_config,
                    config,
                    precision,
                    false, // build_horizontal (column)
                    false, // align_x (align_y instead)
                    false, // squeeze_x_positive (move left)
                    false, // internal_x_positive
                    tree_buffer,
                );
            }
            Border::Left => {
                self.complete_split_impl(
                    nb_cols,
                    nb_rows,
                    pattern_config,
                    config,
                    precision,
                    false, // build_horizontal (column)
                    false, // align_x (align_y instead)
                    true,  // squeeze_x_positive (move right)
                    true,  // internal_x_positive
                    tree_buffer,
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
        row_buf: &mut Vec<ChristmasTree>,
    ) {
        // Build row or column
        if build_horizontal {
            let inter_pattern_dx =
                Self::squeeze(pattern_config, pattern_config, true, false, precision);
            Self::build_row(nb_cols, inter_pattern_dx, pattern_config, row_buf);
        } else {
            let inter_pattern_dy =
                Self::squeeze(pattern_config, pattern_config, false, false, precision);
            Self::build_column(nb_rows, inter_pattern_dy, pattern_config, row_buf);
        }

        let line_config = Configuration::new(row_buf.clone());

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
        let config_offset = Self::squeeze(
            config,
            &line_config,
            squeeze_axis_x,
            squeeze_positive,
            precision,
        );

        // Calculate internal spacing
        let internal_spacing = Self::squeeze(
            &line_config,
            &line_config,
            squeeze_axis_x,
            internal_positive,
            precision,
        );

        // Stack lines
        let iterations = if build_horizontal { nb_rows } else { nb_cols };

        for i in 0..iterations {
            if config.forest.len() >= self.nb_trees {
                break;
            }

            for tree in row_buf.iter() {
                if config.forest.len() >= self.nb_trees {
                    break;
                }
                let mut new_tree = *tree;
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

            if config.forest.len() >= self.nb_trees {
                break;
            }
        }
    }

    pub fn pave_optimal_split(
        &mut self,
        nb_patterns_to_add: usize,
        pattern_config: &Configuration,
        config: &mut Configuration,
        border: Border,
        tree_buffer: &mut Vec<ChristmasTree>,
    ) {
        let (config_width, config_height) = config.bounding_box_dimensions();

        // Choose the orientation that gives the best fitting rectangle
        let (best_cols, best_rows) = Self::find_best_split_grid_layout(
            nb_patterns_to_add,
            config_width,
            config_height,
            pattern_config,
            border,
        );

        self.complete_split(
            best_cols,
            best_rows,
            pattern_config,
            config,
            PRECISION,
            border,
            tree_buffer,
        );
    }

    /// Choose `cols` and `rows` to make a layout as close to square as possible.
    ///
    /// This routine scans candidate column counts and returns the `(cols, rows)` pair whose
    /// total width/height ratio is closest to 1.0. It is a pure function and does not modify
    /// any inputs.
    ///
    /// # Arguments
    /// - `nb_configs`: number of two-tree patterns to arrange
    /// - `config_width`: width of one pattern
    /// - `config_height`: height of one pattern
    ///
    /// # Returns
    /// - `(cols, rows)` chosen to approximate a square layout
    fn find_best_square_grid_layout(
        nb_configs: usize,
        config_width: f64,
        config_height: f64,
    ) -> (usize, usize) {
        let mut best_cols = 1;
        let mut best_rows = nb_configs;
        let mut best_ratio_diff = f64::INFINITY;

        // Try all divisors of nb_configs
        for cols in 1..=nb_configs {
            let rows = nb_configs / cols + (!nb_configs.is_multiple_of(cols) as usize); // +1 to account for remainder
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

    /// Create a near-square tiling of `pattern_config` and write the result into `config`.
    ///
    /// The method estimates the per-pattern dimensions, selects an approximately square grid
    /// for `self.nb_trees / 2` two-tree patterns, and fills `config` in-place.
    ///
    /// # Arguments
    /// - `pattern_config`: two-tree pattern to tile
    /// - `config`: destination `Configuration` modified in-place
    ///
    pub fn pave_optimal_square(
        &mut self,
        pattern_config: &Configuration,
        config: &mut Configuration,
        scratch_config: &mut Configuration,
        tree_buffer: &mut Vec<ChristmasTree>,
    ) {
        // Calculate the dimensions of the two-trees pattern
        let (two_tree_pattern_width, two_tree_pattern_height) =
            self.estimate_pattern_dimensions(pattern_config, scratch_config, tree_buffer);

        // We have nb_trees / 2 two-tree configurations to place
        let nb_two_tree_configs = self.nb_trees / 2;

        // Find the optimal grid layout (most square-like)
        let (best_cols, best_rows) = Self::find_best_square_grid_layout(
            nb_two_tree_configs,
            two_tree_pattern_width,
            two_tree_pattern_height,
        );

        // Build the configuration with the optimal layout
        self.pave_rectangle(best_cols, best_rows, pattern_config, config, tree_buffer);
    }

    /// Tile `pattern_config` into a rectangle of `nb_cols` by `nb_rows` patterns.
    ///
    /// `config` is cleared then filled in-place with the tiled trees. Spacing is
    /// computed via `squeeze` to avoid collisions between adjacent pattern copies.
    ///
    /// # Arguments
    /// - `nb_cols`: number of pattern columns
    /// - `nb_rows`: number of pattern rows
    /// - `pattern_config`: pattern to repeat
    /// - `config`: destination modified in-place
    ///
    pub fn pave_rectangle(
        &mut self,
        nb_cols: usize,
        nb_rows: usize,
        pattern_config: &Configuration,
        config: &mut Configuration,
        tree_buffer: &mut Vec<ChristmasTree>,
    ) {
        tree_buffer.clear();

        self.get_rectangle(
            nb_cols,
            nb_rows,
            pattern_config,
            tree_buffer,
            config,
            PRECISION,
        );
    }

    /// Estimate the per-pattern width and height by tiling a small grid and measuring it.
    ///
    /// This helper fills `config` by calling `pave_rectangle(PRECISION, PRECISION, ...)`
    /// and then returns the measured width/height divided by `PRECISION`. `config` is
    /// modified in-place during the estimation.
    ///
    /// # Returns
    /// - `(pattern_width, pattern_height)` estimated for a single two-tree pattern
    fn estimate_pattern_dimensions(
        &mut self,
        pattern_config: &Configuration,
        scratch_config: &mut Configuration,
        tree_buffer: &mut Vec<ChristmasTree>,
    ) -> (f64, f64) {
        self.pave_rectangle(
            PRECISION,
            PRECISION,
            pattern_config,
            scratch_config,
            tree_buffer,
        );

        let (width, height) = scratch_config.bounding_box_dimensions();
        let pattern_width = width / PRECISION as f64;
        let pattern_height = height / PRECISION as f64;
        (pattern_width, pattern_height)
    }

    /// Build a single row composed of `nb_cols` copies of `pattern_config`.
    ///
    /// `row_paving` is cleared and then filled with the row trees. Each copy of the pattern
    /// is shifted by `dx * i` in X for column index `i`. Caller-provided `row_paving` is
    /// modified in-place.
    ///
    /// # Arguments
    /// - `nb_cols`: number of pattern copies in the row
    /// - `dx`: horizontal offset between adjacent patterns
    /// - `pattern_config`: source two-tree pattern
    /// - `row_paving`: destination vector modified in-place
    fn build_row(
        nb_cols: usize,
        dx: f64,
        pattern_config: &Configuration,
        row_paving: &mut Vec<ChristmasTree>,
    ) {
        row_paving.clear();

        for i in 0..nb_cols {
            for tree in pattern_config.forest.clone() {
                let mut new_tree = tree;
                new_tree.center_x += dx * i as f64;
                row_paving.push(new_tree);
            }
        }
    }

    /// Build a single column composed of `nb_rows` copies of `pattern_config`.
    ///
    /// `col_config` is appended with shifted copies of the pattern; each copy is shifted by
    /// `dy * i` in Y for row index `i`. Caller-provided `col_config` is modified in-place.
    ///
    /// # Arguments
    /// - `nb_rows`: number of pattern copies in the column
    /// - `dy`: vertical offset between adjacent patterns
    /// - `pattern_config`: source two-tree pattern
    /// - `col_config`: destination vector modified in-place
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

    /// Tile a rectangle by repeating a precomputed row of trees and stacking rows.
    ///
    /// `row_paving` and `config` are cleared and filled in-place. The function computes the
    /// per-pattern horizontal spacing (`dx`) then creates the first row; it then computes the
    /// inter-row vertical spacing (`dy`) and appends subsequent rows. Spacing uses `precision`
    /// to refine distances so that adjacent patterns do not collide.
    ///
    /// # Arguments
    /// - `nb_cols`: number of pattern columns
    /// - `nb_rows`: number of pattern rows
    /// - `pattern_config`: source two-tree pattern
    /// - `row_paving`: working buffer modified in-place
    /// - `config`: destination `Configuration` modified in-place
    /// - `precision`: refinement steps for spacing computation
    fn get_rectangle(
        &self,
        nb_cols: usize,
        nb_rows: usize,
        pattern_config: &Configuration,
        row_paving: &mut Vec<ChristmasTree>,
        config: &mut Configuration,
        precision: usize,
    ) {
        row_paving.clear();
        config.clear();

        let dx = Self::squeeze(pattern_config, pattern_config, true, false, precision); // Right Squeeze
        Self::build_row(nb_cols, dx, pattern_config, row_paving);
        // Add the row to the configuration (guarded so we never exceed `self.nb_trees`)
        for tree in row_paving.iter() {
            if config.forest.len() >= self.nb_trees {
                break;
            }
            config.forest.push(*tree);
        }
        config.rebuild_rtree();

        // If we've already reached capacity, stop early
        if config.forest.len() >= self.nb_trees {
            return;
        }

        // We can stop here if only one row
        if nb_rows == 1 {
            return;
        }

        // At this point, config contains one row of trees we calculate dy to stack rows
        let dy = Self::squeeze(config, config, false, false, precision);

        // Now stack the rows, skipping the first row already added
        'rows: for i in 1..nb_rows {
            for tree in row_paving.iter() {
                if config.forest.len() >= self.nb_trees {
                    break 'rows;
                }
                let mut new_tree = *tree;
                new_tree.center_y += dy * i as f64;
                config.forest.push(new_tree);
            }
        }

        config.rebuild_rtree();
    }

    /// Compute the minimal translation to bring `moving_config` adjacent to `base_config`.
    ///
    /// This function makes a cloned copy of `moving_config` and translates that copy towards
    /// `base_config` along the selected axis until further movement would cause a collision.
    /// The movement direction is controlled by `positive_direction` and the final value is
    /// refined with `precision` decimal steps. The inputs themselves are not mutated; the
    /// function returns the computed translation (shift) that was applied to the copy.
    ///
    /// # Arguments
    /// - `base_config`: stationary configuration used as reference
    /// - `moving_config`: configuration that will be translated (a clone is tested)
    /// - `axis_x`: true => move along X axis, false => move along Y axis
    /// - `positive_direction`: true => move towards +Inf (right/up), false => towards -Inf (left/down)
    /// - `precision`: number of decimal refinement iterations
    ///
    /// # Returns
    /// - `f64`: translation (shift) applied to `moving_config` along the chosen axis
    fn squeeze(
        base_config: &Configuration,
        moving_config: &Configuration,
        axis_x: bool,             // true: X, false: Y
        positive_direction: bool, // true: Move towards +Inf (Right/Up), false: Move towards -Inf (Left/Down)
        precision: usize,
    ) -> f64 {
        let (base_min_x, base_min_y, base_max_x, base_max_y) = base_config.bounding_box();
        let (mov_min_x, mov_min_y, mov_max_x, mov_max_y) = moving_config.bounding_box();

        let margin = TREE_RADIUS * 3.0;

        let mut shift = if axis_x {
            if positive_direction {
                // Move Right (Approach from Left)
                // Start Left: base_min - mov_max - margin
                base_min_x - mov_max_x - margin
            } else {
                // Move Left (Approach from Right)
                // Start Right: base_max - mov_min + margin
                base_max_x - mov_min_x + margin
            }
        } else {
            if positive_direction {
                // Move Up (Approach from Bottom)
                // Start Bottom: base_min - mov_max - margin
                base_min_y - mov_max_y - margin
            } else {
                // Move Down (Approach from Top)
                // Start Top: base_max - mov_min + margin
                base_max_y - mov_min_y + margin
            }
        };

        let mut candidates = moving_config.forest.clone();
        // Apply initial shift
        for tree in &mut candidates {
            if axis_x {
                tree.center_x += shift;
            } else {
                tree.center_y += shift;
            }
        }

        let mut step = 0.5;
        for _ in 0..precision {
            loop {
                // Try moving in direction
                let move_by = if positive_direction { step } else { -step };

                for tree in &mut candidates {
                    if axis_x {
                        tree.center_x += move_by;
                    } else {
                        tree.center_y += move_by;
                    }
                }

                // If collision, back off and break
                if base_config.has_collision_with_trees(&candidates) {
                    let back_off = if positive_direction { -step } else { step };
                    for tree in &mut candidates {
                        if axis_x {
                            tree.center_x += back_off;
                        } else {
                            tree.center_y += back_off;
                        }
                    }
                    break;
                }

                // No collision, keep shift updated
                shift += move_by;

                // Safety break for disjoint configs
                // If we pass the object completely, stop?
                // For "Move Left": if max_x < base_min_x
                if axis_x {
                    if !positive_direction
                        && candidates[0].center_x + TREE_RADIUS * 2.0 < base_min_x
                    {
                        break;
                    }
                    if positive_direction && candidates[0].center_x - TREE_RADIUS * 2.0 > base_max_x
                    {
                        break;
                    }
                } else {
                    if !positive_direction
                        && candidates[0].center_y + TREE_RADIUS * 2.0 < base_min_y
                    {
                        break;
                    }
                    if positive_direction && candidates[0].center_y - TREE_RADIUS * 2.0 > base_max_y
                    {
                        break;
                    }
                }
            }
            step /= 10.0;
        }
        shift
    }
}
