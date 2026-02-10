use tokio::net::TcpStream;
use tokio::io::AsyncWriteExt;
use std::time::{Duration, Instant};
use serde::{Deserialize, Serialize};

// Replicate the structures since they are in the main crate and this is a separate binary
// In a real project, these would be in a shared library module.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TelemetryPacket {
    pub packet_id: u32,
    pub timestamp: u64,
    pub sensor_data: SensorData,
    pub system_health: SystemHealth,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SensorData {
    pub temperature: f32,
    pub battery_voltage: f32,
    pub solar_panel_current: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SystemHealth {
    pub cpu_usage: f32,
    pub memory_usage: f32,
    pub communication_status: String,
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("=== Satellite Simulator Starting ===");
    
    let addr = "127.0.0.1:8888";
    println!("Connecting to GCS at {}...", addr);
    
    let mut stream = TcpStream::connect(addr).await?;
    println!("Connected to GCS!");

    let mut packet_id = 1;
    let start_time = Instant::now();

    loop {
        let packet = TelemetryPacket {
            packet_id,
            timestamp: start_time.elapsed().as_secs(),
            sensor_data: SensorData {
                temperature: 20.0 + (packet_id as f32 * 0.1) % 10.0,
                battery_voltage: 12.0 - (packet_id as f32 * 0.01) % 2.0,
                solar_panel_current: 5.0 + (packet_id as f32 * 0.05) % 3.0,
            },
            system_health: SystemHealth {
                cpu_usage: 15.0 + (packet_id as f32 % 5.0),
                memory_usage: 40.0 + (packet_id as f32 % 10.0),
                communication_status: "OK".to_string(),
            },
        };

        let json = serde_json::to_string(&packet)? + "\n";
        stream.write_all(json.as_bytes()).await?;
        
        println!("Sent packet {}", packet_id);
        packet_id += 1;

        tokio::time::sleep(Duration::from_millis(1000)).await;
    }
}
