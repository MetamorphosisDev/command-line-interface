use anyhow::{Context, Result};
use std::process::Command;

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

#[derive(Debug, Clone, Default)]
pub struct BatteryInfo {
    pub name: String,
    pub charge_percent: Option<u8>,
    pub status: String,
    pub estimated_runtime: Option<u32>,
}

fn run_powershell(script: &str) -> Result<String> {
    let output = Command::new("powershell.exe")
        .args([
            "-NoProfile",
            "-NonInteractive",
            "-ExecutionPolicy",
            "Bypass",
            "-Command",
            script,
        ])
        .output()
        .context("Failed to execute PowerShell")?;

    if !output.status.success() {
        anyhow::bail!("PowerShell command failed");
    }

    Ok(String::from_utf8_lossy(&output.stdout).trim().to_string())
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

fn collect_nvidia_telemetry(gpus: &mut [GpuInfo]) {
    let output = Command::new("nvidia-smi")
        .args([
            "--query-gpu=name,driver_version,memory.total,memory.used,utilization.gpu,utilization.memory,temperature.gpu,clocks.current.graphics,power.draw",
            "--format=csv,noheader,nounits",
        ])
        .output();

    let Ok(output) = output else {
        return;
    };

    if !output.status.success() {
        return;
    }

    let output = String::from_utf8_lossy(&output.stdout);

    for line in output.lines() {
        let fields: Vec<&str> = line.split(',').map(str::trim).collect();

        if fields.len() < 9 {
            continue;
        }

        let Some(gpu) = gpus
            .iter_mut()
            .find(|gpu| gpu.name.eq_ignore_ascii_case(fields[0]))
        else {
            continue;
        };

        gpu.driver_version = fields[1].to_string();

        gpu.memory_total = available_value(fields[2]).map(|value| format!("{value} MiB"));

        gpu.memory_used = available_value(fields[3]).map(|value| format!("{value} MiB"));

        gpu.gpu_utilization = available_value(fields[4]).map(|value| format!("{value}%"));

        gpu.memory_utilization = available_value(fields[5]).map(|value| format!("{value}%"));

        gpu.temperature = available_value(fields[6]).map(|value| format!("{value} °C"));

        gpu.graphics_clock = available_value(fields[7]).map(|value| format!("{value} MHz"));

        gpu.power_usage = available_value(fields[8]).map(|value| format!("{value} W"));

        if let Some(memory) = &gpu.memory_total {
            gpu.adapter_ram = memory.clone();
        }
    }
}

pub fn collect_gpu() -> Result<Vec<GpuInfo>> {
    let output = run_powershell(
        "Get-CimInstance Win32_VideoController | \
         Select-Object Name, DriverVersion, AdapterRAM | \
         ConvertTo-Json -Compress",
    )?;

    let entries = parse_json_array(&output)?;

    let mut gpus: Vec<GpuInfo> = entries
        .iter()
        .map(|item| {
            let name = item["Name"].as_str().unwrap_or("Unknown").to_string();

            let adapter_ram = item["AdapterRAM"]
                .as_u64()
                .filter(|bytes| *bytes > 0)
                .map(|bytes| format!("{:.2} GB", bytes as f64 / 1_073_741_824.0))
                .unwrap_or_else(|| "Unknown".to_string());

            let gpu_type = if name.to_lowercase().contains("nvidia") {
                "Dedicated GPU"
            } else if name.to_lowercase().contains("intel") {
                "Integrated GPU"
            } else if name.to_lowercase().contains("amd") {
                "AMD GPU"
            } else {
                "Unknown"
            };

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
        .collect();

    // Add NVIDIA-specific telemetry when nvidia-smi is available.
    collect_nvidia_telemetry(&mut gpus);

    Ok(gpus)
}

pub fn collect_battery() -> Result<Option<BatteryInfo>> {
    let output = run_powershell(
        "Get-CimInstance Win32_Battery | \
         Select-Object Name, EstimatedChargeRemaining, BatteryStatus, \
         EstimatedRunTime | ConvertTo-Json -Compress",
    )?;

    let Some(item) = parse_json_array(&output)?.into_iter().next() else {
        return Ok(None);
    };

    let status = match item["BatteryStatus"].as_u64() {
        Some(1) => "Discharging",
        Some(2) => "AC Connected",
        Some(3) => "Fully Charged",
        Some(4) => "Low",
        Some(5) => "Critical",
        Some(6) => "Charging",
        Some(7) => "Charging (High)",
        Some(8) => "Charging (Low)",
        Some(9) => "Charging (Critical)",
        Some(10) => "Undefined",
        Some(11) => "Partially Charged",
        _ => "Unknown",
    };

    let estimated_runtime = item["EstimatedRunTime"]
        .as_u64()
        .filter(|minutes| *minutes > 0 && *minutes != 71582788)
        .and_then(|minutes| u32::try_from(minutes).ok());

    Ok(Some(BatteryInfo {
        name: item["Name"]
            .as_str()
            .unwrap_or("Laptop Battery")
            .to_string(),
        charge_percent: item["EstimatedChargeRemaining"]
            .as_u64()
            .and_then(|value| u8::try_from(value).ok()),
        status: status.to_string(),
        estimated_runtime,
    }))
}
