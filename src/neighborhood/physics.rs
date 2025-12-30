use super::Neighborhood;
use crate::prelude::Configuration;
use coarse_prof::profile;
use geo::Intersects;
use rand::prelude::*;

/// A physics-based neighborhood that simulates physical interactions between trees.
/// It applies gravity, collision resolution, rotation, and jitter to find better configurations.
#[derive(Clone)]
pub struct Physics {
    /// Number of physics simulation steps per neighbor generation
    pub steps: usize,
    /// Gravity strength pulling trees towards origin
    pub gravity_strength: f64,
    /// Jitter intensity for random perturbations
    pub jitter_intensity: f64,
    /// Push distance when resolving collisions
    pub push_distance: f64,
    /// Whether to apply rotation
    pub apply_rotation: bool,
    /// Rotation angle in degrees
    pub rotation_angle: f64,
}

impl Default for Physics {
    fn default() -> Self {
        Self {
            steps: 10,
            gravity_strength: 0.1,
            jitter_intensity: 0.1,
            push_distance: 0.08,
            apply_rotation: true,
            rotation_angle: 90.0,
        }
    }
}

impl Physics {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_steps(mut self, steps: usize) -> Self {
        self.steps = steps;
        self
    }

    pub fn with_gravity(mut self, strength: f64) -> Self {
        self.gravity_strength = strength;
        self
    }

    pub fn with_jitter(mut self, intensity: f64) -> Self {
        self.jitter_intensity = intensity;
        self
    }

    pub fn with_push_distance(mut self, distance: f64) -> Self {
        self.push_distance = distance;
        self
    }

    pub fn with_rotation(mut self, apply: bool, angle: f64) -> Self {
        self.apply_rotation = apply;
        self.rotation_angle = angle;
        self
    }

    /// Calculate the bounding box side length
    fn calculate_side(&self, forest: &[crate::prelude::ChristmasTree]) -> f64 {
        let mut min_x = f64::MAX;
        let mut max_x = f64::MIN;
        let mut min_y = f64::MAX;
        let mut max_y = f64::MIN;

        for tree in forest {
            let poly = tree.get_polygon();
            for coord in poly.exterior().0.iter() {
                min_x = min_x.min(coord.x);
                max_x = max_x.max(coord.x);
                min_y = min_y.min(coord.y);
                max_y = max_y.max(coord.y);
            }
        }
        (max_x - min_x).max(max_y - min_y)
    }

    /// Apply gravity pull towards origin (0, 0)
    fn apply_gravity(&self, forest: &mut [crate::prelude::ChristmasTree]) {
        for tree in forest.iter_mut() {
            let dx = 0.0 - tree.center_x;
            let dy = 0.0 - tree.center_y;
            let dist = (dx * dx + dy * dy).sqrt().max(0.001);
            tree.center_x += (dx / dist) * self.gravity_strength;
            tree.center_y += (dy / dist) * self.gravity_strength;
        }
    }

    /// Apply gravitational collapse towards the center of the configuration
    fn apply_center_gravity(&self, forest: &mut [crate::prelude::ChristmasTree]) {
        let side = self.calculate_side(forest);
        let center = side / 2.0;

        for tree in forest.iter_mut() {
            let dx = center - tree.center_x;
            let dy = center - tree.center_y;
            let dist = (dx * dx + dy * dy).sqrt().max(0.001);
            tree.center_x += (dx / dist) * self.gravity_strength;
            tree.center_y += (dy / dist) * self.gravity_strength;
        }
    }

    /// Apply random jitter to all trees
    fn apply_jitter(
        &self,
        forest: &mut [crate::prelude::ChristmasTree],
        rng: &mut StdRng,
        intensity: f64,
    ) {
        for tree in forest.iter_mut() {
            tree.center_x += rng.random_range(-intensity..intensity);
            tree.center_y += rng.random_range(-intensity..intensity);
        }
    }

    /// Rotate the entire configuration around its center
    fn apply_rotation(&self, forest: &mut [crate::prelude::ChristmasTree]) {
        let side = self.calculate_side(forest);
        let center = side / 2.0;
        let rotation_rad = self.rotation_angle.to_radians();
        let cos_a = rotation_rad.cos();
        let sin_a = rotation_rad.sin();

        for tree in forest.iter_mut() {
            let dx = tree.center_x - center;
            let dy = tree.center_y - center;
            tree.center_x = center + (dx * cos_a - dy * sin_a);
            tree.center_y = center + (dx * sin_a + dy * cos_a);
            tree.angle = (tree.angle + self.rotation_angle) % 360.0;
        }
    }

    /// Resolve collisions by pushing intersecting trees apart
    fn resolve_collisions(&self, forest: &mut [crate::prelude::ChristmasTree]) -> bool {
        let n = forest.len();
        let mut polygons: Vec<_> = forest.iter().map(|t| t.get_polygon()).collect();
        let mut moved = false;

        for i in 0..n {
            for j in (i + 1)..n {
                let dx = forest[i].center_x - forest[j].center_x;
                let dy = forest[i].center_y - forest[j].center_y;
                let dist_sq = dx * dx + dy * dy;

                // Only check nearby trees (optimization)
                if dist_sq < 4.0 {
                    if polygons[i].intersects(&polygons[j]) {
                        let dist = dist_sq.sqrt().max(0.001);

                        // Push trees apart
                        forest[i].center_x += (dx / dist) * self.push_distance;
                        forest[i].center_y += (dy / dist) * self.push_distance;
                        forest[j].center_x -= (dx / dist) * self.push_distance;
                        forest[j].center_y -= (dy / dist) * self.push_distance;

                        // Update polygons for subsequent checks
                        polygons[i] = forest[i].get_polygon();
                        polygons[j] = forest[j].get_polygon();
                        moved = true;
                    }
                }
            }
        }
        moved
    }

    /// Clamp all trees to stay within a box
    fn clamp_to_box(&self, forest: &mut [crate::prelude::ChristmasTree], side: f64) {
        for tree in forest.iter_mut() {
            tree.center_x = tree.center_x.clamp(0.0, side);
            tree.center_y = tree.center_y.clamp(0.0, side);
        }
    }
}

impl Neighborhood for Physics {
    fn get_neighbor(&mut self, config: &Configuration, rng: &mut StdRng) -> Configuration {
        // Work with a mutable copy of the forest
        let mut forest = {
            profile!("Physics::clone");
            config.forest.clone()
        };
        let n = forest.len();

        if n == 0 {
            return config.clone();
        }

        let initial_side = self.calculate_side(&forest);
        let side = initial_side * 1.1;

        // Apply rotation if enabled
        if self.apply_rotation && rng.random_bool(0.3) {
            profile!("Physics::apply_rotation");
            self.apply_rotation(&mut forest);
        }

        // Physics simulation steps
        let mut intensity = self.jitter_intensity;
        for _step in 0..self.steps {
            // Apply gravity towards origin
            {
                profile!("Physics::apply_gravity");
                self.apply_gravity(&mut forest);
            }

            // Apply jitter
            {
                profile!("Physics::apply_jitter");
                self.apply_jitter(&mut forest, rng, intensity);
            }

            // Clamp to bounding box
            {
                profile!("Physics::clamp_to_box");
                self.clamp_to_box(&mut forest, side);
            }

            // Resolve collisions multiple times
            for _ in 0..3 {
                if !{
                    profile!("Physics::resolve_collisions");
                    self.resolve_collisions(&mut forest)
                } {
                    break;
                }
            }

            intensity *= 0.95;
        }

        // Center gravity collapse
        for _ in 0..5 {
            {
                profile!("Physics::apply_center_gravity");
                self.apply_center_gravity(&mut forest);
            }

            for _ in 0..2 {
                if !{
                    profile!("Physics::resolve_collisions");
                    self.resolve_collisions(&mut forest)
                } {
                    break;
                }
            }
        }

        // Final collision resolution pass
        for _ in 0..20 {
            if !{
                profile!("Physics::resolve_collisions");
                self.resolve_collisions(&mut forest)
            } {
                break;
            }
        }

        // Build the new configuration
        Configuration::new(forest, config.n)
    }
    fn name(&self) -> String {
        String::from("Physics")
    }
}
