//! Graphics adapter collection.
//!
//! GPU enumeration is static (names, drivers, VRAM, type) and runs once at
//! startup. NVIDIA telemetry is dynamic and only runs when `nvidia-smi` is
//! available, so it is refreshed on a slow interval, never per frame.

use std::process::Command;

use anyhow::Result;

use super::cim::run_powershell;

#[derive(Debug, Clone, Default)]
pub struct GpuInfo {
    pub name: String,
    pub driver_version: String,
    pub adapter_ram: String,
    pub gpu_type: String,

    // NVIDIA telemetry (when available)
    pub gpu_utilization: Option<String>,
    pub memory_used: Option<String>,
    pub memory_total: Option<String>,
    pub memory_utilization: Option<String>,
    pub temperature: Option<String>,
    pub graphics_clock: Option<String>,
    pub power_usage: Option<String>,
}

/// Enumerates graphics adapters via CIM and classifies each one.
/// This is the static half of GPU collection: safe to call once.
pub fn collect_gpu_static() -> Result<Vec<GpuInfo>> {
    let output = run_powershell(
        "Get-CimInstance Win32_VideoController | \
         Select-Object Name, DriverVersion, AdapterRAM | \
         ConvertTo-Json -Compress",
    )?;

    let entries = parse_json_array(&output)?;

    Ok(entries
        .iter()
        .map(|item| {
            let name = item["Name"].as_str().unwrap_or("Unknown").to_string();

            let adapter_ram = item["AdapterRAM"]
                .as_u64()
                .filter(|bytes| *bytes > 0)
                .map(|bytes| format!("{:.2} GB", bytes as f64 / 1_073_741_824.0))
                .unwrap_or_else(|| "Unknown".to_string());

            let gpu_type = classify_gpu(&name);

            GpuInfo {
                name,
                driver_version: item["DriverVersion"]
                    .as_str()
                    .unwrap_or("Unknown")
                    .to_string(),
                adapter_ram,
                gpu_type: gpu_type.to_string(),
                ..Default::default()
            }
        })
        .collect())
}

/// Layers live NVIDIA telemetry (utilization, temperature, clocks, power,
/// VRAM usage) onto the enumerated adapters. No-ops when `nvidia-smi` is
/// missing or reports nothing for an adapter, so Intel/AMD GPUs are left
/// untouched. Safe to call periodically.
pub fn refresh_gpu_telemetry(gpus: &mut [GpuInfo]) {
    let Some(telemetry) = read_nvidia_telemetry() else {
        return;
    };

    for gpu in gpus.iter_mut() {
        let Some(sample) = telemetry.get(gpu.name.as_str()) else {
            continue;
        };

        gpu.gpu_utilization = sample.gpu_utilization.clone();
        gpu.memory_used = sample.memory_used.clone();
        gpu.memory_total = sample.memory_total.clone();
        gpu.memory_utilization = sample.memory_utilization.clone();
        gpu.temperature = sample.temperature.clone();
        gpu.graphics_clock = sample.graphics_clock.clone();
        gpu.power_usage = sample.power_usage.clone();

        if let Some(driver) = &sample.driver_version {
            gpu.driver_version = driver.clone();
        }

        if let Some(memory) = &sample.memory_total {
            gpu.adapter_ram = memory.clone();
        }
    }
}

fn classify_gpu(name: &str) -> &'static str {
    let lowered = name.to_lowercase();

    if lowered.contains("nvidia") {
        "Dedicated GPU"
    } else if lowered.contains("intel") {
        "Integrated GPU"
    } else if lowered.contains("amd") {
        "AMD GPU"
    } else {
        "Unknown"
    }
}

struct NvSample {
    driver_version: Option<String>,
    gpu_utilization: Option<String>,
    memory_used: Option<String>,
    memory_total: Option<String>,
    memory_utilization: Option<String>,
    temperature: Option<String>,
    graphics_clock: Option<String>,
    power_usage: Option<String>,
}

/// Reads `nvidia-smi` once and returns samples keyed by GPU name.
fn read_nvidia_telemetry() -> Option<std::collections::HashMap<String, NvSample>> {
    let output = Command::new("nvidia-smi")
        .args([
            "--query-gpu=name,driver_version,memory.total,memory.used,utilization.gpu,utilization.memory,temperature.gpu,clocks.current.graphics,power.draw",
            "--format=csv,noheader,nounits",
        ])
        .output()
        .ok()?;

    if !output.status.success() {
        return None;
    }

    let text = String::from_utf8_lossy(&output.stdout);

    let mut samples = std::collections::HashMap::new();

    for line in text.lines() {
        let fields: Vec<&str> = line.split(',').map(str::trim).collect();

        if fields.len() < 9 {
            continue;
        }

        let key = fields[0].to_string();

        samples.insert(
            key,
            NvSample {
                driver_version: available_value(fields[1]),
                memory_total: available_value(fields[2]).map(|value| format!("{value} MiB")),
                memory_used: available_value(fields[3]).map(|value| format!("{value} MiB")),
                gpu_utilization: available_value(fields[4]).map(|value| format!("{value}%")),
                memory_utilization: available_value(fields[5]).map(|value| format!("{value}%")),
                temperature: available_value(fields[6]).map(|value| format!("{value} °C")),
                graphics_clock: available_value(fields[7]).map(|value| format!("{value} MHz")),
                power_usage: available_value(fields[8]).map(|value| format!("{value} W")),
            },
        );
    }

    Some(samples)
}

fn parse_json_array(output: &str) -> Result<Vec<serde_json::Value>> {
    if output.is_empty() {
        return Ok(Vec::new());
    }

    let value: serde_json::Value = serde_json::from_str(output)?;

    Ok(match value {
        serde_json::Value::Array(items) => items,
        value => vec![value],
    })
}

fn available_value(value: &str) -> Option<String> {
    let value = value.trim();

    if value.is_empty()
        || value.eq_ignore_ascii_case("n/a")
        || value.eq_ignore_ascii_case("[n/a]")
        || value.eq_ignore_ascii_case("unknown")
    {
        None
    } else {
        Some(value.to_string())
    }
}
