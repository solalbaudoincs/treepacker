use crate::eval::Evaluator;
use crate::prelude::Configuration;

pub struct AreaEvaluator;

impl Evaluator for AreaEvaluator {
    fn evaluate(config: &Configuration) -> f64 {
        let (width, height) = config.bounding_box_dimensions();
        let area = width * height;
        println!("AreaEvaluator: width = {}, height = {}, area = {}\n", width, height, area);
        area
    }
}
