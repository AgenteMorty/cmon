use sysinfo::{System, ProcessesToUpdate, ProcessRefreshKind};
use std::collections::HashMap;

#[derive(Clone, Debug)]
pub struct ProcessInfo {
    pub pid: u32,
    pub name: String,
    pub cpu_percent: f32,
    pub memory_bytes: u64,
    pub status: String,
}

#[derive(Clone, Debug, Default)]
pub struct MemoryInfo {
    pub total_bytes: u64,
    pub used_bytes: u64,
    pub available_bytes: u64,
}

/// A grouped process entry (aggregated by name) for the top RAM consumers panel.
#[derive(Clone, Debug)]
pub struct TopRamProcess {
    pub name: String,
    pub count: u32,
    pub memory_bytes: u64,
}

pub fn refresh_processes(sys: &mut System) {
    sys.refresh_processes_specifics(
        ProcessesToUpdate::All,
        true,
        ProcessRefreshKind::nothing()
            .with_cpu()
            .with_memory(),
    );
}

pub fn collect_claude_processes(sys: &System) -> Vec<ProcessInfo> {
    let mut procs: Vec<ProcessInfo> = sys
        .processes()
        .iter()
        .filter(|(_, p)| {
            let name = p.name().to_string_lossy().to_lowercase();
            name.contains("claude")
        })
        .map(|(pid, p)| ProcessInfo {
            pid: pid.as_u32(),
            name: p.name().to_string_lossy().to_string(),
            cpu_percent: p.cpu_usage(),
            memory_bytes: p.memory(),
            status: format!("{:?}", p.status()),
        })
        .collect();

    procs.sort_by(|a, b| b.cpu_percent.partial_cmp(&a.cpu_percent).unwrap_or(std::cmp::Ordering::Equal));
    procs
}

/// Collect top RAM-consuming processes, grouped by name, sorted by total memory desc.
/// Groups all instances of the same binary together.
/// Processes with < 100 MB aggregate RAM are collapsed into "Others".
pub fn collect_top_ram_processes(sys: &System, limit: usize) -> Vec<TopRamProcess> {
    const THRESHOLD: u64 = 100 * 1024 * 1024; // 100 MB

    let mut by_name: HashMap<String, (u32, u64)> = HashMap::new();

    for p in sys.processes().values() {
        let name = p.name().to_string_lossy().to_string();
        let mem = p.memory();
        if mem == 0 {
            continue;
        }
        let entry = by_name.entry(name).or_insert((0, 0));
        entry.0 += 1;
        entry.1 += mem;
    }

    let mut visible: Vec<TopRamProcess> = Vec::new();
    let mut others_count: u32 = 0;
    let mut others_mem: u64 = 0;

    for (name, (count, memory_bytes)) in by_name {
        if memory_bytes >= THRESHOLD {
            visible.push(TopRamProcess { name, count, memory_bytes });
        } else {
            others_count += count;
            others_mem += memory_bytes;
        }
    }

    visible.sort_by(|a, b| b.memory_bytes.cmp(&a.memory_bytes));
    visible.truncate(limit.saturating_sub(1));

    if others_mem > 0 {
        visible.push(TopRamProcess {
            name: "Others".to_string(),
            count: others_count,
            memory_bytes: others_mem,
        });
    }

    visible
}

#[derive(Clone, Debug, Default)]
pub struct CpuInfo {
    pub core_count: usize,
    pub global_usage: f32,
}

pub fn collect_memory_info(sys: &mut System) -> MemoryInfo {
    sys.refresh_memory();
    MemoryInfo {
        total_bytes: sys.total_memory(),
        used_bytes: sys.used_memory(),
        available_bytes: sys.available_memory(),
    }
}

pub fn collect_cpu_info(sys: &mut System) -> CpuInfo {
    sys.refresh_cpu_usage();
    CpuInfo {
        core_count: sys.cpus().len(),
        global_usage: sys.global_cpu_usage(),
    }
}
