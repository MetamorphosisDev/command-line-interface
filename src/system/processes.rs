use sysinfo::{Pid, ProcessRefreshKind, ProcessesToUpdate, System, UpdateKind};

use crate::utils::format::format_bytes;

#[derive(Debug, Clone)]
pub struct ProcessEntry {
    pub pid: Pid,
    pub name: String,
    pub cpu: f32,
    pub memory: u64,
    pub memory_text: String,
}

pub fn process_refresh_kind() -> ProcessRefreshKind {
    ProcessRefreshKind::nothing()
        .with_memory()
        .with_cpu()
        .with_exe(UpdateKind::OnlyIfNotSet)
        .with_cmd(UpdateKind::OnlyIfNotSet)
}

pub fn refresh_processes(system: &mut System, limit: usize) -> Vec<ProcessEntry> {
    system.refresh_processes_specifics(ProcessesToUpdate::All, true, process_refresh_kind());

    collect_entries(system, limit)
}

pub fn refresh_processes_light(system: &mut System) {
    system.refresh_processes_specifics(
        ProcessesToUpdate::All,
        true,
        ProcessRefreshKind::nothing().with_cpu().with_memory(),
    );
}

fn collect_entries(system: &System, limit: usize) -> Vec<ProcessEntry> {
    let mut entries: Vec<ProcessEntry> = system
        .processes()
        .values()
        .map(|process| {
            let memory = process.memory();
            ProcessEntry {
                pid: process.pid(),
                name: process.name().to_string_lossy().into_owned(),
                cpu: process.cpu_usage(),
                memory,
                memory_text: format_bytes(memory),
            }
        })
        .collect();

    entries.sort_by(|a, b| b.cpu.total_cmp(&a.cpu));
    entries.truncate(limit);

    entries
}
