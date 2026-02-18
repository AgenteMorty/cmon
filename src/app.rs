use std::collections::HashMap;
use sysinfo::System;
use std::time::Instant;

use crate::metrics::disk::{collect_disk_info, DiskInfo};
use crate::metrics::internet::{InternetCollector, InternetSpeed};
use crate::metrics::network::{collect_network_io, NetInfo};
use crate::metrics::process::{
    collect_claude_processes, collect_cpu_info, collect_memory_info, collect_top_ram_processes,
    refresh_processes, CpuInfo, MemoryInfo, ProcessInfo, TopRamProcess,
};

const CPU_HISTORY_LEN: usize = 60;
const DISK_REFRESH_INTERVAL: u32 = 10;

pub struct App {
    pub running: bool,
    pub tick_count: u32,
    pub start_time: Instant,
    pub processes: Vec<ProcessInfo>,
    pub top_ram: Vec<TopRamProcess>,
    pub memory: MemoryInfo,
    pub cpu_info: CpuInfo,
    pub network: Vec<NetInfo>,
    pub disk: DiskInfo,
    pub internet: InternetSpeed,
    pub cpu_history: HashMap<u32, Vec<f32>>,
    pub aggregate_cpu_history: Vec<f32>,
    pub scroll_offset: usize,
    sys: System,
    inet_collector: InternetCollector,
}

impl App {
    pub fn new() -> Self {
        let mut sys = System::new();
        // First refresh to populate baseline CPU values (sysinfo needs two refreshes)
        sys.refresh_all();

        Self {
            running: true,
            tick_count: 0,
            start_time: Instant::now(),
            processes: Vec::new(),
            top_ram: Vec::new(),
            memory: MemoryInfo::default(),
            cpu_info: CpuInfo::default(),
            network: Vec::new(),
            disk: DiskInfo::default(),
            internet: InternetSpeed::default(),
            cpu_history: HashMap::new(),
            aggregate_cpu_history: Vec::new(),
            scroll_offset: 0,
            sys,
            inet_collector: InternetCollector::new(),
        }
    }

    pub fn tick(&mut self) {
        self.tick_count += 1;

        // Refresh all processes once, then collect from snapshot
        refresh_processes(&mut self.sys);
        self.processes = collect_claude_processes(&self.sys);
        self.top_ram = collect_top_ram_processes(&self.sys, 15);
        self.memory = collect_memory_info(&mut self.sys);
        self.cpu_info = collect_cpu_info(&mut self.sys);

        // Collect network info using PIDs from processes
        let pids: Vec<u32> = self.processes.iter().map(|p| p.pid).collect();
        self.network = collect_network_io(&pids);

        // Collect internet speed
        self.internet = self.inet_collector.collect();

        // Refresh disk info less frequently
        if self.tick_count == 1 || self.tick_count.is_multiple_of(DISK_REFRESH_INTERVAL) {
            self.disk = collect_disk_info();
        }

        // Update CPU history per process
        for proc in &self.processes {
            let history = self.cpu_history.entry(proc.pid).or_default();
            history.push(proc.cpu_percent);
            if history.len() > CPU_HISTORY_LEN {
                history.remove(0);
            }
        }

        // Remove history for processes that no longer exist
        let active_pids: std::collections::HashSet<u32> =
            self.processes.iter().map(|p| p.pid).collect();
        self.cpu_history.retain(|pid, _| active_pids.contains(pid));

        // Update aggregate CPU history
        let total_cpu: f32 = self.processes.iter().map(|p| p.cpu_percent).sum();
        self.aggregate_cpu_history.push(total_cpu);
        if self.aggregate_cpu_history.len() > CPU_HISTORY_LEN {
            self.aggregate_cpu_history.remove(0);
        }
    }

    pub fn uptime_secs(&self) -> u64 {
        self.start_time.elapsed().as_secs()
    }

    pub fn total_cpu(&self) -> f32 {
        self.processes.iter().map(|p| p.cpu_percent).sum()
    }

    pub fn total_memory(&self) -> u64 {
        self.processes.iter().map(|p| p.memory_bytes).sum()
    }

    pub fn total_net_in(&self) -> u64 {
        self.network.iter().map(|n| n.bytes_in).sum()
    }

    pub fn total_net_out(&self) -> u64 {
        self.network.iter().map(|n| n.bytes_out).sum()
    }

    pub fn scroll_up(&mut self) {
        self.scroll_offset = self.scroll_offset.saturating_sub(1);
    }

    pub fn scroll_down(&mut self) {
        let max = self.processes.len().saturating_sub(1);
        if self.scroll_offset < max {
            self.scroll_offset += 1;
        }
    }
}
