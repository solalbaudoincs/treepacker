use crate::eval::Evaluator;
use crate::prelude::Configuration;

pub struct LineEvaluator;

impl Evaluator for LineEvaluator {
    fn evaluate(config: &Configuration) -> f64 {
        let (width, _) = config.bounding_box_dimensions();
        width
    }
}
