use super::Initializer;
use crate::prelude::{Configuration, ChristmasTree};
use rand::Rng;
use geo::{BoundingRect, Intersects};

#[derive(Clone)]
pub struct GreedyInitializer;

impl Initializer for GreedyInitializer {
    fn initialize(&self, n: usize) -> Configuration {
        let mut rng = rand::rng();
        let mut forest = Vec::with_capacity(n);

        // Place first tree at 0,0
        if n > 0 {
            forest.push(ChristmasTree::new(0.0, 0.0, 0.0));
        }

        for _ in 1..n {
            let mut best_tree = None;
            let mut min_added_area = f64::INFINITY;
            
            // Current bounds to guide sampling
            let (min_x, max_x, min_y, max_y) = get_bounds(&forest);
            let width = max_x - min_x;
            let height = max_y - min_y;
            let center_x = (min_x + max_x) / 2.0;
            let center_y = (min_y + max_y) / 2.0;
            let side = width.max(height).max(1.0);

            // Try k attempts
            let k = 50; 
            for _ in 0..k {
                // Sample around the center
                let range = side * 0.8; 
                let x = center_x + rng.random_range(-range..range);
                let y = center_y + rng.random_range(-range..range);
                let angle = rng.random_range(0.0..360.0);
                
                let new_tree = ChristmasTree::new(x, y, angle);
                let new_poly = new_tree.get_polygon();
                
                // Check collisions
                let mut collision = false;
                for existing in &forest {
                    if new_poly.intersects(&existing.get_polygon()) {
                        collision = true;
                        break;
                    }
                }
                
                if !collision {
                    // Calculate new area
                    let mut temp_forest = forest.clone();
                    temp_forest.push(new_tree.clone());
                    let area = fast_bbox_area(&temp_forest);
                    
                    if area < min_added_area {
                        min_added_area = area;
                        best_tree = Some(new_tree);
                    }
                }
            }
            
            if let Some(tree) = best_tree {
                forest.push(tree);
            } else {
                // Fallback: place far away
                let mut found = false;
                let mut radius = side;
                while !found {
                    let x = center_x + rng.random_range(-radius..radius);
                    let y = center_y + rng.random_range(-radius..radius);
                    let angle = rng.random_range(0.0..360.0);
                    let new_tree = ChristmasTree::new(x, y, angle);
                    let new_poly = new_tree.get_polygon();
                     let mut collision = false;
                    for existing in &forest {
                        if new_poly.intersects(&existing.get_polygon()) {
                            collision = true;
                            break;
                        }
                    }
                    if !collision {
                        forest.push(new_tree);
                        found = true;
                    }
                    radius *= 1.5;
                }
            }
        }
        
        Configuration::new(forest, n)
    }
}

fn get_bounds(forest: &[ChristmasTree]) -> (f64, f64, f64, f64) {
    if forest.is_empty() { return (0.0, 0.0, 0.0, 0.0); }
    let mut min_x = f64::INFINITY;
    let mut max_x = f64::NEG_INFINITY;
    let mut min_y = f64::INFINITY;
    let mut max_y = f64::NEG_INFINITY;

    for tree in forest {
        let poly = tree.get_polygon();
        let rect = poly.bounding_rect().expect("Polygon should have a bounding rect");
        if rect.min().x < min_x { min_x = rect.min().x; }
        if rect.max().x > max_x { max_x = rect.max().x; }
        if rect.min().y < min_y { min_y = rect.min().y; }
        if rect.max().y > max_y { max_y = rect.max().y; }
    }
    (min_x, max_x, min_y, max_y)
}

fn fast_bbox_area(forest: &[ChristmasTree]) -> f64 {
    let (min_x, max_x, min_y, max_y) = get_bounds(forest);
    let w = max_x - min_x;
    let h = max_y - min_y;
    let side = w.max(h);
    side * side
}
