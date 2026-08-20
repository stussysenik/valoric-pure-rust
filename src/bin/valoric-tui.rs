//! Valoric TUI — the terminal-first surface.
//!
//! A ratatui terminal interface over the same `valoric` kernel the GUI and CLI
//! use. Prompt → IR → emit → preview, all in the terminal. The TUI is the
//! product surface for developers who live in the shell.
//!
//!   valoric-tui                         # interactive mode
//!   valoric-tui --generate "a todo app"  # one-shot, exit after

use std::io;
use std::time::Instant;

use crossterm::event::{
    self, Event, KeyCode, KeyEvent, KeyModifiers,
};
use ratatui::{
    layout::{Constraint, Direction, Layout},
    style::{Color, Modifier, Style},
    text::{Line, Span, Text},
    widgets::{Block, Borders, List, ListItem, ListState, Paragraph, Wrap},
    Frame, Terminal,
};
use ratatui::backend::CrosstermBackend;

use valoric::gen::generate_from_prompt;
use valoric::types::{GenLength, GenScope, GenStyle, GenSettings};

/// The TUI application state.
struct App {
    /// The prompt input buffer.
    input: String,
    /// Generation settings.
    settings: GenSettings,
    /// Index into the target registry.
    target_idx: usize,
    /// Names of available targets.
    targets: Vec<&'static str>,
    /// History of generated documents: (prompt, target, rendered, stats).
    history: Vec<HistoryEntry>,
    /// Currently selected history entry for preview.
    selected: usize,
    /// Scroll offset for the preview pane.
    scroll: u16,
    /// Status message shown in the status bar.
    status: String,
    /// Whether to quit on the next event loop.
    should_quit: bool,
    /// Input mode: true = editing prompt, false = navigating.
    input_mode: bool,
}

struct HistoryEntry {
    prompt: String,
    target: String,
    rendered: String,
    stats: String,
}

impl App {
    fn new() -> Self {
        let targets = vec!["html", "wgsl", "threejs", "react", "unreal", "blender"];
        Self {
            input: String::new(),
            settings: GenSettings {
                scope: GenScope::Greenfield,
                length: GenLength::Standard,
                style: GenStyle::Clean,
            },
            target_idx: 0,
            targets,
            history: Vec::new(),
            selected: 0,
            scroll: 0,
            status: "Tab: cycle target · Enter: generate · ↑↓: navigate · q: quit".into(),
            should_quit: false,
            input_mode: true,
        }
    }

    fn current_target(&self) -> &str {
        self.targets[self.target_idx]
    }

    fn cycle_target(&mut self) {
        self.target_idx = (self.target_idx + 1) % self.targets.len();
        self.status = format!("target: {}", self.current_target());
    }

    fn generate(&mut self) {
        let prompt = self.input.trim().to_string();
        if prompt.is_empty() {
            self.status = "prompt is empty".into();
            return;
        }
        let target = self.current_target().to_string();
        let start = Instant::now();
        let ir = generate_from_prompt(&prompt, &self.settings);
        let rendered = valoric::render_with_target(&ir, &target);
        let elapsed = start.elapsed().as_millis();
        let stats = format!(
            "{} cells · {} edges · {} · {}ms",
            ir.cells.len(),
            ir.edges.len(),
            target,
            elapsed,
        );
        self.history.push(HistoryEntry {
            prompt: prompt.clone(),
            target,
            rendered,
            stats,
        });
        self.selected = self.history.len() - 1;
        self.scroll = 0;
        self.input.clear();
        self.status = format!("generated \"{}\" ({})", prompt, self.history.last().unwrap().stats);
    }

    fn save_current(&mut self) {
        if let Some(entry) = self.history.get(self.selected) {
            let ext = match entry.target.as_str() {
                "wgsl" => "wgsl",
                "threejs" => "js",
                "react" => "jsx",
                "unreal" => "ujson",
                "blender" => "py",
                _ => "html",
            };
            let path = format!("valoric-out.{ext}");
            match std::fs::write(&path, &entry.rendered) {
                Ok(_) => self.status = format!("saved → {}", path),
                Err(e) => self.status = format!("save failed: {}", e),
            }
        }
    }

    fn move_selection(&mut self, delta: isize) {
        if self.history.is_empty() {
            return;
        }
        let len = self.history.len() as isize;
        let new = (self.selected as isize + delta).rem_euclid(len) as usize;
        self.selected = new;
        self.scroll = 0;
    }
}

fn main() -> io::Result<()> {
    // One-shot mode: valoric-tui --generate "prompt"
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.len() >= 2 && args[0] == "--generate" {
        let prompt = args[1..].join(" ");
        let settings = GenSettings {
            scope: GenScope::Greenfield,
            length: GenLength::Standard,
            style: GenStyle::Clean,
        };
        let ir = generate_from_prompt(&prompt, &settings);
        let rendered = valoric::render_html(&ir);
        println!("{}", rendered);
        return Ok(());
    }

    // Interactive mode.
    crossterm::terminal::enable_raw_mode()?;
    let stdout = io::stdout();
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;
    let mut app = App::new();

    loop {
        terminal.draw(|f| draw(f, &app))?;

        if app.should_quit {
            break;
        }

        if let Event::Key(key) = event::read()? {
            handle_key(&mut app, key);
        }
    }

    crossterm::terminal::disable_raw_mode()?;
    Ok(())
}

fn handle_key(app: &mut App, key: KeyEvent) {
    // Ctrl+Q / Ctrl+C always quit.
    if key.modifiers.contains(KeyModifiers::CONTROL) && (key.code == KeyCode::Char('q') || key.code == KeyCode::Char('c')) {
        app.should_quit = true;
        return;
    }

    if app.input_mode {
        match key.code {
            KeyCode::Enter => {
                app.generate();
            }
            KeyCode::Tab => {
                app.cycle_target();
            }
            KeyCode::Esc => {
                app.input_mode = false;
                app.status = "navigation mode · j/k: move · i: insert · s: save · q: quit".into();
            }
            KeyCode::Backspace => {
                app.input.pop();
            }
            KeyCode::Char(c) => {
                app.input.push(c);
            }
            _ => {}
        }
    } else {
        // Navigation mode.
        match key.code {
            KeyCode::Char('q') | KeyCode::Esc => {
                app.should_quit = true;
            }
            KeyCode::Char('i') => {
                app.input_mode = true;
                app.status = "insert mode · Enter: generate · Tab: cycle target · Esc: navigate".into();
            }
            KeyCode::Char('j') | KeyCode::Down => {
                app.move_selection(1);
            }
            KeyCode::Char('k') | KeyCode::Up => {
                app.move_selection(-1);
            }
            KeyCode::Char('s') => {
                app.save_current();
            }
            KeyCode::Tab => {
                app.cycle_target();
            }
            _ => {}
        }
    }
}

fn draw(f: &mut Frame, app: &App) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .margin(0)
        .constraints([
            Constraint::Length(1), // title bar
            Constraint::Min(3),    // main area
            Constraint::Length(3), // input
            Constraint::Length(1), // status bar
        ])
        .split(f.area());

    // Title bar.
    let title = Span::styled(
        format!(" valoric · {}", app.current_target()),
        Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD),
    );
    f.render_widget(Paragraph::new(Line::from(title)), chunks[0]);

    // Main area: history list (left) + preview (right).
    let main = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Length(30), Constraint::Min(20)])
        .split(chunks[1]);

    // History list.
    let items: Vec<ListItem> = app
        .history
        .iter()
        .enumerate()
        .map(|(i, e)| {
            let style = if i == app.selected {
                Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD)
            } else {
                Style::default()
            };
            let label = if e.prompt.len() > 24 {
                format!("{}…", &e.prompt[..24])
            } else {
                e.prompt.clone()
            };
            ListItem::new(Span::styled(format!("{:>2}. {}", i + 1, label), style))
        })
        .collect();
    let history_list = List::new(items).block(
        Block::default()
            .title(" history ")
            .borders(Borders::ALL)
            .border_style(Style::default().fg(Color::DarkGray)),
    );
    let mut list_state = ListState::default();
    if !app.history.is_empty() {
        list_state.select(Some(app.selected));
    }
    f.render_stateful_widget(history_list, main[0], &mut list_state);

    // Preview pane.
    let preview_text = if let Some(entry) = app.history.get(app.selected) {
        let mut lines = vec![
            Line::from(Span::styled(
                format!("  {} ", entry.prompt),
                Style::default().add_modifier(Modifier::BOLD),
            )),
            Line::from(Span::styled(
                format!("  {} ", entry.stats),
                Style::default().fg(Color::Green),
            )),
            Line::from(Span::raw("")),
        ];
        for line in entry.rendered.lines() {
            lines.push(Line::from(Span::raw(line.to_string())));
        }
        Text::from(lines)
    } else {
        Text::from(vec![
            Line::from(Span::raw("")),
            Line::from(Span::styled(
                "  type a prompt and press Enter",
                Style::default().fg(Color::DarkGray),
            )),
            Line::from(Span::raw("")),
            Line::from(Span::styled(
                "  Tab: cycle target",
                Style::default().fg(Color::DarkGray),
            )),
            Line::from(Span::styled(
                "  Esc: navigation mode",
                Style::default().fg(Color::DarkGray),
            )),
            Line::from(Span::styled(
                "  s: save to file",
                Style::default().fg(Color::DarkGray),
            )),
        ])
    };
    let preview = Paragraph::new(preview_text)
        .block(
            Block::default()
                .title(" preview ")
                .borders(Borders::ALL)
                .border_style(Style::default().fg(Color::DarkGray)),
        )
        .scroll((app.scroll, 0))
        .wrap(Wrap { trim: false });
    f.render_widget(preview, main[1]);

    // Input area.
    let input_block = Block::default()
        .title(format!(" prompt [{}] ", app.targets[app.target_idx]))
        .borders(Borders::ALL)
        .border_style(if app.input_mode {
            Style::default().fg(Color::Yellow)
        } else {
            Style::default().fg(Color::DarkGray)
        });
    let input = Paragraph::new(app.input.as_str()).block(input_block);
    f.render_widget(input, chunks[2]);

    // Status bar.
    let status = Paragraph::new(Span::styled(
        format!(" {}", app.status),
        Style::default().fg(Color::White).bg(Color::DarkGray),
    ));
    f.render_widget(status, chunks[3]);
}
