mod app;
mod config;
mod timer;
mod ui;

use std::{
    error::Error,
    io::{Stdout, stdout},
    time::{Duration, Instant},
};

use app::App;
use config::Config;
use crossterm::{
    event::{self, Event, KeyCode, KeyEventKind},
    execute,
    terminal::{EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode},
};
use ratatui::{Terminal, backend::CrosstermBackend};

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    let mut terminal = setup_terminal()?;
    let config = Config::default();
    let mut app = App::new(config);

    let mut ticker = tokio::time::interval(Duration::from_millis(250));
    let mut last_tick = Instant::now();

    loop {
        terminal.draw(|frame| ui::render(frame, &app))?;

        tokio::select! {
            _ = ticker.tick() => {
                handle_events(&mut app)?;

                if last_tick.elapsed() >= Duration::from_secs(1) {
                    last_tick = Instant::now();
                    app.handle_tick();
                }
            }
        }

        if app.should_quit() {
            break;
        }
    }

    restore_terminal(&mut terminal)?;
    Ok(())
}

fn setup_terminal() -> Result<Terminal<CrosstermBackend<Stdout>>, Box<dyn Error>> {
    enable_raw_mode()?;
    let mut stdout = stdout();
    execute!(stdout, EnterAlternateScreen)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;
    terminal.hide_cursor()?;
    Ok(terminal)
}

fn restore_terminal(
    terminal: &mut Terminal<CrosstermBackend<Stdout>>,
) -> Result<(), Box<dyn Error>> {
    terminal.show_cursor()?;
    disable_raw_mode()?;
    execute!(terminal.backend_mut(), LeaveAlternateScreen)?;
    Ok(())
}

fn handle_events(app: &mut App) -> Result<(), Box<dyn Error>> {
    while event::poll(Duration::from_millis(1))? {
        if let Event::Key(key) = event::read()? {
            if key.kind == KeyEventKind::Press {
                match key.code {
                    KeyCode::Char('q') => app.quit(),
                    KeyCode::Char('r') => app.reset(),
                    KeyCode::Char(' ') => app.toggle_or_start(),
                    _ => {}
                }
            }
        }
    }
    Ok(())
}
