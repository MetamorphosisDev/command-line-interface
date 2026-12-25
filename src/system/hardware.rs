use anyhow::{Context, Result};
use std::process::Command;

#[derive(Debug, Clone, Default)]
pub struct GpuInfo {
    pub name: String,
    pub driver_version: String,
    pub adapter_ram: String,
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

pub fn collect_gpu() -> Result<Vec<GpuInfo>> {
    let output = run_powershell(
        "Get-CimInstance Win32_VideoController | \
         Select-Object Name, DriverVersion, AdapterRAM | \
         ConvertTo-Json -Compress",
    )?;

    let entries = parse_json_array(&output)?;

    Ok(entries
        .iter()
        .map(|item| {
            let adapter_ram = item["AdapterRAM"]
                .as_u64()
                .filter(|bytes| *bytes > 0)
                .map(|bytes| format!("{:.2} GB", bytes as f64 / 1_073_741_824.0))
                .unwrap_or_else(|| "Unknown".to_string());

            GpuInfo {
                name: item["Name"].as_str().unwrap_or("Unknown").to_string(),
                driver_version: item["DriverVersion"]
                    .as_str()
                    .unwrap_or("Unknown")
                    .to_string(),
                adapter_ram,
            }
        })
        .collect())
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
