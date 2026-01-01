mod profiling;

use clap::Parser;
use treepacker::eval::ScoreEvaluator;
use treepacker::init::{GreedyInitializer, RandomInitializer, TiledInitializer, };
use treepacker::neighborhood::{
    AffineSqueeze, BanditNeighborhood, MoveRandomTree, NeighborhoodRegistry, Rotate, Slide, SwapTrees
};
use treepacker::solver::{SimulatedAnnealingSolver, Solver};

use treepacker::prelude::Submission;

#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
struct Args {
    /// Start N for the solver
    #[arg(short, long, default_value_t = 1)]
    start_n: usize,

    /// End N for the solver (inclusive)
    #[arg(short, long, default_value_t = 200)]
    end_n: usize,

    /// Output CSV file
    #[arg(short, long, default_value = "submission.csv")]
    output: String,

    /// Merge multiple CSV files and exit
    #[arg(long)]
    merge: Vec<String>,

    /// Max iterations for Simulated Annealing
    #[arg(short, long, default_value_t = 0)]
    iterations: usize,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = Args::parse();

    if !args.merge.is_empty() {
        println!("Merging {} files...", args.merge.len());
        let mut all_configs = Vec::new();
        for path in args.merge {
            let sub = Submission::load_csv(&path)?;
            all_configs.extend(sub.configs().clone());
        }
        // Sort by N to keep it clean
        all_configs.sort_by_key(|c| c.n);
        let submission = Submission::new(all_configs);
        submission.save_csv(&args.output)?;
        println!("Merged submission saved to {}", args.output);
        return Ok(());
    }

    let mut solver = SimulatedAnnealingSolver {
        max_iterations: args.iterations,
    };
    let evaluator = ScoreEvaluator {};
    let neighborhood = BanditNeighborhood::new(
        vec![
            (
                NeighborhoodRegistry::MoveRandomTree(MoveRandomTree::new(10, 10.0, 10.0)),
                1.0,
            ),
            (NeighborhoodRegistry::Slide(Slide::new(10, 10.0)), 1.0),
            (NeighborhoodRegistry::Rotate(Rotate::new(10.0, 10)), 1.0), 
          (NeighborhoodRegistry::SwapTrees(SwapTrees::new(10)), 1.0),
          (NeighborhoodRegistry::Squeeze(AffineSqueeze{step: 0.001}), 0.9),
        ],
        0.5,
    );

    let initializer = TiledInitializer::new(
        10, // angle_step
        10, // dy_step
        vec![0.001, 0.01], // safety_margins
    );

    let ns: Vec<usize> = (args.start_n..=args.end_n).collect();

    let configurations = Solver::<ScoreEvaluator, BanditNeighborhood, TiledInitializer>::solve(
        &mut solver,
        evaluator,
        neighborhood,
        initializer,
        ns,
    );
    let mut total_score = 0.0;
    for config in configurations.iter() {
        //println!("Configuration {}: {} trees", i, config.forest.len());
        let score = config.score();
        total_score += score;
    }
    println!("Total Score: {}", total_score);
    let submission = Submission::new(configurations);
    submission.save_csv(&args.output)
}
