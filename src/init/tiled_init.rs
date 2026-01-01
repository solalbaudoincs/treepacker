use super::Initializer;
use crate::prelude::{Configuration, ChristmasTree};
use geo::Intersects;

#[derive(Clone)]
pub struct TiledInitializer {
    pub angle_step: i32,
    pub dy_step: i32,
    pub safety_margins: Vec<f64>,
}

impl TiledInitializer {
    pub fn new(angle_step: i32, dy_step: i32, safety_margins: Vec<f64>) -> Self {
        Self {
            angle_step,
            dy_step,
            safety_margins,
        }
    }
}

impl Initializer for TiledInitializer {
    fn initialize(&self, n: usize) -> Configuration {
        if n == 0 {
            return Configuration::new(vec![], 0);
        }

        let mut best_config: Option<Configuration> = None;
        let mut min_side = f64::INFINITY;

        let mut angle_configs = Vec::new();
        // Try every angle_step degrees for the base angle
        for a in (0..180).step_by(self.angle_step as usize) {
            let angle1 = a as f64;
            angle_configs.push((angle1, angle1 + 180.0));
        }

        for (angle1, angle2) in angle_configs {
            let t1 = ChristmasTree::new(0.0, 0.0, angle1);
            let poly1 = t1.get_polygon();

            // Try different vertical offsets for the second tree to find best interlocking
            for dy_off in (20..100).step_by(self.dy_step as usize).map(|i| i as f64 * 0.01) {
                let mut base_dx = 0.0;
                loop {
                    let t2 = ChristmasTree::new(base_dx, dy_off, angle2);
                    if !poly1.intersects(&t2.get_polygon()) {
                        break;
                    }
                    base_dx += 0.005;
                }

                // Try both regular and staggered grid
                for staggered in [false, true] {
                    let mut base_step_y = 0.2;
                    loop {
                        let row_shift = if staggered { base_dx } else { 0.0 };
                        
                        let t_up = ChristmasTree::new(row_shift, base_step_y, angle1);
                        let t_inv = ChristmasTree::new(base_dx + row_shift, base_step_y + dy_off, angle2);
                        
                        let t_curr_up = ChristmasTree::new(0.0, 0.0, angle1);
                        let t_curr_inv = ChristmasTree::new(base_dx, dy_off, angle2);
                        
                        let p_up = t_up.get_polygon();
                        let p_inv = t_inv.get_polygon();
                        let p_curr_up = t_curr_up.get_polygon();
                        let p_curr_inv = t_curr_inv.get_polygon();

                        if !p_up.intersects(&p_curr_up) && !p_up.intersects(&p_curr_inv) &&
                           !p_inv.intersects(&p_curr_up) && !p_inv.intersects(&p_curr_inv) {
                            break;
                        }
                        base_step_y += 0.005;
                    }

                    // Adaptive safety margin
                    for &safety in &self.safety_margins {
                        let dx = base_dx + safety;
                        let step_x = 2.0 * dx;
                        let step_y = base_step_y + safety;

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
                                current_forest.push(ChristmasTree::new(c as f64 * step_x + row_shift, r as f64 * step_y, angle1));
                                count += 1;
                                if count >= n { break; }
                                current_forest.push(ChristmasTree::new(c as f64 * step_x + dx + row_shift, r as f64 * step_y + dy_off, angle2));
                                count += 1;
                            }
                            if count >= n { break; }
                        }

                        let config = Configuration::new(current_forest, n);
                        if config.check() {
                            let (w, h) = config.bounding_box_dimensions();
                            let side = w.max(h);
                            if side < min_side {
                                min_side = side;
                                best_config = Some(config);
                            }
                            break; 
                        }
                    }
                }
            }
        }

        best_config.unwrap_or_else(|| {
            // Absolute fallback
            let mut forest = Vec::with_capacity(n);
            for i in 0..n {
                forest.push(ChristmasTree::new(i as f64 * 2.0, 0.0, 0.0));
            }
            Configuration::new(forest, n)
        })
    }
}
