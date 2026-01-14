mod plotter;
pub use plotter::{plot_trees, plot_config};

mod gui_app;
pub use gui_app::TreePackerApp;

#[cfg(feature = "gui")]
pub use plotter::view_submission_interactive;

// Common utilities for visualization
use crate::prelude::*;

/// Calculate bounding box from trees and return (min_x, min_y, max_x, max_y)
pub fn calculate_bounding_box(trees: &[ChristmasTree]) -> (f64, f64, f64, f64) {
    let mut min_x = f64::INFINITY;
    let mut min_y = f64::INFINITY;
    let mut max_x = f64::NEG_INFINITY;
    let mut max_y = f64::NEG_INFINITY;

    for tree in trees {
        let points = tree.get_points();
        for point in points {
            min_x = min_x.min(point.0);
            min_y = min_y.min(point.1);
            max_x = max_x.max(point.0);
            max_y = max_y.max(point.1);
        }
    }

    (min_x, min_y, max_x, max_y)
}

/// Calculate the side of the square bounding box
pub fn calculate_square_side(min_x: f64, min_y: f64, max_x: f64, max_y: f64) -> f64 {
    (max_x - min_x).max(max_y - min_y)
}

/// Calculate the center of a bounding box
pub fn calculate_center(min_x: f64, min_y: f64, max_x: f64, max_y: f64) -> (f64, f64) {
    ((min_x + max_x) / 2.0, (min_y + max_y) / 2.0)
}

/// Generate square boundary points for plotting
pub fn generate_square_boundary(cx: f64, cy: f64, side: f64) -> Vec<[f64; 2]> {
    vec![
        [cx - side / 2.0, cy - side / 2.0],
        [cx + side / 2.0, cy - side / 2.0],
        [cx + side / 2.0, cy + side / 2.0],
        [cx - side / 2.0, cy + side / 2.0],
        [cx - side / 2.0, cy - side / 2.0],
    ]
}

/// Generate square boundary points as tuples for plotters
pub fn generate_square_boundary_tuples(cx: f64, cy: f64, side: f64) -> Vec<(f64, f64)> {
    vec![
        (cx - side / 2.0, cy - side / 2.0),
        (cx + side / 2.0, cy - side / 2.0),
        (cx + side / 2.0, cy + side / 2.0),
        (cx - side / 2.0, cy + side / 2.0),
        (cx - side / 2.0, cy - side / 2.0),
    ]
}

#[cfg(feature = "gui")]
use crate::collision_motor::christmas_tree::TreeWrapper;

/// Calculate bounding box from TreeWrappers
#[cfg(feature = "gui")]
pub fn calculate_bounding_box_from_wrappers(wrappers: &[TreeWrapper]) -> (f64, f64, f64, f64) {
    let mut min_x = f64::INFINITY;
    let mut min_y = f64::INFINITY;
    let mut max_x = f64::NEG_INFINITY;
    let mut max_y = f64::NEG_INFINITY;

    for wrapper in wrappers {
        let envelope = wrapper.envelope;
        min_x = min_x.min(envelope.lower()[0]);
        min_y = min_y.min(envelope.lower()[1]);
        max_x = max_x.max(envelope.upper()[0]);
        max_y = max_y.max(envelope.upper()[1]);
    }

    (min_x, min_y, max_x, max_y)
}

/// Convert geo polygon to egui plot points
#[cfg(feature = "gui")]
pub fn polygon_to_plot_points(poly: &geo::Polygon<f64>) -> Vec<[f64; 2]> {
    poly.exterior()
        .points()
        .map(|p| [p.x(), p.y()])
        .collect()
}