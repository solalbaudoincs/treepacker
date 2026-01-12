#[cfg(test)]
mod tests {
    use crate::solver::BacktrackingSolver;
    use crate::utils::{Paving, Border, PRECISION};
    use crate::prelude::*;
    use crate::visualisation::plot_config;

    fn init_config_pattern() -> Configuration {
        let tree1 = ChristmasTree::new(0.0, 0.0, 291.50);
        let dy = 0.0629;

        Paving::create_initial_pattern_config(tree1, dy, PRECISION)
    }

    #[test]
    fn remove_trees() -> Result<(), Box<dyn std::error::Error>> {
        let nb_trees = 180;
        let max_steps = 10;
        let step_size = 0.1;

        let config_pattern = init_config_pattern();
        let mut backtracking = BacktrackingSolver
            ::new(nb_trees, max_steps, step_size, 50, 42);

        backtracking.initialize(&config_pattern, nb_trees, PRECISION);
        plot_config(&backtracking.pool.current_config_buffer, "src/tests/solver/before_remove_trees.png")?;
        println!("config before removing trees: {}", backtracking.pool.current_config_buffer);

        let nb_removed = backtracking.remove_trees(Border::Left);
        plot_config(&backtracking.pool.current_config_buffer, "src/tests/solver/after_remove_trees.png")?;
        println!("config after removing trees: {}", backtracking.pool.current_config_buffer);
        assert!(backtracking.pool.current_config_buffer.forest.len() < nb_trees);
        assert!(nb_removed == 13);
        
        Ok(())
    }
}