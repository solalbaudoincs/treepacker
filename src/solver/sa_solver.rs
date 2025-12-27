use rand::rngs::StdRng;
use rand::SeedableRng;

use rayon::prelude::*;
use indicatif::{ProgressBar, ParallelProgressIterator};

use crate::prelude::Configuration;
use crate::init::Initializer;
use crate::heuristics::{SimulatedAnnealing, Heuristic};
use crate::eval::Evaluator;
use crate::neighborhood::Neighborhood;

use super::Solver;


pub struct SimulatedAnnealingSolver;


impl < E: Evaluator + Send + Sync, N: Neighborhood + Send + Sync, I: Initializer > Solver<E, N, I> for SimulatedAnnealingSolver {
    fn solve(&mut self, eval: E, neighborhood: N) -> Vec<Configuration> {
        println!("Starting Simulated Annealing Solver...");
        let iterations = (1..201).collect::<Vec<_>>();
        let pb = ProgressBar::new(iterations.len() as u64);
        pb.set_style(
            indicatif::ProgressStyle::with_template(
                "[{elapsed_precise}] [{bar:75.cyan/blue}] {pos:>7}/{len:7} {msg}",
            )
            .unwrap()
        );
        let solutions: Vec<Configuration> = iterations
            .par_iter()
            .progress_with(pb.clone())
            .map(|&n| {
                let config = I::initialize(n as usize);
                let mut heuristic = SimulatedAnnealing::new(
                    100000.0,          // initial_temperature
                    0.99999,           // cooling_rate
                    1.0,             // stopping_temperature
                    0.1,             // acceptance_smoothing_factor
                    0.1,             // initial_acceptance_rate
                    0.1,             // delta_fitness_smoothing_factor
                    10000,           // max_steps_without_improvement
                    0.00001,           // min_improvement_ratio
                    eval,
                    neighborhood.clone(),
                    StdRng::from_os_rng(), // Different seed per iteration
                );
                let best_config =heuristic.run(config);
                let score = best_config.score();
                pb.println(format!("N: {} | Iterations: {} | Score = {:.2}", n, heuristic.iteration, score));
                best_config
            })
            .collect();

        solutions
    }
}