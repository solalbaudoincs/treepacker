use super::Initializer;
use crate::prelude::{Configuration, ChristmasTree};

#[derive(Clone)]
pub struct GridInitializer;

impl Initializer for GridInitializer {
    fn initialize(&self, n: usize) -> Configuration {
        let mut forest = Vec::with_capacity(n);
        
        let side_count = (n as f64).sqrt().ceil() as usize;
        let spacing = 1.0; // Safe spacing
        
        let offset = (side_count as f64 * spacing) / 2.0;

        for i in 0..n {
            let row = i / side_count;
            let col = i % side_count;
            
            let x = col as f64 * spacing - offset;
            let y = row as f64 * spacing - offset;
            
            // Alternate orientation for better packing potential?
            let angle = if (row + col) % 2 == 0 { 0.0 } else { 180.0 };
            
            forest.push(ChristmasTree::new(x, y, angle));
        }
        
        Configuration::new(forest, n)
    }
}
