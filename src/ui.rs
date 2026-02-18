use ratatui::{
    Frame,
    layout::{Constraint, Direction, Layout, Rect},
    style::Style,
    text::{Line, Span},
    widgets::{Block, Borders, Cell, Gauge, Paragraph, Row, Table},
};

use crate::app::App;
use crate::theme;
use crate::util;

pub fn draw(f: &mut Frame, app: &App) {
    let size = f.area();

    // Background
    f.render_widget(
        Block::default().style(Style::default().bg(theme::base())),
        size,
    );

    // Main layout: header, body, footer
    let main_chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),  // header
            Constraint::Min(10),   // body
            Constraint::Length(3), // footer
        ])
        .split(size);

    draw_header(f, app, main_chunks[0]);
    draw_body(f, app, main_chunks[1]);
    draw_footer(f, app, main_chunks[2]);
}

fn draw_header(f: &mut Frame, app: &App, area: Rect) {
    let uptime = util::format_uptime(app.uptime_secs());
    let header = Paragraph::new(Line::from(vec![
        Span::styled("  CMON ", Style::default().fg(theme::mauve()).bold()),
        Span::styled("- Claude Monitor", Style::default().fg(theme::text())),
        Span::raw("  "),
        Span::styled(
            format!(
                "{}Uptime: {}  [q]uit",
                " ".repeat(area.width.saturating_sub(45) as usize),
                uptime
            ),
            Style::default().fg(theme::subtext0()),
        ),
    ]))
    .block(
        Block::default()
            .borders(Borders::ALL)
            .border_style(Style::default().fg(theme::surface1()))
            .style(Style::default().bg(theme::mantle())),
    );
    f.render_widget(header, area);
}

fn draw_body(f: &mut Frame, app: &App, area: Rect) {
    // Split body: left (60%) and right (40%)
    let cols = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(58), Constraint::Percentage(42)])
        .split(area);

    // Left column: processes on top, CPU history on bottom
    let left_rows = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Percentage(55), Constraint::Percentage(45)])
        .split(cols[0]);

    draw_processes(f, app, left_rows[0]);
    draw_cpu_history(f, app, left_rows[1]);

    // Right column: network, top RAM, disk+internet
    let right_rows = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(8),  // network
            Constraint::Min(6),    // top RAM consumers
            Constraint::Length(9), // disk + internet
        ])
        .split(cols[1]);

    draw_network(f, app, right_rows[0]);
    draw_top_ram(f, app, right_rows[1]);

    // Bottom-right: disk and internet side by side or stacked
    let bot_right = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Percentage(55), Constraint::Percentage(45)])
        .split(right_rows[2]);

    draw_disk(f, app, bot_right[0]);
    draw_internet(f, app, bot_right[1]);
}

fn draw_processes(f: &mut Frame, app: &App, area: Rect) {
    let header = Row::new(vec![
        Cell::from("PID").style(Style::default().fg(theme::mauve()).bold()),
        Cell::from("Name").style(Style::default().fg(theme::mauve()).bold()),
        Cell::from("CPU%").style(Style::default().fg(theme::mauve()).bold()),
        Cell::from("RAM").style(Style::default().fg(theme::mauve()).bold()),
        Cell::from("Status").style(Style::default().fg(theme::mauve()).bold()),
    ]);

    let mut rows: Vec<Row> = app
        .processes
        .iter()
        .skip(app.scroll_offset)
        .map(|p| {
            let cpu_color = if p.cpu_percent > 80.0 {
                theme::red()
            } else if p.cpu_percent > 40.0 {
                theme::peach()
            } else {
                theme::green()
            };
            Row::new(vec![
                Cell::from(p.pid.to_string()).style(Style::default().fg(theme::text())),
                Cell::from(p.name.clone()).style(Style::default().fg(theme::blue())),
                Cell::from(util::format_cpu(p.cpu_percent))
                    .style(Style::default().fg(cpu_color)),
                Cell::from(util::format_bytes(p.memory_bytes))
                    .style(Style::default().fg(theme::teal())),
                Cell::from(p.status.clone()).style(Style::default().fg(theme::subtext0())),
            ])
        })
        .collect();

    // Total row
    if !app.processes.is_empty() {
        rows.push(Row::new(vec![
            Cell::from("").style(Style::default().fg(theme::yellow())),
            Cell::from("TOTAL").style(Style::default().fg(theme::yellow()).bold()),
            Cell::from(util::format_cpu(app.total_cpu()))
                .style(Style::default().fg(theme::yellow()).bold()),
            Cell::from(util::format_bytes(app.total_memory()))
                .style(Style::default().fg(theme::yellow()).bold()),
            Cell::from(""),
        ]));
    }

    let widths = [
        Constraint::Length(8),
        Constraint::Min(12),
        Constraint::Length(8),
        Constraint::Length(10),
        Constraint::Length(10),
    ];

    let table = Table::new(rows, widths)
        .header(header)
        .block(
            Block::default()
                .title(Span::styled(
                    " PROCESSES (CPU + RAM) ",
                    Style::default().fg(theme::blue()).bold(),
                ))
                .borders(Borders::ALL)
                .border_style(Style::default().fg(theme::surface1()))
                .style(Style::default().bg(theme::base())),
        )
        .row_highlight_style(Style::default().bg(theme::surface0()));

    f.render_widget(table, area);
}

fn draw_network(f: &mut Frame, app: &App, area: Rect) {
    let header = Row::new(vec![
        Cell::from("PID").style(Style::default().fg(theme::mauve()).bold()),
        Cell::from("In").style(Style::default().fg(theme::mauve()).bold()),
        Cell::from("Out").style(Style::default().fg(theme::mauve()).bold()),
    ]);

    let mut rows: Vec<Row> = app
        .network
        .iter()
        .map(|n| {
            Row::new(vec![
                Cell::from(n.pid.to_string()).style(Style::default().fg(theme::text())),
                Cell::from(util::format_bytes(n.bytes_in))
                    .style(Style::default().fg(theme::green())),
                Cell::from(util::format_bytes(n.bytes_out))
                    .style(Style::default().fg(theme::peach())),
            ])
        })
        .collect();

    // Total row
    if !app.network.is_empty() {
        rows.push(Row::new(vec![
            Cell::from("TOTAL").style(Style::default().fg(theme::yellow()).bold()),
            Cell::from(util::format_bytes(app.total_net_in()))
                .style(Style::default().fg(theme::yellow()).bold()),
            Cell::from(util::format_bytes(app.total_net_out()))
                .style(Style::default().fg(theme::yellow()).bold()),
        ]));
    }

    let widths = [
        Constraint::Length(8),
        Constraint::Min(10),
        Constraint::Min(10),
    ];

    let table = Table::new(rows, widths)
        .header(header)
        .block(
            Block::default()
                .title(Span::styled(
                    " NETWORK I/O ",
                    Style::default().fg(theme::peach()).bold(),
                ))
                .borders(Borders::ALL)
                .border_style(Style::default().fg(theme::surface1()))
                .style(Style::default().bg(theme::base())),
        );

    f.render_widget(table, area);
}

fn draw_top_ram(f: &mut Frame, app: &App, area: Rect) {
    let mem = &app.memory;
    let used_pct = if mem.total_bytes > 0 {
        mem.used_bytes as f64 / mem.total_bytes as f64 * 100.0
    } else {
        0.0
    };

    let title = format!(
        " RAM: {} / {}  Free: {} ({:.0}% used) ",
        util::format_gb(mem.used_bytes),
        util::format_gb(mem.total_bytes),
        util::format_gb(mem.available_bytes),
        used_pct,
    );

    let ram_color = if used_pct > 90.0 {
        theme::red()
    } else if used_pct > 75.0 {
        theme::peach()
    } else {
        theme::green()
    };

    let header = Row::new(vec![
        Cell::from("Name").style(Style::default().fg(theme::mauve()).bold()),
        Cell::from("#").style(Style::default().fg(theme::mauve()).bold()),
        Cell::from("RAM").style(Style::default().fg(theme::mauve()).bold()),
    ]);

    let rows: Vec<Row> = app
        .top_ram
        .iter()
        .map(|p| {
            let name_lower = p.name.to_lowercase();
            let name_color = if name_lower == "others" {
                theme::overlay0()
            } else if name_lower.contains("claude") {
                theme::mauve()
            } else if name_lower.contains("colima")
                || name_lower.contains("docker")
                || name_lower.contains("postgres")
                || name_lower.contains("qemu")
            {
                theme::peach()
            } else {
                theme::text()
            };
            Row::new(vec![
                Cell::from(p.name.clone()).style(Style::default().fg(name_color)),
                Cell::from(p.count.to_string()).style(Style::default().fg(theme::subtext0())),
                Cell::from(util::format_gb(p.memory_bytes))
                    .style(Style::default().fg(theme::teal())),
            ])
        })
        .collect();

    let widths = [
        Constraint::Min(14),
        Constraint::Length(4),
        Constraint::Length(10),
    ];

    let table = Table::new(rows, widths)
        .header(header)
        .block(
            Block::default()
                .title(Span::styled(title, Style::default().fg(ram_color).bold()))
                .borders(Borders::ALL)
                .border_style(Style::default().fg(theme::surface1()))
                .style(Style::default().bg(theme::base())),
        );

    f.render_widget(table, area);
}

fn draw_cpu_history(f: &mut Frame, app: &App, area: Rect) {
    let cpu = &app.cpu_info;
    let cpu_color = if cpu.global_usage > 85.0 {
        theme::red()
    } else if cpu.global_usage > 60.0 {
        theme::peach()
    } else {
        theme::green()
    };
    let title = format!(
        " CPU: {:.1}%  ({} cores) ",
        cpu.global_usage, cpu.core_count,
    );

    let block = Block::default()
        .title(Span::styled(title, Style::default().fg(cpu_color).bold()))
        .borders(Borders::ALL)
        .border_style(Style::default().fg(theme::surface1()))
        .style(Style::default().bg(theme::base()));

    let inner = block.inner(area);
    f.render_widget(block, area);

    // Build sparkline-style bars for each process + aggregate
    let mut lines: Vec<Line> = Vec::new();

    // Per-process sparklines
    for proc in &app.processes {
        if let Some(history) = app.cpu_history.get(&proc.pid) {
            let sparkline = render_sparkline(history, inner.width.saturating_sub(22) as usize);
            lines.push(Line::from(vec![
                Span::styled(
                    format!("  {:>6}: ", proc.pid),
                    Style::default().fg(theme::subtext0()),
                ),
                Span::styled(sparkline, Style::default().fg(theme::blue())),
            ]));
        }
    }

    // Aggregate
    if !app.aggregate_cpu_history.is_empty() {
        let sparkline = render_sparkline(
            &app.aggregate_cpu_history,
            inner.width.saturating_sub(22) as usize,
        );
        lines.push(Line::from(vec![
            Span::styled("   Total: ", Style::default().fg(theme::yellow()).bold()),
            Span::styled(sparkline, Style::default().fg(theme::yellow())),
        ]));
    }

    if lines.is_empty() {
        lines.push(Line::from(Span::styled(
            "  No Claude processes detected",
            Style::default().fg(theme::overlay0()),
        )));
    }

    let paragraph = Paragraph::new(lines);
    f.render_widget(paragraph, inner);
}

fn render_sparkline(data: &[f32], width: usize) -> String {
    let bars = ['▁', '▂', '▃', '▄', '▅', '▆', '▇', '█'];
    let max_val = data.iter().cloned().fold(100.0_f32, f32::max);

    let start = if data.len() > width {
        data.len() - width
    } else {
        0
    };

    let mut result = String::with_capacity(width);
    for &val in &data[start..] {
        let normalized = (val / max_val).clamp(0.0, 1.0);
        let idx = (normalized * 7.0) as usize;
        result.push(bars[idx.min(7)]);
    }

    // Pad with empty bars if data is shorter than width
    while result.chars().count() < width {
        result.insert(0, '▁');
    }

    result
}

fn draw_disk(f: &mut Frame, app: &App, area: Rect) {
    let block = Block::default()
        .title(Span::styled(
            " DISK / SSD ",
            Style::default().fg(theme::teal()).bold(),
        ))
        .borders(Borders::ALL)
        .border_style(Style::default().fg(theme::surface1()))
        .style(Style::default().bg(theme::base()));

    let inner = block.inner(area);
    f.render_widget(block, area);

    let disk = &app.disk;
    let used = disk.total_bytes.saturating_sub(disk.free_bytes);
    let pct = if disk.total_bytes > 0 {
        (used as f64 / disk.total_bytes as f64 * 100.0) as u16
    } else {
        0
    };
    let free_pct = if disk.total_bytes > 0 {
        disk.free_bytes as f64 / disk.total_bytes as f64 * 100.0
    } else {
        0.0
    };

    // Layout within the disk panel
    let disk_layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(1), // Total
            Constraint::Length(1), // Free
            Constraint::Length(1), // ~/.claude
            Constraint::Length(1), // spacer
            Constraint::Length(1), // gauge
        ])
        .split(inner);

    let total_line = Paragraph::new(Line::from(vec![
        Span::styled("  Total:  ", Style::default().fg(theme::subtext0())),
        Span::styled(
            util::format_bytes(disk.total_bytes),
            Style::default().fg(theme::text()),
        ),
    ]));

    let free_line = Paragraph::new(Line::from(vec![
        Span::styled("  Free:   ", Style::default().fg(theme::subtext0())),
        Span::styled(
            format!("{} ({:.1}%)", util::format_bytes(disk.free_bytes), free_pct),
            Style::default().fg(theme::green()),
        ),
    ]));

    let claude_line = Paragraph::new(Line::from(vec![
        Span::styled("  ~/.claude: ", Style::default().fg(theme::subtext0())),
        Span::styled(
            util::format_bytes(disk.claude_dir_bytes),
            Style::default().fg(theme::mauve()),
        ),
    ]));

    f.render_widget(total_line, disk_layout[0]);
    f.render_widget(free_line, disk_layout[1]);
    f.render_widget(claude_line, disk_layout[2]);

    let gauge_color = if pct > 90 {
        theme::red()
    } else if pct > 75 {
        theme::peach()
    } else {
        theme::blue()
    };

    let gauge = Gauge::default()
        .gauge_style(Style::default().fg(gauge_color).bg(theme::surface0()))
        .percent(pct)
        .label(Span::styled(
            format!("{}%", pct),
            Style::default().fg(theme::text()),
        ));

    f.render_widget(gauge, disk_layout[4]);
}

fn draw_internet(f: &mut Frame, app: &App, area: Rect) {
    let block = Block::default()
        .title(Span::styled(
            " INTERNET SPEED ",
            Style::default().fg(theme::lavender()).bold(),
        ))
        .borders(Borders::ALL)
        .border_style(Style::default().fg(theme::surface1()))
        .style(Style::default().bg(theme::base()));

    let inner = block.inner(area);
    f.render_widget(block, area);

    let inet = &app.internet;

    let layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(1),
            Constraint::Length(1),
            Constraint::Length(1),
            Constraint::Length(1),
        ])
        .split(inner);

    let dl_line = Paragraph::new(Line::from(vec![
        Span::styled("  ↓ Down: ", Style::default().fg(theme::subtext0())),
        Span::styled(
            util::format_rate(inet.download_bytes_sec),
            Style::default().fg(theme::green()),
        ),
    ]));

    let ul_line = Paragraph::new(Line::from(vec![
        Span::styled("  ↑ Up:   ", Style::default().fg(theme::subtext0())),
        Span::styled(
            util::format_rate(inet.upload_bytes_sec),
            Style::default().fg(theme::peach()),
        ),
    ]));

    let total_dl = Paragraph::new(Line::from(vec![
        Span::styled("  Total ↓ ", Style::default().fg(theme::overlay0())),
        Span::styled(
            util::format_bytes(inet.total_received),
            Style::default().fg(theme::subtext0()),
        ),
        Span::styled("  ↑ ", Style::default().fg(theme::overlay0())),
        Span::styled(
            util::format_bytes(inet.total_transmitted),
            Style::default().fg(theme::subtext0()),
        ),
    ]));

    f.render_widget(dl_line, layout[0]);
    f.render_widget(ul_line, layout[1]);
    if layout.len() > 2 {
        f.render_widget(total_dl, layout[3]);
    }
}

fn draw_footer(f: &mut Frame, app: &App, area: Rect) {
    let now = chrono::Local::now().format("%H:%M:%S").to_string();
    let proc_count = app.processes.len();

    let footer = Paragraph::new(Line::from(vec![
        Span::styled("  Last refresh: ", Style::default().fg(theme::subtext0())),
        Span::styled(&now, Style::default().fg(theme::text())),
        Span::styled("  |  Tick #", Style::default().fg(theme::subtext0())),
        Span::styled(
            app.tick_count.to_string(),
            Style::default().fg(theme::text()),
        ),
        Span::styled("  |  Processes: ", Style::default().fg(theme::subtext0())),
        Span::styled(
            proc_count.to_string(),
            Style::default().fg(if proc_count > 0 {
                theme::green()
            } else {
                theme::overlay0()
            }),
        ),
        Span::styled(
            "  |  'q' quit  'r' refresh  ↑↓ scroll",
            Style::default().fg(theme::overlay0()),
        ),
    ]))
    .block(
        Block::default()
            .borders(Borders::ALL)
            .border_style(Style::default().fg(theme::surface1()))
            .style(Style::default().bg(theme::mantle())),
    );
    f.render_widget(footer, area);
}
