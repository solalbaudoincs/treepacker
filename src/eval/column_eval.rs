use crate::eval::Evaluator;
use crate::prelude::Configuration;

#[derive(Clone, Copy)]
pub struct ColumnEvaluator;

impl Evaluator for ColumnEvaluator {
    fn evaluate(&self, config: &mut Configuration) -> f64 {
        match config.is_valid {
            Some(true) => {
                let (_, height) = config.bounding_box_dimensions();
                height
            }
            Some(false) => f64::INFINITY,

            // On ne check que si nécessaire
            None => match config.check() {
                true => {
                    let (_, height) = config.bounding_box_dimensions();
                    height
                }
                false => f64::INFINITY,
            },
        }
    }
}
