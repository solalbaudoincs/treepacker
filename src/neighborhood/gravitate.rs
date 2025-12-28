use super::Neighborhood;
use crate::prelude::Configuration;
use rand::prelude::*;


#[derive(Copy, Clone)]
pub struct Gravitate {
    pub strength: f64,
}

impl Neighborhood for Gravitate {
    fn get_neighbor(&mut self, config: &Configuration, rng: &mut StdRng) -> Configuration {
        let mut new_config = config.clone();
        let idx = rng.random_range(0..config.forest.len());
        let tree = &config.forest[idx];

        // Vector towards origin
        let dx = 0.0 - tree.center_x;
        let dy = 0.0 - tree.center_y;
        let dist = (dx * dx + dy * dy).sqrt();

        if dist > 1e-6 {
            // Move a random amount towards the center, up to 'strength'
            let move_dist = rng.random_range(0.0..self.strength);
            let move_x = (dx / dist) * move_dist;
            let move_y = (dy / dist) * move_dist;
            
            new_config.update_tree(idx, tree.center_x + move_x, tree.center_y + move_y, tree.angle);
            if !new_config.check() {
                // Revert
                new_config.update_tree(idx, tree.center_x, tree.center_y, tree.angle);
            } 
        }
        new_config
    }
    fn name(&self) -> String {
        String::from("Gravitate")
    }
}