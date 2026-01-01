use crate::eval::Evaluator;
use crate::prelude::Configuration;

#[derive(Clone, Copy)]
pub struct LineEvaluator;

impl Evaluator for LineEvaluator {
    fn evaluate(&self, config: &mut Configuration) -> f64 {
        match config.is_valid {
            Some(true) => {
                let (width, _) = config.bounding_box_dimensions();
                width
            }
            Some(false) => f64::INFINITY,

            // On ne check que si nécessaire
            None => match config.check() {
                true => {
                    let (width, _) = config.bounding_box_dimensions();
                    width
                }
                false => f64::INFINITY,
            },
        }
    }
}
