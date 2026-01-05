use super::Evaluator;
use crate::prelude::Configuration;

#[derive(Clone, Copy)]
pub struct ScoreEvaluator;

impl Evaluator for ScoreEvaluator {
    fn evaluate(&self, config: &mut Configuration) -> f64 {
        let (width, height) = config.bounding_box_dimensions();
        let side = width.max(height);
        side * side / config.forest.len() as f64
    }
}
