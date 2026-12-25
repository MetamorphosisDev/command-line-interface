//! Battery and power collection via CIM.
//!
//! Battery data changes slowly, so this runs on the slow refresh interval.
//! Missing data is reported as `None` rather than invented.

use anyhow::Result;

use super::cim::run_powershell;

#[derive(Debug, Clone, Default)]
pub struct BatteryInfo {
    pub name: String,
    pub charge_percent: Option<u8>,
    pub status: String,
    pub estimated_runtime: Option<u32>,

    // Health (only when both capacities are available)
    pub design_capacity: Option<u64>,
    pub full_charge_capacity: Option<u64>,
    /// 0-100 health estimate, `None` when it cannot be calculated.
    pub health_percent: Option<u8>,
}

pub fn collect_battery() -> Result<Option<BatteryInfo>> {
    let output = run_powershell(
        "Get-CimInstance Win32_Battery | \
         Select-Object Name, EstimatedChargeRemaining, BatteryStatus, \
         EstimatedRunTime, DesignCapacity, FullChargeCapacity | \
         ConvertTo-Json -Compress",
    )?;

    let entries = parse_json_array(&output)?;

    let Some(item) = entries.into_iter().next() else {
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

    let design_capacity = item["DesignCapacity"].as_u64().filter(|milli| *milli > 0);
    let full_charge_capacity = item["FullChargeCapacity"]
        .as_u64()
        .filter(|milli| *milli > 0);

    // Only estimate health when both capacities are valid, per spec: never
    // claim a battery is healthy just because one number exists.
    let health_percent = match (design_capacity, full_charge_capacity) {
        (Some(design), Some(full)) if design > 0 => {
            let ratio = full as f64 / design as f64;
            u8::try_from((ratio * 100.0).round() as i32).ok()
        }
        _ => None,
    };

    Ok(Some(BatteryInfo {
        name: item["Name"]
            .as_str()
            .filter(|name| !name.is_empty())
            .map(String::from)
            .unwrap_or_else(|| "Laptop Battery".to_string()),
        charge_percent: item["EstimatedChargeRemaining"]
            .as_u64()
            .and_then(|value| u8::try_from(value).ok()),
        status: status.to_string(),
        estimated_runtime,
        design_capacity,
        full_charge_capacity,
        health_percent,
    }))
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
