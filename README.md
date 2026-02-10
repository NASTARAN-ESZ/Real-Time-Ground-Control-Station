# Real-Time Ground Control Station

This project is a prototype of a Ground Control Station (GCS) designed to handle real-time telemetry from a satellite. It is built using Rust and uses asynchronous programming to manage data reception and processing.

## Features

- Real-time telemetry reception through TCP.
- Automated packet decoding and validation.
- Missing packet detection to monitor connection quality.
- High-performance processing with a focus on low latency.
- Built-in satellite simulator for testing.

## How it works

The GCS listens on a specific network port for incoming connections from a satellite or a simulator. Once connected, it receives continuous streams of data containing sensor readings like temperature, battery voltage, and system health. The system is designed to decode each data packet quickly, typically within a few milliseconds, to ensure real-time monitoring.

## Getting Started

To run the Ground Control Station, use the following command:

```bash
cargo run
```

To test the system, you can run the included satellite simulator in a separate terminal:

```bash
cargo run --bin simulator
```

## Project Structure

- src/main.rs: The entry point that sets up the system and starts the server.
- src/communication/: Handles networking and raw data streams.
- src/telemetry/: Defines data structures and processes telemetry packets.
- src/commands/: Contains templates for sending instructions back to the satellite.
- src/bin/simulator.rs: A test script that acts as an orbiting satellite.
