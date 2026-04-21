use super::Initializer;
use crate::prelude::{ChristmasTree, Configuration};

pub struct GridInitializer;

impl Initializer for GridInitializer {
    fn initialize(nb_trees: usize) -> Configuration {
        let mut forest = Vec::with_capacity(nb_trees);

        let side_count = (nb_trees as f64).sqrt().ceil() as usize;
        let spacing = 1.0; // Safe spacing

        let offset = (side_count as f64 * spacing) / 2.0;

        for i in 0..nb_trees {
            let row = i / side_count;
            let col = i % side_count;

            let x = col as f64 * spacing - offset;
            let y = row as f64 * spacing - offset;

            // Alternate orientation for better packing potential?
            let angle = if (row + col).is_multiple_of(2) {
                0.0
            } else {
                180.0
            };

            forest.push(ChristmasTree::new(x, y, angle));
        }

        Configuration::new(forest)
    }
}
