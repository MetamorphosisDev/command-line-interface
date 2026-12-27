use sysinfo::System;

use crate::utils::format::format_uptime;

#[derive(Debug, Clone)]
pub struct PlatformInfo {
    pub os_name: String,
    pub os_version: String,
    pub hostname: String,
    pub kernel: String,
    pub architecture: String,
}

#[derive(Debug, Clone)]
pub struct PlatformMetrics {
    pub uptime: String,
}

pub fn collect_platform() -> PlatformInfo {
    PlatformInfo {
        os_name: System::name().unwrap_or_else(|_| "Unknown".to_string()),
        os_version: System::os_version().unwrap_or_else(|_| "Unknown".to_string()),
        hostname: System::host_name().unwrap_or_else(|_| "Unknown".to_string()),
        kernel: System::kernel_version().unwrap_or_else(|_| "Unknown".to_string()),
        architecture: System::cpu_arch(),
    }
}

pub fn collect_platform_metrics() -> PlatformMetrics {
    PlatformMetrics {
        uptime: System::uptime()
            .map(format_uptime)
            .unwrap_or_else(|_| "Unknown".to_string()),
    }
}
