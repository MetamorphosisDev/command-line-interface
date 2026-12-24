use std::thread;

use anyhow::Result;
use sysinfo::{Disks, System};

pub fn run() -> Result<()> {
    let mut system = System::new_all()
        .map_err(|error| anyhow::anyhow!("Failed to initialize system information: {error:?}"))?;

    system.refresh_all();

    // CPU usage requires two refreshes with an interval.
    thread::sleep(sysinfo::MINIMUM_CPU_UPDATE_INTERVAL);
    system.refresh_cpu_usage();

    let disks = Disks::new_with_refreshed_list()
        .map_err(|error| anyhow::anyhow!("Failed to retrieve disk information: {error:?}"))?;

    println!();
    println!("  SYSTEM INFORMATION");
    println!("  ----------------------------------------");

    print_os_information();
    print_cpu_information(&system);
    print_memory_information(&system);
    print_disk_information(&disks);

    println!();
    println!("  ----------------------------------------");
    println!("  System uptime: {}", format_uptime(System::uptime()?));
    println!();

    Ok(())
}

fn print_os_information() {
    println!();
    println!("  OPERATING SYSTEM");
    println!("  ----------------------------------------");

    println!(
        "  OS             : {}",
        System::name().unwrap_or_else(|_| "Unknown".to_string())
    );
    println!(
        "  Version        : {}",
        System::os_version().unwrap_or_else(|_| "Unknown".to_string())
    );
    println!(
        "  Kernel         : {}",
        System::kernel_version().unwrap_or_else(|_| "Unknown".to_string())
    );
    println!(
        "  Hostname       : {}",
        System::host_name().unwrap_or_else(|_| "Unknown".to_string())
    );
}
fn print_cpu_information(system: &System) {
    println!();
    println!("  PROCESSOR");
    println!("  ----------------------------------------");

    if let Some(cpu) = system.cpus().first() {
        println!("  Name           : {}", cpu.brand());
        println!("  Vendor         : {}", cpu.vendor_id());
        println!("  Frequency      : {} MHz", cpu.frequency());
    } else {
        println!("  Name           : Unknown");
    }

    println!("  Logical cores  : {}", system.cpus().len());
    println!("  Usage          : {:.1}%", system.global_cpu_usage());
}

fn print_memory_information(system: &System) {
    let total = system.total_memory();
    let used = system.used_memory();
    let available = total.saturating_sub(used);

    println!();
    println!("  MEMORY");
    println!("  ----------------------------------------");
    println!("  Total          : {}", format_bytes(total));
    println!("  Used           : {}", format_bytes(used));
    println!("  Available      : {}", format_bytes(available));

    if total > 0 {
        let percentage = used as f64 / total as f64 * 100.0;
        println!("  Usage          : {:.1}%", percentage);
    }
}

fn print_disk_information(disks: &Disks) {
    println!();
    println!("  STORAGE");
    println!("  ----------------------------------------");

    if disks.is_empty() {
        println!("  No storage devices found.");
        return;
    }

    for (index, disk) in disks.iter().enumerate() {
        let total = disk.total_space();
        let available = disk.available_space();
        let used = total.saturating_sub(available);

        println!();
        println!("  Drive #{}", index + 1);
        println!("  Name           : {}", disk.name().to_string_lossy());
        println!("  Mount point    : {}", disk.mount_point().display());
        println!(
            "  File system    : {}",
            disk.file_system().to_string_lossy()
        );
        println!("  Total          : {}", format_bytes(total));
        println!("  Used           : {}", format_bytes(used));
        println!("  Available      : {}", format_bytes(available));

        if total > 0 {
            let percentage = used as f64 / total as f64 * 100.0;
            println!("  Usage          : {:.1}%", percentage);
        }
    }
}

fn format_bytes(bytes: u64) -> String {
    const UNITS: [&str; 5] = ["B", "KB", "MB", "GB", "TB"];

    let mut size = bytes as f64;
    let mut unit = 0;

    while size >= 1024.0 && unit < UNITS.len() - 1 {
        size /= 1024.0;
        unit += 1;
    }

    format!("{size:.2} {}", UNITS[unit])
}

fn format_uptime(seconds: u64) -> String {
    let days = seconds / 86_400;
    let hours = (seconds % 86_400) / 3_600;
    let minutes = (seconds % 3_600) / 60;

    format!("{days}d {hours}h {minutes}m")
}
