mod communication;
mod telemetry;
mod commands;

use communication::GcsCommHandler;
use log::info;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Initialize logging
    env_logger::init();
    info!("=== Ground Control Station Starting ===");

    // Create communication handler
    let mut gcs = GcsCommHandler::new();

    // Start listening for satellite connection
    let port = 8888;
    gcs.start_listening(port).await?;
    info!("GCS ready and listening on port {}", port);

    // Wait for and handle satellite connection
    gcs.accept_connection().await?;

    info!("=== GCS Session Ended ===");
    Ok(())
}