use ratatui::{
    Frame,
    layout::{Alignment, Constraint, Direction, Layout},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Gauge, Paragraph},
};

use crate::{
    app::App,
    timer::{Phase, TimerState},
};

pub fn render(frame: &mut Frame, app: &App) {
    let vertical = Layout::default()
        .direction(Direction::Vertical)
        .margin(1)
        .constraints([
            Constraint::Length(3),
            Constraint::Length(5),
            Constraint::Length(3),
            Constraint::Length(3),
        ])
        .split(frame.area());

    let phase_text = match app.timer.phase {
        Phase::Work => "Work",
        Phase::ShortBreak => "Short Break",
        Phase::LongBreak => "Long Break",
    };

    let state_text = match app.timer.state {
        TimerState::Running => "Running",
        TimerState::Paused => "Paused",
        TimerState::Stopped => "Stopped",
    };

    let header = Paragraph::new(vec![
        Line::from(Span::styled(
            format!("Mode: {}", phase_text),
            Style::default()
                .fg(Color::Cyan)
                .add_modifier(Modifier::BOLD),
        )),
        Line::from(Span::styled(
            format!("State: {}", state_text),
            Style::default().fg(Color::Gray),
        )),
    ])
    .alignment(Alignment::Center)
    .block(Block::default().borders(Borders::ALL).title("Pomodoro"));
    frame.render_widget(header, vertical[0]);

    let middle = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(65), Constraint::Percentage(35)])
        .split(vertical[1]);

    let timer_text = format_time(app.timer.remaining_secs);
    let timer_paragraph = Paragraph::new(Line::from(Span::styled(
        timer_text,
        Style::default()
            .fg(Color::Yellow)
            .add_modifier(Modifier::BOLD),
    )))
    .alignment(Alignment::Center)
    .block(Block::default().borders(Borders::ALL).title("Time Left"));
    frame.render_widget(timer_paragraph, middle[0]);

    let spinner_frames = ["|", "/", "-", "\\"];
    let spinner = spinner_frames[(app.tick_count as usize) % spinner_frames.len()];
    let next_label = match app.timer.phase {
        Phase::Work => {
            let next_is_long = (app.completed_pomodoros + 1) % app.config.long_break_every == 0;
            if next_is_long {
                "Next: Long Break"
            } else {
                "Next: Short Break"
            }
        }
        Phase::ShortBreak | Phase::LongBreak => "Next: Work",
    };

    let action_paragraph = Paragraph::new(vec![
        Line::from(Span::styled(
            format!("[{}] {}", spinner, next_label),
            Style::default()
                .fg(Color::Magenta)
                .add_modifier(Modifier::BOLD),
        )),
        Line::from(Span::styled(
            "Space = Play/Pause, r = Reset, q = Quit",
            Style::default().fg(Color::Gray),
        )),
    ])
    .alignment(Alignment::Center)
    .block(Block::default().borders(Borders::ALL).title("Action"));
    frame.render_widget(action_paragraph, middle[1]);

    let progress = app.timer.progress() as f64;
    let gauge = Gauge::default()
        .block(Block::default().borders(Borders::ALL).title("Progress"))
        .gauge_style(
            Style::default()
                .fg(Color::Green)
                .bg(Color::Black)
                .add_modifier(Modifier::BOLD),
        )
        .ratio(progress)
        .label(format!("{:.0}%", progress * 100.0));
    frame.render_widget(gauge, vertical[2]);

    let footer = Paragraph::new(vec![
        Line::from("Space: Play/Pause  •  r: Reset  •  q: Quit"),
        Line::from(format!("Completed Pomodoros: {}", app.completed_pomodoros)),
    ])
    .alignment(Alignment::Center)
    .block(Block::default().borders(Borders::ALL).title("Controls"));
    frame.render_widget(footer, vertical[3]);
}

fn format_time(seconds: u64) -> String {
    let minutes = seconds / 60;
    let secs = seconds % 60;
    format!("{:02}:{:02}", minutes, secs)
}
