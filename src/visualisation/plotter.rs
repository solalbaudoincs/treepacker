use crate::prelude::*;
use crate::log_info;
use plotters::prelude::*;

pub fn plot_trees(trees: &[ChristmasTree], output_path: &str) -> Result<(), Box<dyn std::error::Error>> {
    let mut min_x = f64::INFINITY;
    let mut min_y = f64::INFINITY;
    let mut max_x = f64::NEG_INFINITY;
    let mut max_y = f64::NEG_INFINITY;

    for tree in trees.iter() {
        let points = tree.get_points();
        for point in points.iter() {
            min_x = min_x.min(point.0);
            min_y = min_y.min(point.1);
            max_x = max_x.max(point.0);
            max_y = max_y.max(point.1);
        }
    }

    let side = (max_x - min_x).max(max_y - min_y);
    let cx = (min_x + max_x) / 2.0;
    let cy = (min_y + max_y) / 2.0;
    let margin = 0.5;
    
    let plot_min_x = cx - side / 2.0 - margin;
    let plot_max_x = cx + side / 2.0 + margin;
    let plot_min_y = cy - side / 2.0 - margin;
    let plot_max_y = cy + side / 2.0 + margin;

    let image_size = 800;
    let root = BitMapBackend::new(output_path, (image_size, image_size))
        .into_drawing_area();

    root.fill(&RGBColor(40, 40, 40))?;

    let mut chart = ChartBuilder::on(&root)
        .margin(20)
        .set_all_label_area_size(0)
        .build_cartesian_2d(plot_min_x..plot_max_x, plot_max_y..plot_min_y)?;

    // Draw bounding square
    let square_points = vec![
        (cx - side / 2.0, cy - side / 2.0),
        (cx + side / 2.0, cy - side / 2.0),
        (cx + side / 2.0, cy + side / 2.0),
        (cx - side / 2.0, cy + side / 2.0),
        (cx - side / 2.0, cy - side / 2.0),
    ];
    chart.draw_series(std::iter::once(PathElement::new(
        square_points,
        ShapeStyle::from(&RED).stroke_width(2),
    )))?;

    // Draw trees
    for tree in trees.iter() {
        let tree_points = tree.get_points();
        chart.draw_series(std::iter::once(Polygon::new(
            tree_points.clone(),
            ShapeStyle::from(&GREEN.mix(0.9)).filled().stroke_width(2),
        )))?;
        
        // 2. Contours (stroke only)
        chart.draw_series(std::iter::once(PathElement::new(
            tree_points,
            ShapeStyle::from(&BLACK).stroke_width(2), // couleur du contour
    )))?;
    }

    root.present()?;

    log_info!("Plot saved to {} (side: {:.4})", output_path, side);

    Ok(())
}

pub fn plot_config(config: &Configuration, output_path: &str) -> Result<(), Box<dyn std::error::Error>> {
    let (min_x, min_y, max_x, max_y) = config.bounding_box();
    
    let side = (max_x - min_x).max(max_y - min_y);
    let cx = (min_x + max_x) / 2.0;
    let cy = (min_y + max_y) / 2.0;
    let margin = 0.5;
    
    let plot_min_x = cx - side / 2.0 - margin;
    let plot_max_x = cx + side / 2.0 + margin;
    let plot_min_y = cy - side / 2.0 - margin;
    let plot_max_y = cy + side / 2.0 + margin;

    let image_size = 1600;
    let root = BitMapBackend::new(output_path, (image_size, image_size))
        .into_drawing_area();

    root.fill(&RGBColor(40, 40, 40))?;

    let mut chart = ChartBuilder::on(&root)
        .margin(20)
        .set_all_label_area_size(0)
        .build_cartesian_2d(plot_min_x..plot_max_x, plot_max_y..plot_min_y)?;

    // Draw bounding square
    let square_points = vec![
        (cx - side / 2.0, cy - side / 2.0),
        (cx + side / 2.0, cy - side / 2.0),
        (cx + side / 2.0, cy + side / 2.0),
        (cx - side / 2.0, cy + side / 2.0),
        (cx - side / 2.0, cy - side / 2.0),
    ];
    chart.draw_series(std::iter::once(PathElement::new(
        square_points,
        ShapeStyle::from(&RED).stroke_width(2),
    )))?;

    // Draw trees
    for tree in &config.forest {
        let tree_points = tree.get_points();
        chart.draw_series(std::iter::once(Polygon::new(
            tree_points,
            ShapeStyle::from(&GREEN.mix(0.9)).filled().stroke_width(2),
        )))?;
        chart.draw_series(std::iter::once(PathElement::new(
            tree.get_points(),
            ShapeStyle::from(&BLACK).stroke_width(2), // couleur du contour
        )))?;
    }

    root.present()?;

    let nb_trees = config.forest.len();
    let score = (side * side) / nb_trees as f64;
    log_info!("Plot saved to {} ({} trees, side: {:.4}, score: {:.4})", 
             output_path, nb_trees, side, score);

    Ok(())
}
