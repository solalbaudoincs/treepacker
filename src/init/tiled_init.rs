use super::Initializer;
use crate::prelude::{Configuration, ChristmasTree};
use geo::Intersects;

pub struct TiledInitializer;

impl Initializer for TiledInitializer {
    fn initialize(n: usize) -> Configuration {
        if n == 0 {
            return Configuration::new(vec![], 0);
        }

        let mut best_forest = vec![];
        let mut min_side = f64::INFINITY;

        let t1 = ChristmasTree::new(0.0, 0.0, 0.0);
        let poly1 = t1.get_polygon();

        // Try different vertical offsets for the inverted tree to find best interlocking
        for dy_off in (30..90).step_by(5).map(|i| i as f64 * 0.01) {
            let mut dx = 0.0;
            loop {
                let t2 = ChristmasTree::new(dx, dy_off, 180.0);
                if !poly1.intersects(&t2.get_polygon()) {
                    break;
                }
                dx += 0.005;
            }
            dx += 0.005; // safety

            let step_x = 2.0 * dx;
            
            // Try both regular and staggered grid
            for staggered in [false, true] {
                let mut step_y = 0.4;
                loop {
                    let row_shift = if staggered { dx } else { 0.0 };
                    
                    let t_up = ChristmasTree::new(row_shift, step_y, 0.0);
                    let t_inv = ChristmasTree::new(dx + row_shift, step_y + dy_off, 180.0);
                    
                    let t_curr_up = ChristmasTree::new(0.0, 0.0, 0.0);
                    let t_curr_inv = ChristmasTree::new(dx, dy_off, 180.0);
                    
                    let p_up = t_up.get_polygon();
                    let p_inv = t_inv.get_polygon();
                    let p_curr_up = t_curr_up.get_polygon();
                    let p_curr_inv = t_curr_inv.get_polygon();

                    if !p_up.intersects(&p_curr_up) && !p_up.intersects(&p_curr_inv) &&
                       !p_inv.intersects(&p_curr_up) && !p_inv.intersects(&p_curr_inv) {
                        break;
                    }
                    step_y += 0.005;
                }
                step_y += 0.005;

                let n_pairs = (n + 1) / 2;
                let rows = (n_pairs as f64 * step_x / step_y).sqrt().round() as usize;
                let rows = rows.max(1);
                let cols = (n_pairs as f64 / rows as f64).ceil() as usize;

                let mut current_forest = Vec::with_capacity(n);
                let mut count = 0;
                for r in 0..rows {
                    let row_shift = if staggered && r % 2 == 1 { dx } else { 0.0 };
                    for c in 0..cols {
                        if count >= n { break; }
                        current_forest.push(ChristmasTree::new(c as f64 * step_x + row_shift, r as f64 * step_y, 0.0));
                        count += 1;
                        if count >= n { break; }
                        current_forest.push(ChristmasTree::new(c as f64 * step_x + dx + row_shift, r as f64 * step_y + dy_off, 180.0));
                        count += 1;
                    }
                    if count >= n { break; }
                }

                let config = Configuration::new(current_forest.clone(), n);
                let (w, h) = config.bounding_box_dimensions();
                let side = w.max(h);
                if side < min_side {
                    min_side = side;
                    best_forest = current_forest;
                }
            }
        }

        Configuration::new(best_forest, n)
    }
}
