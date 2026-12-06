//! CLI argument and subcommand definitions for Sentry-Edge.

use clap::{Parser, Subcommand};
use std::path::PathBuf;

#[derive(Parser, Debug)]
#[command(
    name = "sentry-edge",
    author = "RMediaTech LLC <rick@rmediatech.com>",
    version = "0.1.0",
    about = "Autonomous Sovereign Edge Sentinel & Live Acoustic Telepresence Watchdog"
)]
pub struct Cli {
    /// Generate default sentry.toml starter template in OS configuration directory
    #[arg(long)]
    pub generate_config: bool,

    /// Explicit path to sentry.toml configuration file
    #[arg(short = 'c', long)]
    pub config: Option<PathBuf>,

    /// Display host platform environment and detected HAL hardware drivers
    #[arg(long)]
    pub profile: bool,

    #[command(subcommand)]
    pub command: Option<Commands>,
}

#[derive(Subcommand, Debug)]
pub enum Commands {
    /// Launch autonomous background sentinel watchdog daemon (Edge Hardware)
    Run {
        #[arg(short, long)]
        relay_url: Option<String>,

        #[arg(short, long)]
        token: Option<String>,

        #[arg(short, long)]
        label: Option<String>,

        #[arg(short, long)]
        camera: Option<String>,

        #[arg(long)]
        trigger_db: Option<f32>,
    },
    /// Launch remote operator client console (End-User / Developer Desktop)
    Client {
        #[arg(short, long)]
        relay_url: Option<String>,

        #[arg(short, long)]
        token: Option<String>,

        #[arg(short, long, default_value = "Operator Workstation")]
        operator: String,

        #[arg(short, long)]
        watch_node: Option<String>,
    },
    /// Connect instant low-latency LiveKit SFU telepresence stream
    Telepresence {
        #[arg(short, long)]
        sfu_url: Option<String>,

        #[arg(short, long, default_value = "hyperion-prime")]
        target_node: String,

        #[arg(short, long, default_value = "operator-rick")]
        operator: String,
    },
    /// Inspect hyper-meticulous nanosecond telemetry audit logs
    Logs {
        /// Number of recent records to display
        #[arg(short = 't', long, default_value = "20")]
        tail: usize,

        /// Live continuous streaming output (like tail -f)
        #[arg(short = 'f', long)]
        follow: bool,

        /// Output as raw JSONL format
        #[arg(long)]
        json: bool,

        /// Verify tamper-evident cryptographic SHA-256 hash chain
        #[arg(long)]
        verify_chain: bool,

        /// Display aggregated telemetry statistics and ambient noise trend
        #[arg(long)]
        stats: bool,

        /// Export full audit trail to destination file
        #[arg(short, long)]
        export: Option<PathBuf>,
    },
    /// Live real-time terminal audio decibel meter
    Monitor,
    /// Play attention warning siren / chime
    TestChime,
    /// Capture instant camera snapshot
    Snapshot {
        #[arg(short, long, default_value = "/dev/video0")]
        camera: String,

        #[arg(short, long)]
        output: Option<PathBuf>,
    },
    /// Generate executive multi-format security & telemetry report (HTML, JSON, JSONL, CSV, Text, Markdown)
    Report {
        /// Target export format: html (default), json, jsonl, csv, txt, md
        #[arg(short, long)]
        format: Option<String>,

        /// Destination output file path (e.g. report.html, report.json, report.csv)
        #[arg(short, long)]
        output: Option<PathBuf>,

        /// Print report directly to terminal stdout (useful for text/json/markdown)
        #[arg(long)]
        stdout: bool,
    },
    /// Inspect platform hardware profile & HAL driver mappings
    Profile,
}
