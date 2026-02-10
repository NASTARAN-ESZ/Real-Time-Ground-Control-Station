use tokio::net::{TcpListener, TcpStream};
use tokio::io::{AsyncBufReadExt, BufReader};
use std::time::Instant;
use log::{info, error, warn};
use crate::telemetry::{TelemetryPacket, TelemetryReceiver};

pub struct GcsCommHandler {
    listener: Option<TcpListener>,
    telemetry_receiver: TelemetryReceiver,
}

impl GcsCommHandler {
    pub fn new() -> Self {
        Self {
            listener: None,
            telemetry_receiver: TelemetryReceiver::new(),
        }
    }

    pub async fn start_listening(&mut self, port: u16) -> Result<(), Box<dyn std::error::Error>> {
        let listener = TcpListener::bind(format!("127.0.0.1:{}", port)).await?;
        info!("GCS listening on port {}", port);
        self.listener = Some(listener);
        Ok(())
    }

    pub async fn accept_connection(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        if let Some(ref listener) = self.listener {
            info!("Waiting for satellite connection...");
            let (stream, addr) = listener.accept().await?;
            info!("Satellite connected from: {}", addr);

            // Handle the connection
            self.handle_satellite_communication(stream).await?;
        }
        Ok(())
    }

    async fn handle_satellite_communication(&mut self, stream: TcpStream) -> Result<(), Box<dyn std::error::Error>> {
        let mut reader = BufReader::new(stream);
        let mut buffer = String::new();

        info!("Starting telemetry reception...");

        loop {
            buffer.clear();
            match reader.read_line(&mut buffer).await {
                Ok(0) => {
                    warn!("Satellite connection closed");
                    break;
                }
                Ok(_) => {
                    let decode_start = Instant::now();

                    // Try to decode the telemetry packet
                    match serde_json::from_str::<TelemetryPacket>(buffer.trim()) {
                        Ok(packet) => {
                            let decode_time = decode_start.elapsed();

                            // Check 3ms decode constraint
                            if decode_time.as_millis() > 3 {
                                warn!("Decode time exceeded 3ms: {:?}", decode_time);
                            }

                            // Process the packet
                            if let Err(e) = self.telemetry_receiver.process_packet(packet) {
                                error!("Failed to process packet: {}", e);
                            }

                            info!("Packet decoded in {:?}", decode_time);
                        }
                        Err(e) => {
                            error!("Failed to decode telemetry: {}", e);
                        }
                    }
                }
                Err(e) => {
                    error!("Error reading from satellite: {}", e);
                    break;
                }
            }
        }

        Ok(())
    }
}