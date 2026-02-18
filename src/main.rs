mod app;
mod event;
mod metrics;
mod theme;
mod ui;
mod util;

use std::io;
use std::panic;

use anyhow::Result;
use crossterm::{
    event::KeyCode,
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{backend::CrosstermBackend, Terminal};

use app::App;
use event::{poll_event, AppEvent};

fn main() -> Result<()> {
    // Install panic hook to restore terminal on crash
    let original_hook = panic::take_hook();
    panic::set_hook(Box::new(move |panic_info| {
        let _ = disable_raw_mode();
        let _ = execute!(io::stdout(), LeaveAlternateScreen);
        original_hook(panic_info);
    }));

    // Setup terminal
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    // Run app
    let result = run_app(&mut terminal);

    // Restore terminal
    disable_raw_mode()?;
    execute!(terminal.backend_mut(), LeaveAlternateScreen)?;
    terminal.show_cursor()?;

    if let Err(err) = result {
        eprintln!("Error: {err:?}");
        std::process::exit(1);
    }

    Ok(())
}

fn run_app(terminal: &mut Terminal<CrosstermBackend<io::Stdout>>) -> Result<()> {
    let mut app = App::new();

    // Initial data collection
    app.tick();

    loop {
        terminal.draw(|f| ui::draw(f, &app))?;

        match poll_event()? {
            AppEvent::Tick => {
                app.tick();
            }
            AppEvent::Quit => {
                app.running = false;
                break;
            }
            AppEvent::Key(KeyCode::Char('r')) => {
                app.tick();
            }
            AppEvent::Key(KeyCode::Up) => {
                app.scroll_up();
            }
            AppEvent::Key(KeyCode::Down) => {
                app.scroll_down();
            }
            _ => {}
        }
    }

    Ok(())
}
