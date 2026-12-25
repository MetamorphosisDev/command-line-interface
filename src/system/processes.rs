//! Process collection backed by sysinfo.
//!
//! Two refresh cadences are offered:
//!
//! - `refresh_processes` — the slow path (every ~5 s). Requests exe and
//!   command line with `OnlyIfNotSet` so they are read once and cached.
//! - `refresh_processes_light` — the fast path (per frame). CPU and memory
//!   only, which are cheap to re-read.

use sysinfo::{Pid, ProcessRefreshKind, ProcessesToUpdate, System, UpdateKind};

use crate::utils::format::format_bytes;

/// One row of the process table, as consumed by the UI.
#[derive(Debug, Clone)]
pub struct ProcessEntry {
    pub pid: Pid,
    pub name: String,
    pub cpu: f32,
    pub memory: u64,
    pub memory_text: String,
}

/// The set of refresh fields needed for a full process table.
pub fn process_refresh_kind() -> ProcessRefreshKind {
    ProcessRefreshKind::nothing()
        .with_memory()
        .with_cpu()
        .with_exe(UpdateKind::OnlyIfNotSet)
        .with_cmd(UpdateKind::OnlyIfNotSet)
}

/// Refreshes the process list with the full field set and returns the top
/// `limit` entries sorted by CPU usage.
pub fn refresh_processes(system: &mut System, limit: usize) -> Vec<ProcessEntry> {
    system.refresh_processes_specifics(ProcessesToUpdate::All, true, process_refresh_kind());

    collect_entries(system, limit)
}

/// Refreshes CPU/memory for the existing process table only. Cheaper, and
/// suitable for the per-frame cadence once the list is populated.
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
