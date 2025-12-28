use super::Neighborhood;
use crate::prelude::Configuration;
use rand::rngs::StdRng;
use rand::Rng;

#[derive(Copy, Clone)]
pub struct Rotate {
    pub max_angle_change: f64,
}

impl Neighborhood for Rotate {
    fn get_neighbor(&mut self, config: &Configuration, rng: &mut StdRng) -> Configuration {
        let mut new_config = config.clone();
        if new_config.forest.is_empty() { return new_config; }

        let idx = rng.random_range(0..new_config.forest.len());
        let tree = new_config.forest[idx].clone();
        
        // Try small rotations
        for _ in 0..10 {
            let angle_delta = rng.random_range(-self.max_angle_change..self.max_angle_change);
            let new_angle = (tree.angle + angle_delta) % 360.0;
            
            new_config.update_tree(idx, tree.center_x, tree.center_y, new_angle);
            
            if new_config.check() {
                return new_config;
            } else {
                // Revert
                new_config.update_tree(idx, tree.center_x, tree.center_y, tree.angle);
            }
        }
        
        new_config
    }
    fn name(&self) -> String {
        String::from("Rotate")
    }
}
