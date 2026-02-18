use std::collections::HashMap;
use std::process::Command;

#[derive(Clone, Debug, Default)]
pub struct NetInfo {
    pub pid: u32,
    pub bytes_in: u64,
    pub bytes_out: u64,
}

/// Parse nettop output to get per-PID network I/O.
/// nettop -P -L 1 -J bytes_in,bytes_out outputs lines like:
///   process_name.PID, bytes_in, bytes_out
pub fn collect_network_io(pids: &[u32]) -> Vec<NetInfo> {
    if pids.is_empty() {
        return Vec::new();
    }

    let output = Command::new("nettop")
        .args(["-P", "-L", "1", "-J", "bytes_in,bytes_out", "-x"])
        .output();

    let raw = match output {
        Ok(out) => String::from_utf8_lossy(&out.stdout).to_string(),
        Err(_) => return Vec::new(),
    };

    let pid_set: std::collections::HashSet<u32> = pids.iter().copied().collect();
    let mut by_pid: HashMap<u32, NetInfo> = HashMap::new();

    for line in raw.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with("time") || line.starts_with(',') {
            continue;
        }

        // Format: "name.PID, bytes_in, bytes_out" (comma-separated)
        let parts: Vec<&str> = line.split(',').collect();
        if parts.len() < 3 {
            continue;
        }

        let name_pid = parts[0].trim();
        // Extract PID: last segment after '.'
        let pid = name_pid
            .rsplit('.')
            .next()
            .and_then(|s| s.parse::<u32>().ok());

        let pid = match pid {
            Some(p) if pid_set.contains(&p) => p,
            _ => continue,
        };

        let bytes_in: u64 = parts[1].trim().parse().unwrap_or(0);
        let bytes_out: u64 = parts[2].trim().parse().unwrap_or(0);

        let entry = by_pid.entry(pid).or_insert(NetInfo {
            pid,
            bytes_in: 0,
            bytes_out: 0,
        });
        entry.bytes_in += bytes_in;
        entry.bytes_out += bytes_out;
    }

    let mut result: Vec<NetInfo> = by_pid.into_values().collect();
    result.sort_by_key(|n| std::cmp::Reverse(n.bytes_in + n.bytes_out));
    result
}
