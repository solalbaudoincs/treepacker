use eframe::egui;
use egui_plot::{Line, Plot, PlotPoints, Polygon};
use std::sync::mpsc::Receiver;
use crate::collision_motor::configuration::Configuration;
use crate::live::LiveMessage;

pub struct TreePackerApp {
    best_config: Option<Configuration>,
    current_config: Option<Configuration>,
    scores: Vec<[f64; 2]>,
    receiver: Option<Receiver<LiveMessage>>,
    logs: Vec<String>,
    show_best: bool,
    show_current: bool,
}

impl TreePackerApp {
    pub fn new(_cc: &eframe::CreationContext<'_>, receiver: Option<Receiver<LiveMessage>>) -> Self {
        // Customize look and feel here if needed
        Self {
            best_config: None,
            current_config: None,
            scores: Vec::new(),
            receiver,
            logs: Vec::new(),
            show_best: true,
            show_current: true,
        }
    }
}

impl eframe::App for TreePackerApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // 1. Process messages
        if let Some(rx) = &self.receiver {
            while let Ok(msg) = rx.try_recv() {
                match msg {
                    LiveMessage::BestConfig(cfg) => {
                        self.best_config = Some(cfg);
                    }
                    LiveMessage::CurrentConfig(cfg) => {
                        self.current_config = Some(cfg);
                    }
                    LiveMessage::UpdateScore(iter, score) => {
                        self.scores.push([iter, score]);
                    }
                    LiveMessage::Log(text) => {
                        self.logs.push(text);
                        if self.logs.len() > 100 {
                            self.logs.remove(0);
                        }
                    }
                }
            }
        }
        
        // Repaint if we are receiving data (basic animation loop)
        // If we want smooth updates, we might want to request repaint only on new messages
        // But since we are polling in update, we need to request repaint to keep polling?
        // Better: use ctx.request_repaint() if we processed any message.
        // Or if we expect frequent updates, just request everyone.
        ctx.request_repaint();

        // 2. GUI Layout
        egui::SidePanel::left("control_panel").show(ctx, |ui| {
            ui.heading("Tree Packer GUI");
            ui.separator();

            let best_trees = self.best_config.as_ref().map(|c| c.forest.len()).unwrap_or(0);
            let current_trees = self.current_config.as_ref().map(|c| c.forest.len()).unwrap_or(0);
            ui.label(format!("Best trees: {}", best_trees));
            ui.label(format!("Current trees: {}", current_trees));
            ui.label(format!("Best score (latest): {:.4}", self.scores.last().map(|p| p[1]).unwrap_or(0.0)));

            ui.separator();
            ui.checkbox(&mut self.show_best, "Show best");
            ui.checkbox(&mut self.show_current, "Show current");
            
            ui.separator();
            ui.heading("Logs");
            egui::ScrollArea::vertical().id_salt("logs").show(ui, |ui| {
                for log in self.logs.iter().rev() {
                    ui.label(log);
                }
            });
        });

        egui::CentralPanel::default().show(ctx, |ui| {
            // Split center into Top (Packing) and Bottom (Score Graph)
            // or use specific layout
            
            egui::TopBottomPanel::bottom("score_graph")
                .resizable(true)
                .min_height(200.0)
                .show_inside(ui, |ui| {
                    ui.heading("Score Evolution");
                    Plot::new("score_plot")
                        .view_aspect(4.0)
                        .show(ui, |plot_ui| {
                            if !self.scores.is_empty() {
                                plot_ui.line(Line::new(
                                    "score",
                                    PlotPoints::new(self.scores.clone()),
                                ));
                            }
                        });
                });

            ui.heading("Packing Visualisation");
            Plot::new("packing_plot")
                .data_aspect(1.0) // Preserve 1:1 aspect ratio
                .show(ui, |plot_ui| {
                    if self.show_current {
                        if let Some(config) = &self.current_config {
                            for (i, tree) in config.forest.iter().enumerate() {
                                let pts: Vec<[f64; 2]> = tree
                                    .get_points()
                                    .iter()
                                    .map(|(x, y)| [*x, *y])
                                    .collect();

                                plot_ui.polygon(
                                    Polygon::new(
                                        format!("Current Tree {i}"),
                                        PlotPoints::new(pts.clone()),
                                    )
                                    .fill_color(egui::Color32::from_rgb(40, 80, 200).linear_multiply(0.20))
                                    .stroke(egui::Stroke::new(1.0, egui::Color32::from_rgb(40, 80, 200))),
                                );
                            }
                        }
                    }

                    if self.show_best {
                        if let Some(config) = &self.best_config {
                            for (i, tree) in config.forest.iter().enumerate() {
                                let pts: Vec<[f64; 2]> = tree
                                    .get_points()
                                    .iter()
                                    .map(|(x, y)| [*x, *y])
                                    .collect();

                                plot_ui.polygon(
                                    Polygon::new(
                                        format!("Best Tree {i}"),
                                        PlotPoints::new(pts.clone()),
                                    )
                                    .fill_color(egui::Color32::from_rgb(0, 120, 0).linear_multiply(0.20))
                                    .stroke(egui::Stroke::new(1.0, egui::Color32::from_rgb(0, 120, 0))),
                                );
                            }

                            let (min_x, min_y, max_x, max_y) = config.bounding_box();
                            let bbox_pts = vec![
                                [min_x, min_y],
                                [max_x, min_y],
                                [max_x, max_y],
                                [min_x, max_y],
                                [min_x, min_y],
                            ];
                            plot_ui.line(
                                Line::new("bbox", PlotPoints::new(bbox_pts))
                                    .color(egui::Color32::RED),
                            );
                        }
                    }
                });
        });
    }
}
