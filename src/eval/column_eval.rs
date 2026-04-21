use crate::eval::Evaluator;
use crate::prelude::Configuration;

pub struct ColumnEvaluator;

impl Evaluator for ColumnEvaluator {
    fn evaluate(config: &Configuration) -> f64 {
        let (_, height) = config.bounding_box_dimensions();
        height
    }
}
