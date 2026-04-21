use crate::eval::ScoreEvaluator;
use crate::optimizer::insertion::InsertionStrategy;
use crate::optimizer::objectives::{
    PavingOptimalSplitSize1, PavingOptimalSplitSize2ASym, PavingOptimalSplitSize2Sym,
};
use crate::optimizer::optimizers::Optimizer;
use crate::prelude::{ChristmasTree, Configuration};
use crate::utils::{Border, PRECISION, Paving};

pub struct OneTreePavingInsertionStrategy<O> {
    pub optimizer: O,
    pub ranges: Vec<(f64, f64)>,
    pub nb_trees: usize,
    pub paving: Paving,
    pub tree_buffer: Vec<ChristmasTree>,
    pub scratch_config: Configuration,
}

impl<O> OneTreePavingInsertionStrategy<O> {
    pub fn new(optimizer: O, ranges: Vec<(f64, f64)>, nb_trees: usize) -> Self {
        let paving = Paving::new(nb_trees, PRECISION);
        Self {
            optimizer,
            ranges,
            paving,
            nb_trees,
            tree_buffer: Vec::new(),
            scratch_config: Configuration::default(),
        }
    }
}

impl<O: Optimizer<f64>> InsertionStrategy for OneTreePavingInsertionStrategy<O> {
    type E = ScoreEvaluator;
    type Obj = PavingOptimalSplitSize1;

    fn insert(
        &mut self,
        nb_trees_to_add: usize,
        border: Border,
        base_config: &mut Configuration,
        _objective: &Self::Obj,
    ) {
        // We construct a NEW objective with current base_config
        let split_objective =
            PavingOptimalSplitSize1::new(border, nb_trees_to_add, base_config.clone());

        let (best_params, _) = self
            .optimizer
            .optimize::<Self::E, Self::Obj>(&self.ranges[..], &split_objective);

        if best_params.len() != 1 {
            panic!(
                "OneTreePavingInsertionStrategy expects 1 parameter (angle), got {}",
                best_params.len()
            );
        }

        let angle = best_params[0];
        let pattern_config = Configuration::new(vec![ChristmasTree::new(0.0, 0.0, angle)]);
        let nb_patterns_to_add = nb_trees_to_add;

        if base_config.forest.is_empty() {
            self.paving.pave_optimal_square(
                &pattern_config,
                base_config,
                &mut self.scratch_config,
                &mut self.tree_buffer,
            );
            return;
        }
        self.paving.pave_optimal_split(
            nb_patterns_to_add,
            &pattern_config,
            base_config,
            border,
            &mut self.tree_buffer,
        );
    }

    fn name(&self) -> &str {
        "OneTreePavingInsertionStrategy"
    }
}

pub struct SymTwoTreePavingInsertionStrategy<O> {
    pub optimizer: O,
    pub ranges: Vec<(f64, f64)>,
    pub nb_trees: usize,
    pub paving: Paving,
    pub tree_buffer: Vec<ChristmasTree>,
    pub scratch_config: Configuration,
}

impl<O> SymTwoTreePavingInsertionStrategy<O> {
    pub fn new(optimizer: O, ranges: Vec<(f64, f64)>, nb_trees: usize) -> Self {
        let paving = Paving::new(nb_trees, PRECISION);
        Self {
            optimizer,
            ranges,
            paving,
            nb_trees,
            tree_buffer: Vec::new(),
            scratch_config: Configuration::default(),
        }
    }
}

impl<O: Optimizer<f64>> InsertionStrategy for SymTwoTreePavingInsertionStrategy<O> {
    type E = ScoreEvaluator;
    type Obj = PavingOptimalSplitSize2Sym;

    fn insert(
        &mut self,
        nb_trees_to_add: usize,
        border: Border,
        base_config: &mut Configuration,
        _objective: &Self::Obj,
    ) {
        let split_objective =
            PavingOptimalSplitSize2Sym::new(border, nb_trees_to_add, base_config.clone());

        let (best_params, _) = self
            .optimizer
            .optimize::<Self::E, Self::Obj>(&self.ranges[..], &split_objective);

        if best_params.len() != 2 {
            panic!(
                "SymTwoTreePavingInsertionStrategy expects 2 parameters (angle, dy), got {}",
                best_params.len()
            );
        }

        let angle = best_params[0];
        let dy = best_params[1];
        let pattern_config =
            Paving::create_initial_pattern_config((angle, angle + 180.0), dy, PRECISION);
        let nb_patterns_to_add = nb_trees_to_add.div_ceil(2);

        if base_config.forest.is_empty() {
            self.paving.pave_optimal_square(
                &pattern_config,
                base_config,
                &mut self.scratch_config,
                &mut self.tree_buffer,
            );
            return;
        }
        self.paving.pave_optimal_split(
            nb_patterns_to_add,
            &pattern_config,
            base_config,
            border,
            &mut self.tree_buffer,
        );
    }

    fn name(&self) -> &str {
        "SymTwoTreePavingInsertionStrategy"
    }
}

pub struct ASymTwoTreePavingInsertionStrategy<O> {
    pub optimizer: O,
    pub ranges: Vec<(f64, f64)>,
    pub nb_trees: usize,
    pub paving: Paving,
    pub tree_buffer: Vec<ChristmasTree>,
    pub scratch_config: Configuration,
}

impl<O> ASymTwoTreePavingInsertionStrategy<O> {
    pub fn new(optimizer: O, ranges: Vec<(f64, f64)>, nb_trees: usize) -> Self {
        let paving = Paving::new(nb_trees, PRECISION);
        Self {
            optimizer,
            ranges,
            paving,
            nb_trees,
            tree_buffer: Vec::new(),
            scratch_config: Configuration::default(),
        }
    }
}

impl<O: Optimizer<f64>> InsertionStrategy for ASymTwoTreePavingInsertionStrategy<O> {
    type E = ScoreEvaluator;
    type Obj = PavingOptimalSplitSize2ASym;

    fn insert(
        &mut self,
        nb_trees_to_add: usize,
        border: Border,
        base_config: &mut Configuration,
        _objective: &Self::Obj,
    ) {
        let split_objective =
            PavingOptimalSplitSize2ASym::new(border, nb_trees_to_add, base_config.clone());

        let (best_params, _) = self
            .optimizer
            .optimize::<Self::E, Self::Obj>(&self.ranges[..], &split_objective);

        if best_params.len() != 3 {
            panic!(
                "ASymTwoTreePavingInsertionStrategy expects 3 parameters (angle1, angle2, dy), got {}",
                best_params.len()
            );
        }

        let angle1 = best_params[0];
        let angle2 = best_params[1];
        let dy = best_params[2];

        let pattern_config =
            Paving::create_initial_pattern_config((angle1, angle2 + 180.0), dy, PRECISION);
        let nb_patterns_to_add = nb_trees_to_add.div_ceil(2);

        if base_config.forest.is_empty() {
            self.paving.pave_optimal_square(
                &pattern_config,
                base_config,
                &mut self.scratch_config,
                &mut self.tree_buffer,
            );
            return;
        }
        self.paving.pave_optimal_split(
            nb_patterns_to_add,
            &pattern_config,
            base_config,
            border,
            &mut self.tree_buffer,
        );
    }

    fn name(&self) -> &str {
        "ASymTwoTreePavingInsertionStrategy"
    }
}
