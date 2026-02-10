use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum GcsCommand {
    Ping,
    ResetModule(String),
    AdjustSampleRate(u32),
    RequestStatus,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CommandPacket {
    pub command_id: u32,
    pub timestamp: u64,
    pub command: GcsCommand,
}
