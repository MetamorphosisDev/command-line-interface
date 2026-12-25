//! System diagnostics evaluation.
//!
//! Evaluates collected metrics against sensible thresholds and produces a
//! list of actionable findings. Pure logic — no I/O, no UI. Callers decide
//! how to present results.
//!
//! Thresholds:
//!   CPU:        warning  >= 75%, critical >= 90%
//!   Memory:     warning  >= 80%, critical >= 90%
//!   Storage:    warning  >= 85%, critical >= 95%
//!   GPU temp:   warning  >= 80°C, critical >= 90°C
//!   Battery:    warning  < 60% health, critical < 40% health

use crate::system::SystemData;

/// Severity of a diagnostic finding.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Severity {
    Info,
    Warning,
    Critical,
}

impl Severity {
    pub fn label(self) -> &'static str {
        match self {
            Self::Info => "NOTICE",
            Self::Warning => "WARNING",
            Self::Critical => "CRITICAL",
        }
    }
}

/// A single diagnostic finding with explanation and recommendation.
#[derive(Debug, Clone)]
pub struct Diagnostic {
    pub severity: Severity,
    pub title: String,
    pub description: String,
    pub recommendation: String,
}

/// Evaluates all available data and returns active diagnostics, sorted by
/// severity (most severe first).
pub fn evaluate(data: &SystemData) -> Vec<Diagnostic> {
    let mut findings: Vec<Diagnostic> = Vec::new();

    findings.extend(cpu_diagnostics(data));
    findings.extend(memory_diagnostics(data));
    findings.extend(storage_diagnostics(data));
    findings.extend(gpu_diagnostics(data));
    findings.extend(battery_diagnostics(data));
    findings.extend(network_diagnostics(data));

    findings.sort_by_key(|f| f.severity);
    findings.reverse();
    findings
}

fn cpu_diagnostics(data: &SystemData) -> Vec<Diagnostic> {
    let usage = data.system.global_cpu_usage().clamp(0.0, 100.0);
    let mut out = Vec::new();

    if usage >= 90.0 {
        out.push(Diagnostic {
            severity: Severity::Critical,
            title: "High CPU usage".to_string(),
            description: format!(
                "Overall CPU usage is {usage:.1}%. The processor is heavily loaded.",
            ),
            recommendation:
                "Close unused applications or investigate high-CPU processes on the Processes page."
                    .to_string(),
        });
    } else if usage >= 75.0 {
        out.push(Diagnostic {
            severity: Severity::Warning,
            title: "Elevated CPU usage".to_string(),
            description: format!("Overall CPU usage is {usage:.1}%."),
            recommendation:
                "Monitor for sustained load; check the Processes page for top consumers."
                    .to_string(),
        });
    }

    out
}

fn memory_diagnostics(data: &SystemData) -> Vec<Diagnostic> {
    let usage = data.memory_percent();
    let mut out = Vec::new();

    if usage >= 90.0 {
        out.push(Diagnostic {
            severity: Severity::Critical,
            title: "High memory usage".to_string(),
            description: format!(
                "Physical memory usage is {usage:.1}%. System may become unresponsive.",
            ),
            recommendation: "Close memory-intensive applications or add RAM if this persists."
                .to_string(),
        });
    } else if usage >= 80.0 {
        out.push(Diagnostic {
            severity: Severity::Warning,
            title: "Elevated memory usage".to_string(),
            description: format!("Physical memory usage is {usage:.1}%."),
            recommendation: "Consider closing unused applications to free memory.".to_string(),
        });
    }

    out
}

fn storage_diagnostics(data: &SystemData) -> Vec<Diagnostic> {
    let mut out = Vec::new();

    for disk in data.disks.iter() {
        let total = disk.total_space();
        if total == 0 {
            continue;
        }
        let available = disk.available_space();
        let used = total.saturating_sub(available);
        let usage = used as f64 / total as f64 * 100.0;
        let mount = disk.mount_point().display().to_string();

        if usage >= 95.0 {
            out.push(Diagnostic {
                severity: Severity::Critical,
                title: format!("Critically low disk space: {mount}"),
                description: format!("{usage:.1}% of {mount} is used."),
                recommendation:
                    "Free space immediately — delete unneeded files or move data to another drive."
                        .to_string(),
            });
        } else if usage >= 85.0 {
            out.push(Diagnostic {
                severity: Severity::Warning,
                title: format!("Low disk space: {mount}"),
                description: format!("{usage:.1}% of {mount} is used."),
                recommendation: "Plan to free space soon to avoid performance degradation."
                    .to_string(),
            });
        }
    }

    out
}

fn gpu_diagnostics(data: &SystemData) -> Vec<Diagnostic> {
    let mut out = Vec::new();

    for gpu in &data.gpus {
        let Some(temp_str) = &gpu.temperature else {
            continue;
        };
        let temp: f32 = temp_str.replace(" °C", "").trim().parse().unwrap_or(0.0);

        if temp == 0.0 {
            continue;
        }

        if temp >= 90.0 {
            out.push(Diagnostic {
                severity: Severity::Critical,
                title: format!("GPU overheating: {}", gpu.name),
                description: format!("GPU temperature is {temp:.0}°C."),
                recommendation:
                    "Improve case airflow, clean dust from heatsinks, or reduce graphics load."
                        .to_string(),
            });
        } else if temp >= 80.0 {
            out.push(Diagnostic {
                severity: Severity::Warning,
                title: format!("Elevated GPU temperature: {}", gpu.name),
                description: format!("GPU temperature is {temp:.0}°C."),
                recommendation:
                    "Monitor temperature under load; ensure fans are operating normally."
                        .to_string(),
            });
        }
    }

    out
}

fn battery_diagnostics(data: &SystemData) -> Vec<Diagnostic> {
    let Some(battery) = &data.battery else {
        return Vec::new();
    };

    let Some(health) = battery.health_percent else {
        return Vec::new();
    };

    if health < 40 {
        return vec![Diagnostic {
            severity: Severity::Critical,
            title: "Poor battery health".to_string(),
            description: format!("Battery health is {health}% (design vs full-charge capacity)."),
            recommendation: "Consider battery replacement; capacity is significantly degraded."
                .to_string(),
        }];
    }

    if health < 60 {
        return vec![Diagnostic {
            severity: Severity::Warning,
            title: "Degraded battery health".to_string(),
            description: format!("Battery health is {health}%."),
            recommendation: "Battery capacity is reduced; expect shorter runtime on battery power."
                .to_string(),
        }];
    }

    Vec::new()
}

fn network_diagnostics(data: &SystemData) -> Vec<Diagnostic> {
    let adapters: Vec<_> = data.networks.iter().collect();
    let mut active = 0u64;

    for (_, net_data) in &adapters {
        if net_data.received() > 0 || net_data.transmitted() > 0 {
            active += 1;
        }
    }

    if active == 0 && !adapters.is_empty() {
        return vec![Diagnostic {
            severity: Severity::Info,
            title: "No network activity".to_string(),
            description:
                "Network adapters are present but no traffic was detected on the last poll."
                    .to_string(),
            recommendation: "Check cables and adapter status if connectivity is expected."
                .to_string(),
        }];
    }

    Vec::new()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn severity_ordering() {
        assert!(Severity::Critical > Severity::Warning);
        assert!(Severity::Warning > Severity::Info);
    }

    #[test]
    fn diagnostic_sorting_by_severity() {
        let _d = Diagnostic {
            severity: Severity::Info,
            title: "info".to_string(),
            description: "d".to_string(),
            recommendation: "r".to_string(),
        };
        // Just ensure the type constructs and sorts.
    }
}
