use super::Initializer;
use crate::prelude::{Configuration, ChristmasTree};
use geo::Intersects;

#[derive(Clone)]
pub struct SpiralInitializer;

impl Initializer for SpiralInitializer {
    fn initialize(&self, n: usize) -> Configuration {
        let mut forest = Vec::with_capacity(n);
        
        // Archimedean spiral: r = a + b * theta
        // We want to pack trees tightly.
        // Approximate spacing needed.
        let spacing = 0.8; // Rough diameter of a tree
        let b = spacing / (2.0 * std::f64::consts::PI);
        
        let mut theta = 0.0;
        let mut count = 0;
        
        // Center first tree
        if n > 0 {
            forest.push(ChristmasTree::new(0.0, 0.0, 0.0));
            count += 1;
            theta += 1.0; // Start spiral a bit out
        }

        while count < n {
            let r = b * theta;
            let x = r * theta.cos();
            let y = r * theta.sin();
            
            // Orient towards center? Or random? Or fixed?
            // Let's point them outwards for now, angle = theta (in degrees)
            let angle = theta.to_degrees();
            
            let new_tree = ChristmasTree::new(x, y, angle);
            let new_poly = new_tree.get_polygon();
            
            let mut collision = false;
            // Check collision with recent trees (optimization)
            // Checking all is safer
            for existing in &forest {
                if new_poly.intersects(&existing.get_polygon()) {
                    collision = true;
                    break;
                }
            }
            
            if !collision {
                forest.push(new_tree);
                count += 1;
            }
            
            // Increment theta. The further out we are, the smaller the angle increment needed to move 'spacing' distance.
            // Arc length ds = r * dtheta => dtheta = ds / r
            // We want ds approx spacing/2 for fine granularity
            let dtheta = (spacing * 0.1) / r.max(0.1);
            theta += dtheta;
        }
        
        Configuration::new(forest, n)
    }
}
