use super::Evaluator;
use crate::prelude::Configuration;

#[derive(Clone, Copy)]
pub struct ScoreEvaluator;

impl Evaluator for ScoreEvaluator {
    fn evaluate(&self, config: &mut Configuration) -> f64 {
        match config.is_valid {
            Some(true) => {
                let (width, height) = config.bounding_box_dimensions();
                let side = width.max(height);
                side * side / config.forest.len() as f64
            }
            Some(false) => f64::INFINITY,

            // On ne check que si nécessaire
            None => match config.check() {
                true => {
                    let (width, height) = config.bounding_box_dimensions();
                    let side = width.max(height);
                    side * side / config.forest.len() as f64
                }
                false => f64::INFINITY,
            },
        }
    }
}
