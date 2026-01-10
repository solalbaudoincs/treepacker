use treepacker::prelude::{ChristmasTree};
use treepacker::utils::Paving;
use treepacker::visualisation::plot_config;

fn main() {
    treepacker::utils::signal::install_ctrlc_handler();

    let precision = 6;
    let tree0 = ChristmasTree::new(0.0, 0.0, 154.945);
    let two_trees_config = Paving::create_initial_pattern_config(tree0, -0.700, precision);

    println!("=== Two trees config ===");
    println!("Tree 0: {}", two_trees_config.forest[0]);
    println!("Tree 1: {}", two_trees_config.forest[1]);
    println!("Has collision: {}", two_trees_config.has_any_collision());
    println!("Bounding box: {:?}", two_trees_config.bounding_box());
    
    if let Err(e) = plot_config(&two_trees_config, "test_pave_two_trees.png") {
        eprintln!("Error plotting two trees config: {}", e);
    }

    // Test with 8 trees (2x2 grid)
    let mut solver = Paving::new(100, precision);
    solver.pave_rectangle(10, 10, &two_trees_config);

    println!("\n=== 2x2 Grid (8 trees) ===");
    println!("Number of trees: {}", solver.pool.config_buffer.forest.len());
    println!("Has collision: {}", solver.pool.config_buffer.has_any_collision());
    println!("Bounding box: {:?}", solver.pool.config_buffer.bounding_box());

    if let Err(e) = plot_config(&solver.pool.config_buffer, "test_pave_grid.png") {
        eprintln!("Error plotting grid config: {}", e);
    }

    // Print all tree positions
    for (i, tree) in solver.pool.config_buffer.forest.iter().enumerate() {
        println!("Tree {}: x={:.3}, y={:.3}, angle={:.1}", i, tree.center_x, tree.center_y, tree.angle);
    }

    // Check which trees collide
    if solver.pool.config_buffer.has_any_collision() {
        println!("\n=== Checking collisions ===");
        let collision = solver.pool.config_buffer.get_collision_iterator().next_tree_collision();
        if let Some((i, j)) = collision {
            println!("First collision found between trees {} and {}", i, j);
            println!("Tree {}: {}", i, solver.pool.config_buffer.forest[i]);
            println!("Tree {}: {}", j, solver.pool.config_buffer.forest[j]);
        }
    }
}
