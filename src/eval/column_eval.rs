use crate::eval::Evaluator;
use crate::prelude::Configuration;

#[derive(Clone, Copy)]
pub struct ColumnEvaluator;

impl Evaluator for ColumnEvaluator {
    fn evaluate(&self, config: &mut Configuration) -> f64 {
        let (_, height) = config.bounding_box_dimensions();
        height
    }
}