use std::time::{Instant, Duration};
use serde::{Deserialize, Serialize};
use log::{info, warn, error};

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

pub struct TelemetryReceiver {
    last_packet_id: u32,
    missed_packets: Vec<u32>,
    reception_times: Vec<Instant>,
    packet_count: u32,
}

impl TelemetryReceiver {
    pub fn new() -> Self {
        Self {
            last_packet_id: 0,
            missed_packets: Vec::new(),
            reception_times: Vec::new(),
            packet_count: 0,
        }
    }

    pub fn process_packet(&mut self, packet: TelemetryPacket) -> Result<(), String> {
        let reception_time = Instant::now();
        self.reception_times.push(reception_time);

        // Check for missing packets
        if packet.packet_id != self.last_packet_id + 1 && self.last_packet_id != 0 {
            for missed_id in (self.last_packet_id + 1)..packet.packet_id {
                self.missed_packets.push(missed_id);
                warn!("Missing packet detected: {}", missed_id);
            }
        }

        self.last_packet_id = packet.packet_id;
        self.packet_count += 1;

        info!("Processed packet {} - Temp: {}°C, Battery: {}V",
              packet.packet_id, packet.sensor_data.temperature,
              packet.sensor_data.battery_voltage);

        Ok(())
    }
}