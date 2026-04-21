//! Interactive viewer for a Kaggle submission CSV.
//!
//! Usage: `cargo run --release --bin view_submission -- path/to/submission.csv`.
//! The first argument defaults to `santa-2025.csv`. Requires the `gui` feature.

use treepacker::visualisation;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let csv_path = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "santa-2025.csv".to_string());

    #[cfg(feature = "gui")]
    {
        visualisation::view_submission_interactive(&csv_path)?;
    }

    #[cfg(not(feature = "gui"))]
    {
        let _ = csv_path;
        eprintln!("GUI feature not enabled. Build with --features gui");
    }

    Ok(())
}
