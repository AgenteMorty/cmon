use sysinfo::Disks;
use std::process::Command;

#[derive(Clone, Debug, Default)]
pub struct DiskInfo {
    pub total_bytes: u64,
    pub free_bytes: u64,
    pub claude_dir_bytes: u64,
}

pub fn collect_disk_info() -> DiskInfo {
    let disks = Disks::new_with_refreshed_list();

    let mut total: u64 = 0;
    let mut free: u64 = 0;

    // Use the root mount point disk
    for disk in disks.list() {
        if disk.mount_point() == std::path::Path::new("/") {
            total = disk.total_space();
            free = disk.available_space();
            break;
        }
    }

    // If no root disk found, use the largest disk
    if total == 0 {
        for disk in disks.list() {
            if disk.total_space() > total {
                total = disk.total_space();
                free = disk.available_space();
            }
        }
    }

    let claude_dir_bytes = get_claude_dir_size();

    DiskInfo {
        total_bytes: total,
        free_bytes: free,
        claude_dir_bytes,
    }
}

fn get_claude_dir_size() -> u64 {
    let home = std::env::var("HOME").unwrap_or_default();
    let claude_dir = format!("{}/.claude", home);

    if !std::path::Path::new(&claude_dir).exists() {
        return 0;
    }

    let output = Command::new("du")
        .args(["-sk", &claude_dir])
        .output();

    match output {
        Ok(out) => {
            let text = String::from_utf8_lossy(&out.stdout);
            // du -sk outputs "SIZE_KB\tPATH"
            text.split_whitespace()
                .next()
                .and_then(|s| s.parse::<u64>().ok())
                .map(|kb| kb * 1024)
                .unwrap_or(0)
        }
        Err(_) => 0,
    }
}
