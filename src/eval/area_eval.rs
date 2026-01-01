use crate::eval::Evaluator;
use crate::prelude::Configuration;

#[derive(Clone, Copy)]
pub struct AreaEvaluator;

impl Evaluator for AreaEvaluator {
    fn evaluate(&self, config: &mut Configuration) -> f64 {
        match config.is_valid {
            Some(true) => {
                let (width, height) = config.bounding_box_dimensions();
                width * height
            }
            Some(false) => f64::INFINITY,

            // On ne check que si nécessaire
            None => match config.check() {
                true => {
                    let (width, height) = config.bounding_box_dimensions();
                    width * height
                }
                false => f64::INFINITY,
            },
        }
    }
}
