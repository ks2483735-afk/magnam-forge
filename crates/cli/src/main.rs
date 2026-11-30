mod app;
mod tui;
mod events;

use anyhow::Result;
use clap::Parser;

use forge_core::init_logging;

#[derive(Parser, Debug)]
#[command(author, version, about = "Magnam Forge CLI", long_about = None)]
struct Args {
    /// Model to use for single-agent chat
    #[arg(long, default_value = "google/gemini-4-hydrogen")]
    model: String,

    /// Task description
    #[arg(long)]
    task: Option<String>,
}

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt::init();
    init_logging();

    let args = Args::parse();

    // Single-agent chat mode using the connected Gemini provider via OpenAI-compatible endpoint
    let key = std::env::var("GEMINI_API_KEY")
        .or_else(|_| std::env::var("GOOGLE_API_KEY"))
        .unwrap_or_default();

    let mut app = app::App::new(args.model, args.task, key).await?;
    app.run().await?;

    Ok(())
}
