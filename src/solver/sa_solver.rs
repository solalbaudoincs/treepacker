use rand::rngs::StdRng;
use rand::SeedableRng;

use crate::prelude::Configuration;
use crate::init::Initializer;
use crate::heuristics::{SimulatedAnnealing, Heuristic};
use crate::eval::Evaluator;
use crate::neighborhood::Neighborhood;

use super::Solver;


pub struct SimulatedAnnealingSolver;


impl < E: Evaluator, N: Neighborhood, I: Initializer > Solver<E, N, I> for SimulatedAnnealingSolver {
    fn solve(&mut self, eval: E, neighborhood: N) -> Vec<Configuration> {
    // Placeholder implementation
    let mut solutions =Vec::<Configuration>:: new();
    println!("Starting Simulated Annealing Solver...");
    for n in 1..200 {
        println!("Iteration {} / {}", n, 200);
        let config = I:: initialize(n as usize);
            let mut heuristic = SimulatedAnnealing:: new(
                1000.0,          // initial_temperature
                0.999,                   // cooling_rate
                1.0,            // stopping_temperature
                0.9,     // acceptance_smoothing_factor
                0.8,         // initial_acceptance_rate
                0.9,  // delta_fitness_smoothing_factor
            eval,
            neighborhood,
            StdRng:: from_os_rng(), // Different seed per iteration
            );
        let best_config = heuristic.run(config);
        solutions.push(best_config);
    }
        solutions
    }
}