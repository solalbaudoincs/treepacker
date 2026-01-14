use std::sync::{Arc, Mutex};

use rand::SeedableRng;
use rand::rngs::StdRng;

use indicatif::{ParallelProgressIterator, ProgressBar};
use rayon::prelude::*;

use crate::eval::Evaluator;
use crate::heuristic::heuristics::{Heuristic, SimulatedAnnealing};
use crate::heuristic::init::Initializer;
use crate::heuristic::neighborhood::Neighborhood;
use crate::prelude::Configuration;
use crate::log_info;

use super::Solver;

pub struct SimulatedAnnealingSolver {
    pub max_iterations: usize,
}

impl<N: Neighborhood + Send + Sync, I: Initializer> Solver<N, I>
    for SimulatedAnnealingSolver
{
    fn solve<E: Evaluator>(&mut self, neighborhood: N) -> Vec<Configuration> {
        log_info!("Starting Simulated Annealing Solver...");
        let iterations = (1..201).collect::<Vec<_>>();
        let pb = ProgressBar::new(iterations.len() as u64);
        pb.set_style(
            indicatif::ProgressStyle::with_template(
                "[{elapsed_precise}] [{bar:40.cyan/blue}] {pos:>7}/{len:7} {msg}",
            )
            .unwrap(),
        );
        let scores = Arc::new(Mutex::new(vec![-1.0; 200]));
        let solutions: Vec<Configuration> = iterations
            .par_iter()
            .map(|&n| {
                let config = I::initialize(n as usize);
                let mut heuristic = SimulatedAnnealing::new(
                    3.0,  // initial_temperature
                    10.0, // acceptance_probability_factor
                    0.9,  // acceptance_smoothing_factor
                    0.9,  // initial_acceptance_rate
                    0.2,  // stopping_probability
                    0.9,  // delta_fitness_smoothing_factor
                    self.max_iterations,
                    neighborhood.clone(),
                    StdRng::from_os_rng(), // Different seed per iteration
                );
                let mut config = heuristic.run::<E>(config);
                let score = E::evaluate(&mut config);
                {
                    let mut scores_locked = scores.lock().unwrap();
                    scores_locked[n - 1] = score;
                }
                let avg = {
                    let scores_locked = scores.lock().unwrap();
                    let valid_scores: Vec<f64> = scores_locked
                        .iter()
                        .cloned()
                        .filter(|&s| s >= 0.0)
                        .collect();
                    if valid_scores.is_empty() {
                        0.0
                    } else {
                        valid_scores.iter().sum::<f64>() / valid_scores.len() as f64
                    }
                };
                let (std_dev, n_valid) = {
                    let scores_locked = scores.lock().unwrap();
                    let valid_scores: Vec<f64> = scores_locked
                        .iter()
                        .cloned()
                        .filter(|&s| s >= 0.0)
                        .collect();
                    if valid_scores.len() < 2 {
                        (0.0, valid_scores.len())
                    } else {
                        let mean = valid_scores.iter().sum::<f64>() / valid_scores.len() as f64;
                        (
                            (valid_scores.iter().map(|s| (s - mean).powi(2)).sum::<f64>()
                                / (valid_scores.len() as f64 - 1.0))
                                .sqrt(),
                            valid_scores.len(),
                        )
                    }
                };
                let excpected_total = 200.0 * avg;
                let ci = 1.96 * (std_dev / (n_valid as f64).sqrt());

                pb.set_message(format!(
                    "Avg Score: {:.2} | Expected Total: {:.2} ± {:.2}",
                    avg, excpected_total, ci
                ));

                //print bandit distribution
                if n % 10 == 0 {
                    pb.println(format!(
                        "N: {} | Iterations: {} | Score = {:.2}",
                        n, heuristic.iteration, score
                    ));
                    pb.println(heuristic.neighborhood.get_stats());
                }

                config
            })
            .progress_with(pb.clone())
            .collect();

        solutions
    }
}
