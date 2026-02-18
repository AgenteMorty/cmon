use std::time::Duration;
use crossterm::event::{self, Event, KeyCode, KeyModifiers};

pub enum AppEvent {
    Tick,
    Key(KeyCode),
    Quit,
    None,
}

const TICK_RATE_MS: u64 = 1500;

pub fn poll_event() -> anyhow::Result<AppEvent> {
    if event::poll(Duration::from_millis(TICK_RATE_MS))? {
        if let Event::Key(key) = event::read()? {
            return match key.code {
                KeyCode::Char('q') => Ok(AppEvent::Quit),
                KeyCode::Char('c') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                    Ok(AppEvent::Quit)
                }
                KeyCode::Char('r') => Ok(AppEvent::Key(KeyCode::Char('r'))),
                KeyCode::Up => Ok(AppEvent::Key(KeyCode::Up)),
                KeyCode::Down => Ok(AppEvent::Key(KeyCode::Down)),
                _ => Ok(AppEvent::None),
            };
        }
        Ok(AppEvent::None)
    } else {
        // Timeout = tick
        Ok(AppEvent::Tick)
    }
}
