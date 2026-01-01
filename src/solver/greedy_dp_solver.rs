// use crate::eval::{Evaluator, LineEvaluator, ColumnEvaluator, ScoreEvaluator};
// use crate::init::Initializer;
// use crate::neighborhood::Neighborhood;
// use crate::prelude::Configuration;
// use crate::solver::Solver;
// use crate::heuristics::{SimulatedAnnealing, Heuristic};

// pub struct GreedyDPSolver<E: Evaluator, N: Neighborhood> {
//     pub max_iterations: usize,
//     pub solutions: Vec<Configuration>,
// }

// impl<E: Evaluator, N: Neighborhood> GreedyDPSolver<E, N> {
//     pub fn new(max_iterations: usize) -> Self {
//         let solutions = (1..201).map(|n| Configuration::pre_allocate(n)).collect();
//         Self {
//             max_iterations,
//             solutions,
//         }
//     }

//     pub fn solve_column<N: Neighborhood>(
//         &mut self,
//         config: &mut Configuration,
//         eval: ColumnEvaluator,
//         neighborhood: N,
//         n_trees: usize,
//     ) -> Configuration {
//         let mut config = Configuration::pre_allocate(n_trees);
//         let mut best_config = config.clone();
//         let mut best_score = f64::INFINITY;
//         for _ in 0..self.max_iterations {
//             self.heuristics.run(&mut config, eval, neighborhood);
//             if config.is_valid.unwrap_or(false) {
//                 let score = eval.evaluate(&mut config);
//                 if score < best_score {
//                     best_score = score;
//                     best_config = config.clone();
//                 }
//             }
//         }
//         best_config
//     }

//     pub fn solve_line<N: Neighborhood>(
//         &mut self,
//         config: &mut Configuration,
//         eval: LineEvaluator,
//         neighborhood: N,
//         n_trees: usize,
//     ) -> Configuration {
//         let mut config = Configuration::pre_allocate(n_trees);
//         let mut best_config = config.clone();
//         let mut best_score = f64::INFINITY;
//         for _ in 0..self.max_iterations {
//             self.heuristics.run(&mut config, eval, neighborhood);
//             if config.is_valid.unwrap_or(false) {
//                 let score = eval.evaluate(&mut config);
//                 if score < best_score {
//                     best_score = score;
//                     best_config = config.clone();
//                 }
//             }
//         }
//         best_config
//     }

//     pub fn solve_for_n_trees<E: Evaluator, N: Neighborhood>(
//         &mut self,
//         eval: E,
//         neighborhood: N,
//         n_trees: usize,
//     ) -> Configuration {
//         match n_trees {
//             0 => ,
//         }
//     }
// }

// impl<E: Evaluator, N: Neighborhood, I: Initializer> Solver<E, N, I> for GreedyDPSolver {
//     fn solve(&mut self, eval: E, neighborhood: N) -> Vec<Configuration> {
//         todo!()
//     }
// }
