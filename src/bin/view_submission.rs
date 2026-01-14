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
        println!("GUI feature not enabled. Build with --features gui");
    }
    
    Ok(())
}
