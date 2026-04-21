use crate::log_info;
use crate::prelude::*;
use plotters::prelude::*;

#[cfg(feature = "gui")]
use eframe::egui;
#[cfg(feature = "gui")]
use egui_plot::{Line, Plot, PlotPoints, Points, Polygon as EguiPolygon};
use std::collections::HashMap;

#[cfg(feature = "gui")]
use crate::visualisation::{
    calculate_bounding_box, calculate_bounding_box_from_wrappers, calculate_center,
    calculate_square_side, generate_square_boundary, generate_square_boundary_tuples,
    polygon_to_plot_points,
};

pub fn plot_trees(
    trees: &[ChristmasTree],
    output_path: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    let (min_x, min_y, max_x, max_y) = calculate_bounding_box(trees);
    let side = calculate_square_side(min_x, min_y, max_x, max_y);
    let (cx, cy) = calculate_center(min_x, min_y, max_x, max_y);
    let margin = 0.5;

    let plot_min_x = cx - side / 2.0 - margin;
    let plot_max_x = cx + side / 2.0 + margin;
    let plot_min_y = cy - side / 2.0 - margin;
    let plot_max_y = cy + side / 2.0 + margin;

    let image_size = 800;
    let root = BitMapBackend::new(output_path, (image_size, image_size)).into_drawing_area();

    root.fill(&RGBColor(40, 40, 40))?;

    let mut chart = ChartBuilder::on(&root)
        .margin(20)
        .set_all_label_area_size(0)
        .build_cartesian_2d(plot_min_x..plot_max_x, plot_max_y..plot_min_y)?;

    chart.draw_series(std::iter::once(PathElement::new(
        generate_square_boundary_tuples(cx, cy, side),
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

pub fn plot_config(
    config: &Configuration,
    output_path: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    let (min_x, min_y, max_x, max_y) = config.bounding_box();

    let side = calculate_square_side(min_x, min_y, max_x, max_y);
    let (cx, cy) = calculate_center(min_x, min_y, max_x, max_y);
    let margin = 0.5;

    let plot_min_x = cx - side / 2.0 - margin;
    let plot_max_x = cx + side / 2.0 + margin;
    let plot_min_y = cy - side / 2.0 - margin;
    let plot_max_y = cy + side / 2.0 + margin;

    let image_size = 1600;
    let root = BitMapBackend::new(output_path, (image_size, image_size)).into_drawing_area();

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
    log_info!(
        "Plot saved to {} ({} trees, side: {:.4}, score: {:.4})",
        output_path,
        nb_trees,
        side,
        score
    );

    Ok(())
}

#[cfg(feature = "gui")]
use crate::collision_motor::christmas_tree::TreeWrapper;

#[cfg(feature = "gui")]
struct SubmissionData {
    trees_by_problem: HashMap<usize, Vec<TreeWrapper>>,
    scores: HashMap<usize, (f64, f64)>, // (side, score)
    total_score: f64,
}

#[cfg(feature = "gui")]
impl SubmissionData {
    fn from_csv(path: &str) -> Result<Self, Box<dyn std::error::Error>> {
        use csv::ReaderBuilder;

        let mut rdr = ReaderBuilder::new().has_headers(true).from_path(path)?;

        let mut trees_by_problem: HashMap<usize, Vec<TreeWrapper>> = HashMap::new();

        // Temporary storage for calculating scores and converting
        let mut raw_data: HashMap<usize, Vec<ChristmasTree>> = HashMap::new();

        for result in rdr.records() {
            let record = result?;
            let id = &record[0];
            let problem_num: usize = id
                .split('_')
                .next()
                .and_then(|s| s.parse().ok())
                .unwrap_or(0);

            let x: f64 = record[1].trim_start_matches('s').parse()?;
            let y: f64 = record[2].trim_start_matches('s').parse()?;
            let deg: f64 = record[3].trim_start_matches('s').parse()?;

            let tree = ChristmasTree::new(x, y, deg);
            raw_data.entry(problem_num).or_default().push(tree);
        }

        // Calculate scores and convert
        let mut scores = HashMap::new();
        let mut total_score = 0.0;

        for (n, trees) in raw_data {
            let (min_x, min_y, max_x, max_y) = calculate_bounding_box(&trees);
            let side = calculate_square_side(min_x, min_y, max_x, max_y);
            let score = (side * side) / (n as f64);
            scores.insert(n, (side, score));
            total_score += score;

            let wrappers = trees
                .into_iter()
                .enumerate()
                .map(|(i, tree)| TreeWrapper::new(i, tree.get_polygon()))
                .collect();
            trees_by_problem.insert(n, wrappers);
        }

        Ok(SubmissionData {
            trees_by_problem,
            scores,
            total_score,
        })
    }
}

#[cfg(feature = "gui")]
struct SubmissionViewer {
    data: SubmissionData,
    score_points: Vec<[f64; 2]>,
    current_problem: usize,
    problem_input: String,
    min_problem: usize,
    max_problem: usize,
}

#[cfg(feature = "gui")]
impl SubmissionViewer {
    fn new(data: SubmissionData) -> Self {
        let problems: Vec<usize> = data.trees_by_problem.keys().copied().collect();
        let min_problem = *problems.iter().min().unwrap_or(&1);
        let max_problem = *problems.iter().max().unwrap_or(&200);
        let current_problem = min_problem;

        let mut score_points: Vec<[f64; 2]> = data
            .scores
            .iter()
            .map(|(&n, &(_, score))| [n as f64, score])
            .collect();
        score_points.sort_by(|a, b| a[0].partial_cmp(&b[0]).unwrap());

        Self {
            data,
            score_points,
            current_problem,
            problem_input: current_problem.to_string(),
            min_problem,
            max_problem,
        }
    }
}

#[cfg(feature = "gui")]
impl eframe::App for SubmissionViewer {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // Controls at the top
        egui::TopBottomPanel::top("controls").show(ctx, |ui| {
            ui.heading("Tree Packing Submission Viewer");
            ui.label(format!("Total Score: {:.6}", self.data.total_score));
            ui.separator();

            // Slider
            ui.horizontal(|ui| {
                ui.label("Problem:");
                if ui
                    .add(
                        egui::Slider::new(
                            &mut self.current_problem,
                            self.min_problem..=self.max_problem,
                        )
                        .text("n"),
                    )
                    .changed()
                {
                    self.problem_input = self.current_problem.to_string();
                }
            });

            // Text input
            ui.horizontal(|ui| {
                ui.label("Go to problem:");
                if ui
                    .text_edit_singleline(&mut self.problem_input)
                    .lost_focus()
                    && ui.input(|i| i.key_pressed(egui::Key::Enter))
                {
                    if let Ok(n) = self.problem_input.parse::<usize>() {
                        if n >= self.min_problem && n <= self.max_problem {
                            self.current_problem = n;
                        } else {
                            self.problem_input = self.current_problem.to_string();
                        }
                    } else {
                        self.problem_input = self.current_problem.to_string();
                    }
                }
            });
        });

        // Score graph at the bottom
        egui::TopBottomPanel::bottom("score_graph")
            .resizable(true)
            .min_height(200.0)
            .show(ctx, |ui| {
                ui.heading("Score Evolution");
                Plot::new("score_plot")
                    .view_aspect(4.0)
                    .show(ui, |plot_ui| {
                        if !self.score_points.is_empty() {
                            plot_ui.line(Line::new(
                                "score",
                                PlotPoints::new(self.score_points.clone()),
                            ));

                            // Highlight current problem
                            if let Some((_, score)) = self.data.scores.get(&self.current_problem) {
                                plot_ui.points(
                                    Points::new(
                                        "current",
                                        PlotPoints::new(vec![[
                                            self.current_problem as f64,
                                            *score,
                                        ]]),
                                    )
                                    .radius(5.0)
                                    .color(egui::Color32::RED),
                                );
                            }
                        }
                    });
            });

        // Main Tree View in the center
        egui::CentralPanel::default().show(ctx, |ui| {
            if let Some(trees) = self.data.trees_by_problem.get(&self.current_problem) {
                if let Some((side, score)) = self.data.scores.get(&self.current_problem) {
                    ui.label(format!(
                        "Problem {}: {} trees | Side: {:.4} | Score: {:.4}",
                        self.current_problem,
                        trees.len(),
                        side,
                        score
                    ));

                    // Plot
                    let (min_x, min_y, max_x, max_y) = calculate_bounding_box_from_wrappers(trees);
                    let side = calculate_square_side(min_x, min_y, max_x, max_y);
                    let (cx, cy) = calculate_center(min_x, min_y, max_x, max_y);

                    Plot::new("trees_plot")
                        .allow_zoom(true)
                        .allow_drag(true)
                        .allow_scroll(false)
                        .data_aspect(1.0)
                        .show(ui, |plot_ui| {
                            // Draw bounding square
                            plot_ui.line(
                                Line::new(
                                    "bounding_square",
                                    PlotPoints::new(generate_square_boundary(cx, cy, side)),
                                )
                                .color(egui::Color32::RED)
                                .width(2.0),
                            );

                            // Draw trees
                            for (i, tree) in trees.iter().enumerate() {
                                plot_ui.polygon(
                                    EguiPolygon::new(
                                        format!("tree_{}", i),
                                        PlotPoints::new(polygon_to_plot_points(&tree.polygon)),
                                    )
                                    .fill_color(
                                        egui::Color32::from_rgb(0, 120, 0).linear_multiply(0.20),
                                    )
                                    .stroke(egui::Stroke::new(
                                        1.0,
                                        egui::Color32::from_rgb(0, 120, 0),
                                    )),
                                );
                            }
                        });
                } else {
                    ui.label(format!("No data for problem {}", self.current_problem));
                }
            } else {
                ui.label(format!("No data for problem {}", self.current_problem));
            }
        });
    }
}

#[cfg(feature = "gui")]
pub fn view_submission_interactive(csv_path: &str) -> Result<(), Box<dyn std::error::Error>> {
    log_info!("Loading submission from: {}", csv_path);
    let data = SubmissionData::from_csv(csv_path)?;
    log_info!("Total score: {:.6}", data.total_score);

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1200.0, 900.0])
            .with_title("Tree Packing Submission Viewer"),
        ..Default::default()
    };

    eframe::run_native(
        "Tree Packing Viewer",
        options,
        Box::new(|_cc| Ok(Box::new(SubmissionViewer::new(data)))),
    )?;

    Ok(())
}
