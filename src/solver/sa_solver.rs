use std::sync::{Arc, Mutex};

use rand::SeedableRng;
use rand::rngs::StdRng;

use indicatif::{ParallelProgressIterator, ProgressBar};
use rayon::prelude::*;

use crate::eval::Evaluator;
use crate::heuristics::{Heuristic, SimulatedAnnealing};
use crate::init::Initializer;
use crate::neighborhood::Neighborhood;
use crate::prelude::Configuration;

use super::Solver;

pub struct SimulatedAnnealingSolver {
    pub max_iterations: usize,
}

impl<E: Evaluator + Send + Sync, N: Neighborhood + Send + Sync, I: Initializer + Send + Sync> Solver<E, N, I>
    for SimulatedAnnealingSolver
{
    fn solve(&mut self, eval: E, neighborhood: N, initializer: I, ns: Vec<usize>) -> Vec<Configuration> {
        println!("Starting Simulated Annealing Solver for {} problems...", ns.len());
        let pb = ProgressBar::new(ns.len() as u64);
        pb.set_style(
            indicatif::ProgressStyle::with_template(
                "[{elapsed_precise}] [{bar:40.cyan/blue}] {pos:>7}/{len:7} {msg}",
            )
            .unwrap(),
        );
        let scores = Arc::new(Mutex::new(vec![-1.0; ns.len()]));
        let solutions: Vec<Configuration> = ns
            .par_iter()
            .enumerate()
            .map(|(idx, &n)| {
                let config = initializer.initialize(n as usize);
                if self.max_iterations == 0 {
                    return config;
                }
                let mut heuristic = SimulatedAnnealing::new(
                    0.0, // initial_temperature
                    0.9, // acceptance_smoothing_factor
                    0.9, // initial_acceptance_rate
                    0.2, // stopping_probability
                    0.9, // delta_fitness_smoothing_factor
                    self.max_iterations,
                    eval,
                    neighborhood.clone(),
                    StdRng::from_os_rng(), // Different seed per iteration
                );
                let best_config = heuristic.run(config);
                let score = best_config.score();
                {
                    let mut scores_locked = scores.lock().unwrap();
                    scores_locked[idx] = score;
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
                let excpected_total = ns.len() as f64 * avg;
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

                    #[cfg(feature = "profiling")]
                    {let mut buf = Vec::new();
                    coarse_prof::write(&mut buf).unwrap();
                    let s = String::from_utf8(buf).unwrap();
                    pb.println(s);}
                }

                best_config
            })
            .progress_with(pb.clone())
            .collect();

        solutions
    }
}
