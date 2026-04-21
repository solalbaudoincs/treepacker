use super::Initializer;
use crate::prelude::{ChristmasTree, Configuration};
use geo::Intersects;

pub struct TiledInitializer;

impl Initializer for TiledInitializer {
    fn initialize(nb_trees: usize) -> Configuration {
        let mut forest = Vec::with_capacity(nb_trees);

        // Find optimal dx
        // Tree 1 is at (0,0) upright.
        // Tree 2 is at (dx, 0.8) inverted (180 deg).
        // We search for minimal dx such that they don't intersect.
        let t1 = ChristmasTree::new(0.0, 0.0, 0.0);
        let poly1 = t1.get_polygon();

        let mut dx = 0.0;
        loop {
            let t2 = ChristmasTree::new(dx, 0.8, 180.0);
            let poly2 = t2.get_polygon();
            if !poly1.intersects(&poly2) {
                break;
            }
            dx += 0.001;
        }
        dx += 0.001; // Safety margin

        let step_x = 2.0 * dx;
        let step_y = 1.001; // Height 1.0 + epsilon

        // Calculate grid dimensions
        // We place pairs. Each pair is 2 trees.
        let n_pairs = nb_trees.div_ceil(2);

        // We want aspect ratio ~ 1 to minimize bounding box side
        // Width ~ cols * step_x
        // Height ~ rows * step_y
        // cols * rows >= n_pairs
        // cols * step_x approx rows * step_y
        // cols approx rows * (step_y / step_x)
        // rows * rows * (step_y / step_x) approx n_pairs
        // rows^2 approx n_pairs * step_x / step_y

        let rows = (n_pairs as f64 * step_x / step_y).sqrt().round() as usize;
        let rows = rows.max(1);
        let cols = (n_pairs as f64 / rows as f64).ceil() as usize;

        let mut count = 0;
        for r in 0..rows {
            for c in 0..cols {
                if count >= nb_trees {
                    break;
                }

                let base_x = c as f64 * step_x;
                let base_y = r as f64 * step_y;

                // Tree 1 (Upright)
                forest.push(ChristmasTree::new(base_x, base_y, 0.0));
                count += 1;

                if count >= nb_trees {
                    break;
                }

                // Tree 2 (Inverted)
                forest.push(ChristmasTree::new(base_x + dx, base_y + 0.8, 180.0));
                count += 1;
            }
            if count >= nb_trees {
                break;
            }
        }

        Configuration::new(forest)
    }
}
