//! Centralized Windows CIM/WMI collection.
//!
//! All queries are issued from here so PowerShell is launched in a single
//! batched call instead of one process per data source. Results are cached
//! and only re-collected on a slow interval, never on every UI frame.

use std::process::Command;

use anyhow::{Context, Result};

/// Immutable hardware and firmware information that does not change at
/// runtime. Collected once at startup.
#[derive(Debug, Clone, Default)]
pub struct StaticHardware {
    pub motherboard: MotherboardInfo,
    pub bios: BiosInfo,
    pub os: OsDetail,
    pub disks: Vec<PhysicalDisk>,
    pub adapters: Vec<AdapterInfo>,
}

#[derive(Debug, Clone, Default)]
pub struct MotherboardInfo {
    pub manufacturer: String,
    pub model: String,
}

#[derive(Debug, Clone, Default)]
pub struct BiosInfo {
    pub manufacturer: String,
    pub version: String,
    pub release_date: String,
}

#[derive(Debug, Clone, Default)]
pub struct OsDetail {
    pub caption: String,
    pub version: String,
    pub build_number: String,
    pub install_date: String,
    pub system_directory: String,
    pub windows_directory: String,
}

#[derive(Debug, Clone, Default)]
pub struct PhysicalDisk {
    pub name: String,
    pub model: String,
    pub media_type: String,
    pub bus_type: String,
    pub interface_type: String,
    pub capacity: u64,
    pub size_mb: Option<u64>,
}

#[derive(Debug, Clone, Default)]
pub struct AdapterInfo {
    pub name: String,
    pub description: String,
    pub mac_address: String,
    pub link_speed: Option<u64>,
    pub is_connected: bool,
}

/// Collects all static hardware information with one batched CIM query.
///
/// Returns an empty `StaticHardware` on failure; callers keep running with
/// whatever data was available instead of aborting the whole application.
pub fn collect_static() -> Result<StaticHardware> {
    let script = r#"
$ErrorActionPreference = "SilentlyContinue"

$board = Get-CimInstance Win32_BaseBoard | Select-Object Manufacturer, Model
$system = Get-CimInstance Win32_ComputerSystem | Select-Object Manufacturer
$bios = Get-CimInstance Win32_BIOS | Select-Object Manufacturer, SMBIOSBIOSVersion, ReleaseDate
$os = Get-CimInstance Win32_OperatingSystem | Select-Object Caption, Version, BuildNumber, InstallDate, SystemDirectory, WindowsDirectory
$disks = Get-CimInstance Win32_DiskDrive | Select-Object Name, Model, MediaType, BusType, InterfaceType, Size
$adapters = Get-CimInstance Win32_NetworkAdapter | Where-Object { $_.NetCapabilities -eq "Has 802.3" } |
    Select-Object Name, Description, MacAddress, LinkSpeed, NetConnectionStatus

$result = [ordered]@{
    Motherboard = [ordered]@{ Manufacturer = $board.Manufacturer; Model = $board.Model }
    SystemManufacturer = $system.Manufacturer
    Bios = [ordered]@{
        Manufacturer = $bios.Manufacturer
        Version = $bios.SMBIOSBIOSVersion
        ReleaseDate = $bios.ReleaseDate
    }
    Os = [ordered]@{
        Caption = $os.Caption
        Version = $os.Version
        BuildNumber = $os.BuildNumber
        InstallDate = $os.InstallDate
        SystemDirectory = $os.SystemDirectory
        WindowsDirectory = $os.WindowsDirectory
    }
    Disks = @(
        $disks | ConvertTo-Json -Compress
    )
    Adapters = @(
        $adapters | ConvertTo-Json -Compress
    )
}
$result | ConvertTo-Json -Compress
"#;

    let output = run_powershell(script)?;
    let root: serde_json::Value =
        serde_json::from_str(&output).context("Failed to parse CIM collection output")?;

    let mut hardware = StaticHardware::default();

    let board = root.get("Motherboard").cloned().unwrap_or_default();
    hardware.motherboard = MotherboardInfo {
        manufacturer: board["Manufacturer"]
            .as_str()
            .map(String::from)
            .unwrap_or_default(),
        model: board["Model"]
            .as_str()
            .map(String::from)
            .unwrap_or_default(),
    };

    if hardware.motherboard.manufacturer.is_empty() {
        hardware.motherboard.manufacturer = root
            .get("SystemManufacturer")
            .and_then(|value| value.as_str())
            .map(String::from)
            .unwrap_or_default();
    }

    let bios = root.get("Bios").cloned().unwrap_or_default();
    hardware.bios = BiosInfo {
        manufacturer: bios["Manufacturer"]
            .as_str()
            .map(String::from)
            .unwrap_or_default(),
        version: bios["Version"]
            .as_str()
            .map(String::from)
            .unwrap_or_default(),
        release_date: bios["ReleaseDate"]
            .as_str()
            .map(String::from)
            .unwrap_or_default(),
    };

    let os = root.get("Os").cloned().unwrap_or_default();
    hardware.os = OsDetail {
        caption: os["Caption"].as_str().map(String::from).unwrap_or_default(),
        version: os["Version"].as_str().map(String::from).unwrap_or_default(),
        build_number: os["BuildNumber"]
            .as_str()
            .map(String::from)
            .unwrap_or_default(),
        install_date: os["InstallDate"]
            .as_str()
            .map(String::from)
            .unwrap_or_default(),
        system_directory: os["SystemDirectory"]
            .as_str()
            .map(String::from)
            .unwrap_or_default(),
        windows_directory: os["WindowsDirectory"]
            .as_str()
            .map(String::from)
            .unwrap_or_default(),
    };

    hardware.disks = parse_disk_array(root["Disks"].as_str())?;
    hardware.adapters = parse_adapter_array(root["Adapters"].as_str())?;

    Ok(hardware)
}

fn parse_disk_array(value: Option<&str>) -> Result<Vec<PhysicalDisk>> {
    let items: Vec<serde_json::Value> =
        serde_json::from_str(value.unwrap_or("[]")).unwrap_or_default();

    Ok(items
        .into_iter()
        .map(|item| PhysicalDisk {
            name: item["Name"].as_str().map(String::from).unwrap_or_default(),
            model: item["Model"].as_str().map(String::from).unwrap_or_default(),
            media_type: item["MediaType"]
                .as_str()
                .map(String::from)
                .unwrap_or_default(),
            bus_type: item["BusType"]
                .as_str()
                .map(String::from)
                .unwrap_or_default(),
            interface_type: item["InterfaceType"]
                .as_str()
                .map(String::from)
                .unwrap_or_default(),
            capacity: item["Size"].as_u64().unwrap_or(0),
            size_mb: item["Size"].as_u64().filter(|size| *size > 0),
        })
        .collect())
}

fn parse_adapter_array(value: Option<&str>) -> Result<Vec<AdapterInfo>> {
    let items: Vec<serde_json::Value> =
        serde_json::from_str(value.unwrap_or("[]")).unwrap_or_default();

    Ok(items
        .into_iter()
        .map(|item| AdapterInfo {
            name: item["Name"].as_str().map(String::from).unwrap_or_default(),
            description: item["Description"]
                .as_str()
                .map(String::from)
                .unwrap_or_default(),
            mac_address: item["MacAddress"]
                .as_str()
                .map(String::from)
                .unwrap_or_default(),
            link_speed: item["LinkSpeed"].as_u64().filter(|speed| *speed > 0),
            is_connected: item["NetConnectionStatus"].as_u64() == Some(2),
        })
        .collect())
}

/// Runs a PowerShell script and returns trimmed stdout.
pub fn run_powershell(script: &str) -> Result<String> {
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
