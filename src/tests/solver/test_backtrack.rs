#[cfg(test)]
mod tests {
    use crate::solver::BacktrackingSolver;
    use crate::utils::Paving;
    use crate::prelude::*;
    use crate::visualisation::{plot_config};

    fn init_config_pattern() -> Configuration {
        let tree1 = ChristmasTree::new(0.0, 0.0, 291.50);
        let dy = 0.0629;
        let precision = 10;

        Paving::create_initial_pattern_config(tree1, dy, precision)
    }

    #[test]
    fn remove_trees() -> Result<(), Box<dyn std::error::Error>> {
        let nb_trees = 100;
        let precision = 10;
        let max_steps = 10;
        let step_size = 0.1;

        let config_pattern = init_config_pattern();
        let mut backtracking = BacktrackingSolver
            ::pre_allocate(max_steps, step_size, nb_trees);

        backtracking.initialize(&config_pattern, nb_trees, precision);
        plot_config(&backtracking.current_config_buffer, "src/tests/solver/before_remove_trees.png")?;
        println!("config before removing trees: {}", backtracking.current_config_buffer);

        backtracking.backtrack();
        plot_config(&backtracking.current_config_buffer, "src/tests/solver/after_remove_trees.png")?;
        println!("config after removing trees: {}", backtracking.current_config_buffer);
        assert!(backtracking.current_config_buffer.forest.len() < nb_trees);
        
        Ok(())
    }
}
