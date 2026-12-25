use anyhow::Result;
use sysinfo::{Disks, Networks, System};

use super::{
    hardware::{BatteryInfo, GpuInfo, collect_battery, collect_gpu},
    platform::{PlatformInfo, collect_platform},
};

pub struct SystemData {
    pub platform: PlatformInfo,
    pub system: System,
    pub disks: Disks,
    pub networks: Networks,
    pub gpus: Vec<GpuInfo>,
    pub battery: Option<BatteryInfo>,
}

pub fn collect_system_data() -> Result<SystemData> {
    Ok(SystemData {
        platform: collect_platform(),
        system: System::new_all()?,
        disks: Disks::new_with_refreshed_list()?,
        networks: Networks::new_with_refreshed_list()?,
        gpus: collect_gpu().unwrap_or_default(),
        battery: collect_battery().ok().flatten(),
    })
}

impl SystemData {
    pub fn refresh(&mut self) {
        self.system.refresh_cpu_usage();
        self.system.refresh_memory();
        self.disks.refresh(true);
        self.networks.refresh(true);
        self.gpus = collect_gpu().unwrap_or_default();
    }
}
