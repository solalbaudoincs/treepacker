use treepacker::gui::TreePackerApp;
use treepacker::live::LiveMessage;
use treepacker::collision_motor::configuration::Configuration;
use treepacker::collision_motor::christmas_tree::ChristmasTree;
use eframe::NativeOptions;
use std::sync::mpsc;
use std::thread;
use std::time::Duration;
use rand::Rng;

fn main() -> eframe::Result<()> {
    treepacker::utils::signal::install_ctrlc_handler();

    // 1. Create a channel for communication
    let (tx, rx) = mpsc::channel();

    // 2. Spawn a dummy solver thread (Simulator)
    thread::spawn(move || {
        let mut rng = rand::rng();
        let mut config = Configuration::pre_allocate(0);
        let mut score = 0.0;
        
        for i in 0..1000 {
            // Simulate work
            thread::sleep(Duration::from_millis(100));
            
            // Add a random tree
            let x = rng.random_range(-10.0..10.0);
            let y = rng.random_range(-10.0..10.0);
            let angle = rng.random_range(0.0..std::f64::consts::PI * 2.0);
            
            let tree = ChristmasTree::new(x, y, angle);
            
            // Simple logic: add tree if no collision (just for show)
            if !config.has_collision_with_trees(&[tree]) {
                config.add_tree(tree);
                let (w, h) = config.bounding_box_dimensions();
                let side = w.max(h);
                if config.forest.len() > 0 {
                    score = (side * side) / config.forest.len() as f64;
                }
                
                // Send updates
                let _ = tx.send(LiveMessage::CurrentConfig(config.clone()));
                let _ = tx.send(LiveMessage::BestConfig(config.clone()));
                let _ = tx.send(LiveMessage::UpdateScore(i as f64, score));
                let _ = tx.send(LiveMessage::Log(format!("Iteration {}: Added tree (Total {})", i, config.forest.len())));
            } else {
                 let _ = tx.send(LiveMessage::Log(format!("Iteration {}: Collision detected", i)));
            }
        }
    });

    // 3. Launch the GUI
    let native_options = NativeOptions::default();
    eframe::run_native(
        "Tree Packer GUI",
        native_options,
        Box::new(|cc| Ok(Box::new(TreePackerApp::new(cc, Some(rx)))))
    )
}
