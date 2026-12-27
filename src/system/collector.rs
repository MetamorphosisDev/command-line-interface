use std::time::Duration;

use anyhow::Result;
use sysinfo::{Disks, MemoryRefreshKind, Networks, ProcessRefreshKind, System};

use super::{
    battery::{BatteryInfo, collect_battery},
    cim::{StaticHardware, collect_static},
    hardware::{GpuInfo, collect_gpu_static, refresh_gpu_telemetry},
    metrics::History,
    platform::{PlatformInfo, PlatformMetrics, collect_platform, collect_platform_metrics},
    processes::{ProcessEntry, refresh_processes, refresh_processes_light},
};

const HISTORY_CAPACITY: usize = 120;

const SLOW_REFRESH_INTERVAL: Duration = Duration::from_secs(5);

pub struct SystemData {
    // Static (collected once)
    pub platform: PlatformInfo,
    pub hardware: StaticHardware,
    pub gpus: Vec<GpuInfo>,

    // Fast (refreshed every frame)
    pub system: System,
    pub disks: Disks,
    pub networks: Networks,
    pub metrics: PlatformMetrics,
    pub cpu_history: History<f32>,
    pub memory_history: History<f32>,

    // Slow (refreshed every SLOW_REFRESH_INTERVAL)
    pub battery: Option<BatteryInfo>,
    pub processes: Vec<ProcessEntry>,

    slow_since: std::time::Instant,
}

pub fn collect_system_data() -> Result<SystemData> {
    let system = System::new_with_specifics(
        sysinfo::RefreshKind::nothing()
            .with_cpu(sysinfo::CpuRefreshKind::nothing().with_usage())
            .with_memory(MemoryRefreshKind::nothing().with_ram())
            .with_processes(ProcessRefreshKind::nothing().with_cpu().with_memory()),
    )?;

    let mut data = SystemData {
        platform: collect_platform(),
        hardware: collect_static().unwrap_or_default(),
        gpus: collect_gpu_static().unwrap_or_default(),
        system,
        disks: Disks::new_with_refreshed_list()?,
        networks: Networks::new_with_refreshed_list()?,
        metrics: collect_platform_metrics(),
        cpu_history: History::new(HISTORY_CAPACITY),
        memory_history: History::new(HISTORY_CAPACITY),
        battery: collect_battery().ok().flatten(),
        processes: Vec::new(),
        slow_since: std::time::Instant::now(),
    };

    // NVIDIA telemetry on first snapshot (best effort).
    refresh_gpu_telemetry(&mut data.gpus);

    // Seed the process list once so the first slow refresh has a delta.
    data.processes = refresh_processes(&mut data.system, 32);

    Ok(data)
}

impl SystemData {
    pub fn refresh_fast(&mut self) {
        self.system.refresh_cpu_usage();
        self.system
            .refresh_memory_specifics(MemoryRefreshKind::nothing().with_ram());
        self.disks.refresh(true);
        self.networks.refresh(true);
        self.metrics = collect_platform_metrics();

        self.cpu_history.push(self.system.global_cpu_usage());
        self.memory_history.push(memory_usage_percent(&self.system));
    }

    pub fn refresh_slow(&mut self) {
        self.slow_since = std::time::Instant::now();

        refresh_gpu_telemetry(&mut self.gpus);

        if let Ok(battery) = collect_battery() {
            self.battery = battery;
        }

        self.processes = refresh_processes(&mut self.system, 32);
    }

    pub fn refresh_processes_light(&mut self) {
        refresh_processes_light(&mut self.system);
    }

    pub fn slow_refresh_due(&self) -> bool {
        self.slow_since.elapsed() >= SLOW_REFRESH_INTERVAL
    }

    pub fn memory_percent(&self) -> f32 {
        memory_usage_percent(&self.system)
    }

    pub fn refresh(&mut self) {
        self.refresh_fast();

        if self.slow_refresh_due() {
            self.refresh_slow();
        }
    }
}

fn memory_usage_percent(system: &System) -> f32 {
    let total = system.total_memory();
    let used = system.used_memory();

    if total == 0 {
        return 0.0;
    }

    ((used as f64 / total as f64) * 100.0) as f32
}
