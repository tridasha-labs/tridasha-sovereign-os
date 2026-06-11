use sysinfo::{System, SystemExt, ProcessExt};
use serde::{Serialize, Deserialize};
use std::time::Instant;
use std::process::Command;

#[derive(Serialize, Deserialize)]
struct BenchmarkResult {
    os: String,
    startup_sec: f64,
    avg_latency_ms: f64,
    idle_ram_mib: u64,
    cpu_pct: f32,
}

fn measure_startup() -> f64 {
    let start = Instant::now();
    // Simulate launching the OS binary (here we just run a trivial command)
    let _ = Command::new("cargo")
        .arg("run")
        .arg("--release")
        .output();
    let elapsed = start.elapsed();
    elapsed.as_secs_f64()
}

fn measure_tool_latency() -> f64 {
    // Run a representative tool (e.g., git_status) a few times and average.
    let mut total = 0u128;
    let runs = 5;
    for _ in 0..runs {
        let start = Instant::now();
        let _ = Command::new("git")
            .arg("status")
            .output();
        total += start.elapsed().as_millis();
    }
    (total as f64) / (runs as f64)
}

fn main() {
    let mut sys = System::new_all();
    sys.refresh_all();
    let pid = sys.processes().keys().next().cloned();
    let idle_ram = sys.total_memory() / 1024; // KiB to MiB
    let cpu = sys.global_cpu_info().cpu_usage();

    let result = BenchmarkResult {
        os: std::env::consts::OS.to_string(),
        startup_sec: measure_startup(),
        avg_latency_ms: measure_tool_latency(),
        idle_ram_mib: idle_ram,
        cpu_pct: cpu,
    };
    // Print JSON to stdout
    println!("{}", serde_json::to_string_pretty(&result).unwrap());
}
