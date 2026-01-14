// use crate::optimizer::insertion::InsertionStrategy;
// use crate::eval::Evaluator;
// use crate::prelude::Configuration;

// pub trait SingleTreeInsertionStrategy {
//     fn insert_single_tree<E: Evaluator>(&mut self, base_config: &mut Configuration);
// }

// pub struct IterativeInsertionStrategy<S> {
//     pub base_strategy: S,
//     pub iterations: usize,
// }

// impl<S> IterativeInsertionStrategy<S> {
//     pub fn new(base_strategy: S, iterations: usize) -> Self {
//         Self {
//             base_strategy,
//             iterations,
//         }
//     }
// }

// impl<S> InsertionStrategy for IterativeInsertionStrategy<S> 
// where
//     S: SingleTreeInsertionStrategy,
// {
//     fn insert<E: Evaluator>(
//         &mut self, 
//         base_config: &mut Configuration, 
//         nb_trees_to_add: usize, 
//     ) {
//         for _ in 0..nb_trees_to_add {
//             self.base_strategy.insert_single_tree::<E>(base_config);
//         }
//     }

//     fn name(&self) -> &str {
//         "Iterative Insertion Strategy"
//     }
// }

// pub struct ParamsOptimBaseStrat<O> {
//     pub iterations: usize,
//     pub lookahead: usize,
//     pub optimizer: O
// }

// impl<O> ParamsOptimBaseStrat<O> {
//     pub fn new(iterations: usize, optimizer: O) -> Self {
//         Self { iterations, optimizer }
//     }
// }

// impl<O> SingleTreeInsertionStrategy for ParamsOptimBaseStrat<O> {
//     fn insert_single_tree<E: Evaluator>(
//         &mut self, 
//         base_config: &mut Configuration, 
//     ) {

//     }
// }