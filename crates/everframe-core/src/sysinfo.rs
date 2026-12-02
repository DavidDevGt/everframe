// SPDX-License-Identifier: MPL-2.0
use std::fs;

/// Resident set size of this process in bytes, from `/proc/self/status` (`VmRSS`).
///
/// `None` on platforms without that file. This is the OS's view of physical
/// memory currently mapped by the process (includes shared libraries, the
/// window-system client library and the Rust runtime), not just our buffers.
pub fn resident_memory_bytes() -> Option<u64> {
    let status = fs::read_to_string("/proc/self/status").ok()?;
    parse_kb_field(&status, "VmRSS:").map(|kb| kb * 1024)
}

/// Peak resident set size of this process in bytes (`VmHWM`), the high-water
/// mark since process start. Like [`resident_memory_bytes`] it is the OS's view
/// of the whole process, **not** memory allocated by the runtime.
pub fn peak_resident_memory_bytes() -> Option<u64> {
    let status = fs::read_to_string("/proc/self/status").ok()?;
    parse_kb_field(&status, "VmHWM:").map(|kb| kb * 1024)
}

fn parse_kb_field(text: &str, key: &str) -> Option<u64> {
    text.lines()
        .find_map(|l| l.strip_prefix(key))
        .and_then(|rest| rest.split_whitespace().next())
        .and_then(|n| n.parse().ok())
}

/// Hardware and OS description for benchmark reports. Fields are best effort;
/// anything that cannot be read is `"unknown"`.
#[derive(Clone, Debug)]
pub struct SystemInfo {
    /// CPU model string (from `/proc/cpuinfo`).
    pub cpu_model: String,
    /// Target architecture the binary was built for (`std::env::consts::ARCH`).
    pub arch: &'static str,
    /// Operating system family (`std::env::consts::OS`).
    pub os: &'static str,
    /// Kernel / distribution description (`/proc/version` first field set, else unknown).
    pub os_detail: String,
    /// Logical CPUs visible to the process.
    pub logical_cpus: usize,
    /// Total physical memory in MiB (`/proc/meminfo`).
    pub total_memory_mib: Option<u64>,
}

impl SystemInfo {
    /// Collects the information (reads a few `/proc` files; not for the frame path).
    pub fn collect() -> Self {
        let cpuinfo = fs::read_to_string("/proc/cpuinfo").unwrap_or_default();
        let cpu_model = ["model name", "Model", "Hardware", "cpu model"]
            .iter()
            .find_map(|key| {
                cpuinfo.lines().find_map(|l| {
                    let (k, v) = l.split_once(':')?;
                    (k.trim() == *key).then(|| v.trim().to_string())
                })
            })
            .unwrap_or_else(|| "unknown".to_string());
        let os_detail = fs::read_to_string("/proc/sys/kernel/osrelease")
            .map(|s| format!("Linux {}", s.trim()))
            .unwrap_or_else(|_| "unknown".to_string());
        let meminfo = fs::read_to_string("/proc/meminfo").unwrap_or_default();
        Self {
            cpu_model,
            arch: std::env::consts::ARCH,
            os: std::env::consts::OS,
            os_detail,
            logical_cpus: std::thread::available_parallelism().map_or(0, |n| n.get()),
            total_memory_mib: parse_kb_field(&meminfo, "MemTotal:").map(|kb| kb / 1024),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_kb_fields() {
        let t = "Name:\tx\nVmRSS:\t   1234 kB\nOther: 5\n";
        assert_eq!(parse_kb_field(t, "VmRSS:"), Some(1234));
        assert_eq!(parse_kb_field(t, "VmHWM:"), None);
        assert_eq!(parse_kb_field("VmRSS: abc kB", "VmRSS:"), None);
    }

    #[test]
    fn collect_does_not_panic() {
        let info = SystemInfo::collect();
        assert!(!info.arch.is_empty());
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn rss_available_on_linux() {
        assert!(resident_memory_bytes().is_some_and(|b| b > 0));
        let current = resident_memory_bytes();
        assert!(peak_resident_memory_bytes() >= current); // peak read second: it can only have grown
    }
}
