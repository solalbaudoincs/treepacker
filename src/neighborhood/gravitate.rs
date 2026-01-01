use super::Neighborhood;
use crate::prelude::Configuration;

use rand::prelude::*;

#[derive(Clone)]
pub struct Gravitate {
    pub strength: f64,
}

impl Neighborhood for Gravitate {
    fn get_neighbor(&mut self, config: &mut Configuration, rng: &mut StdRng) {
        let idx = rng.random_range(0..config.forest.len());
        let tree = config.forest[idx].clone();

        // Vector towards origin
        let dx = 0.0 - tree.center_x;
        let dy = 0.0 - tree.center_y;
        let dist = (dx * dx + dy * dy).sqrt();

        if dist > 1e-6 {
            // Move a random amount towards the center, up to 'strength'
            let move_dist = rng.random_range(0.0..self.strength);
            let move_x = (dx / dist) * move_dist;
            let move_y = (dy / dist) * move_dist;

            config.update_tree(
                idx,
                tree.center_x + move_x,
                tree.center_y + move_y,
                tree.angle,
            );

            let is_valid = config.check_from(idx);

            config.is_valid = Some(is_valid);

            if !is_valid {
                // Revert
                config.update_tree(idx, tree.center_x, tree.center_y, tree.angle);
                config.is_valid = Some(true);
            }
        }
    }
    fn name(&self) -> String {
        format!("Gravitate(strength: {})", self.strength)
    }
}
