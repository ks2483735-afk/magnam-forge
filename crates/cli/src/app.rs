use anyhow::Result;
use crossterm::event::{self, Event, KeyCode, KeyEventKind};
use ratatui::{
    backend::CrosstermBackend,
    layout::{Constraint, Direction, Layout},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, BorderType, Borders, Paragraph, Scrollbar, ScrollbarOrientation},
    Frame, Terminal,
};
use std::io;
use tokio::sync::mpsc;

use providers::{ChatMessage, Provider};

/// Single-agent chat app. Renders a transcript and an input line.
pub struct App {
    provider_name: String,
    model: String,
    messages: Vec<(String, String)>, // (role, content)
    input: String,
    terminal: Option<Terminal<CrosstermBackend<io::Stdout>>>,
    tx: Option<mpsc::UnboundedSender<String>>,
    pending: bool,
}

impl App {
    pub async fn new(model: String, _task: Option<String>, _api_key: String) -> Result<Self> {
        Ok(Self {
            provider_name: "stub".into(),
            model,
            messages: vec![(
                "system".into(),
                "Magnam Forge CLI ready. Type a message and press Enter.".into(),
            )],
            input: String::new(),
            terminal: None,
            tx: None,
            pending: false,
        })
    }

    pub async fn run(&mut self) -> Result<()> {
        crossterm::terminal::enable_raw_mode()?;
        let mut stdout = io::stdout();
        crossterm::execute!(stdout, crossterm::terminal::EnterAlternateScreen)?;
        let backend = CrosstermBackend::new(stdout);
        let mut terminal = Terminal::new(backend)?;
        self.terminal = Some(terminal);

        loop {
            self.render()?;

            if event::poll(std::time::Duration::from_millis(100))? {
                if let Event::Key(key) = event::read()? {
                    if key.kind != KeyEventKind::Press {
                        continue;
                    }
                    match key.code {
                        KeyCode::Char(c) => {
                            self.input.push(c);
                            self.pending = false;
                        }
                        KeyCode::Backspace => {
                            self.input.pop();
                        }
                        KeyCode::Enter => {
                            let text = std::mem::take(&mut self.input);
                            if !text.trim().is_empty() {
                                self.messages.push(("user".into(), text.clone()));
                                self.pending = true;
                                let _ = self.handle_user_input(text).await;
                            }
                        }
                        KeyCode::Esc | KeyCode::Char('q') => break,
                        KeyCode::Tab => {}
                        _ => {}
                    }
                }
            }
        }

        crossterm::execute!(io::stdout(), crossterm::terminal::LeaveAlternateScreen)?;
        crossterm::terminal::disable_raw_mode()?;
        Ok(())
    }

    async fn handle_user_input(&mut self, text: String) {
        // Stub provider: echo back with a prefix
        let response = format!("[stub] You said: {}", text);
        self.messages.push(("assistant".into(), response));
        self.pending = false;
    }

    fn render(&mut self) -> Result<()> {
        let terminal = self.terminal.as_mut().unwrap();
        terminal.draw(|f| self.ui(f))?;
        Ok(())
    }

    fn ui(&self, f: &mut Frame) {
        let chunks = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Min(1),
                Constraint::Length(3),
            ])
            .split(f.area());

        // Transcript
        let lines: Vec<Line> = self
            .messages
            .iter()
            .map(|(role, content)| {
                let style = match role.as_str() {
                    "system" => Style::default().fg(Color::Gray).add_modifier(Modifier::ITALIC),
                    "user" => Style::default().fg(Color::Cyan),
                    "assistant" => Style::default().fg(Color::Green),
                    _ => Style::default(),
                };
                Line::from(vec![
                    Span::styled(format!("[{}] ", role), style.add_modifier(Modifier::BOLD)),
                    Span::styled(content.clone(), style),
                ])
            })
            .collect();

        let transcript = Paragraph::new(lines)
            .block(
                Block::default()
                    .borders(Borders::ALL)
                    .border_type(BorderType::Rounded)
                    .title(format!("Magnam Forge — {} ({})", self.provider_name, self.model))
                    .title_style(Style::default().fg(Color::Magenta).add_modifier(Modifier::BOLD)),
            )
            .scroll((self.messages.len() as u16).saturating_sub(1));

        f.render_widget(transcript, chunks[0]);

        // Input line
        let input_style = if self.pending {
            Style::default().fg(Color::Yellow)
        } else {
            Style::default()
        };
        let input = Paragraph::new(format!("> {}", self.input))
            .style(input_style)
            .block(
                Block::default()
                    .borders(Borders::ALL)
                    .border_type(BorderType::Rounded)
                    .title("Input (Esc/q to quit)"),
            );

        f.render_widget(input, chunks[1]);
    }
}
