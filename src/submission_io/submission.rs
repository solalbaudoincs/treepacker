use crate::collision_motor::christmas_tree::ChristmasTree;
use crate::collision_motor::configuration::Configuration;
use crate::eval::Evaluator;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::error::Error;

pub struct Submission(Vec<Configuration>);

#[derive(Serialize, Deserialize)]
struct SubmisionRecord {
    id: String,
    x: String,
    y: String,
    deg: String,
}

impl Submission {
    pub fn new(configs: Vec<Configuration>) -> Self {
        Submission(configs)
    }
    pub fn configs(&mut self) -> &mut Vec<Configuration> {
        &mut self.0
    }
    pub fn score<E: Evaluator>(&mut self, eval: E) -> f64 {
        self.0.iter_mut().map(|config| eval.evaluate(config)).sum()
    }
    pub fn save_csv(&mut self, path: &str) -> Result<(), Box<dyn Error>> {
        let mut wtr = csv::Writer::from_path(path)?;

        for (problem_idx, config) in self.0.iter_mut().enumerate() {
            for (tree_idx, tree) in config.forest.iter_mut().enumerate() {
                wtr.serialize(SubmisionRecord {
                    id: format!("{:03}_{}", problem_idx + 1, tree_idx),
                    x: format!("s{:.6}", tree.center_x),
                    y: format!("s{:.6}", tree.center_y),
                    deg: format!("s{:.6}", tree.angle),
                })?;
            }
        }

        wtr.flush()?;
        Ok(())
    }

    pub fn load_csv(path: &str) -> Result<Submission, Box<dyn Error>> {
        let mut rdr = csv::Reader::from_path(path)?;
        let mut grouped_trees: HashMap<String, Vec<ChristmasTree>> = HashMap::new();

        for result in rdr.deserialize::<SubmisionRecord>() {
            let record = result?;
            // ID format is usually "001_0", "001_1" etc. Extract problem ID part.
            let parts: Vec<&str> = record.id.split('_').collect();
            let problem_id = parts.first().unwrap_or(&record.id.as_str()).to_string();

            let tree =
                ChristmasTree::new(record.x.parse()?, record.y.parse()?, record.deg.parse()?);
            grouped_trees.entry(problem_id).or_default().push(tree);
        }

        // Sort by problem ID to ensure deterministic order (e.g. 001, 002, ...)
        let mut sorted_keys: Vec<_> = grouped_trees.keys().cloned().collect();
        sorted_keys.sort();

        let mut configs = Vec::new();
        for key in sorted_keys {
            if let Some(trees) = grouped_trees.remove(&key) {
                configs.push(Configuration::new(trees));
            }
        }

        Ok(Submission(configs))
    }
}
