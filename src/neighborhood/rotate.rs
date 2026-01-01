use super::Neighborhood;
use crate::prelude::Configuration;

use rand::Rng;
use rand::rngs::StdRng;

#[derive(Copy, Clone)]
pub struct RotateSingleTree {
    pub max_angle_change: f64,
    max_iterations: usize,
}

impl RotateSingleTree {
    pub fn new(max_angle_change: f64, max_iterations: usize) -> Self {
        Self {
            max_angle_change,
            max_iterations,
        }
    }
}

impl Neighborhood for RotateSingleTree {
    fn get_neighbor(&mut self, config: &mut Configuration, rng: &mut StdRng) {
        if config.forest.is_empty() {
            return;
        }

        let idx = rng.random_range(0..config.forest.len());
        let tree = config.forest[idx].clone();

        // Try small rotations
        for _ in 0..self.max_iterations {
            let angle_delta = rng.random_range(-self.max_angle_change..self.max_angle_change);
            let new_angle = (tree.angle + angle_delta) % 360.0;

            config.update_tree(idx, tree.center_x, tree.center_y, new_angle);

            let is_valid = config.check_from(idx);

            config.is_valid = Some(is_valid);

            if is_valid {
                // Accept the new composition
                break;
            } else {
                // Revert
                config.update_tree(idx, tree.center_x, tree.center_y, tree.angle);

                config.is_valid = Some(true);
            }
        }
    }
    fn name(&self) -> String {
        format!(
            "RotateSingleTree(max_angle_change: {}, max_iterations: {})",
            self.max_angle_change, self.max_iterations
        )
    }
}

#[derive(Copy, Clone)]
pub struct RotateAllTrees {
    pub max_angle_change: f64,
}

impl RotateAllTrees {
    pub fn new(max_angle_change: f64) -> Self {
        Self { max_angle_change }
    }
}

impl Neighborhood for RotateAllTrees {
    fn get_neighbor(&mut self, config: &mut Configuration, rng: &mut StdRng) {
        if config.forest.is_empty() {
            return;
        }

        let angle_delta = rng.random_range(-self.max_angle_change..self.max_angle_change);
        let angle_rad = angle_delta.to_radians();
        let cos_a = angle_rad.cos();
        let sin_a = angle_rad.sin();

        // Calculate centroid
        let mut sum_x = 0.0;
        let mut sum_y = 0.0;
        for tree in &config.forest {
            sum_x += tree.center_x;
            sum_y += tree.center_y;
        }
        let center_x = sum_x / config.forest.len() as f64;
        let center_y = sum_y / config.forest.len() as f64;

        for tree in &mut config.forest {
            let x = tree.center_x;
            let y = tree.center_y;

            // Translate to origin
            let dx = x - center_x;
            let dy = y - center_y;

            // Rotate
            let new_dx = dx * cos_a - dy * sin_a;
            let new_dy = dx * sin_a + dy * cos_a;

            // Translate back
            tree.center_x = new_dx + center_x;
            tree.center_y = new_dy + center_y;
            tree.angle = (tree.angle + angle_delta) % 360.0;
        }
        config.rebuild_rtree();
    }

    fn name(&self) -> String {
        format!(
            "RotateAllTrees(max_angle_change: {})",
            self.max_angle_change
        )
    }
}
