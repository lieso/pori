use crossterm::event::{self, Event, KeyCode, KeyEvent};
use parversion::prelude::{ExecutionContext, ProgressEvent};
use ratatui::{
    DefaultTerminal, Frame,
    buffer::Buffer,
    layout::Rect,
    prelude::*,
    style::Stylize,
    symbols::border,
    text::{Line, Span, Text},
    widgets::{Block, Paragraph, Widget},
};
use std::io;
use std::sync::{Arc, RwLock};
use std::time::{Duration, Instant};
use tokio::sync::mpsc;

use crate::constants::HOLD_TO_REGENERATE_SECONDS;
use crate::constants::colors::{
    STATUS_BAR_INTERACTION_COLOR, STATUS_BAR_NAVIGATION_COLOR, STATUS_BAR_NAVIGATION_INPUT_COLOR,
};
use crate::content::ContentPayload;
use crate::context::Context;
use crate::loading_context::{LoadingContext, StageStatus, StageEvent};
use crate::prelude::*;
use crate::ui::UI;

const SPINNER: [&str; 4] = ["|", "/", "-", "\\"];

fn group_events(events: &[StageEvent]) -> Vec<(String, usize, u64, f64)> {
    let mut groups: Vec<(String, usize, u64, f64)> = Vec::new();
    for e in events {
        match groups.last_mut() {
            Some(last) if last.0 == e.name => {
                last.1 += 1;
                last.2 += e.tokens;
                last.3 += e.cost;
            }
            _ => groups.push((e.name.clone(), 1, e.tokens, e.cost)),
        }
    }
    groups
}

pub struct App {
    context: Context,
    ui: UI,
    exit: bool,
    tx: mpsc::UnboundedSender<ContentPayload>,
    rx: mpsc::UnboundedReceiver<ContentPayload>,
    double_tap_window: Duration,
    held_key: Option<KeyCode>,
    hold_start: Option<Instant>,
    last_press: Option<Instant>,
    double_tap_pending: bool,
    regen_triggered: bool,
    loading_context: Option<Arc<RwLock<LoadingContext>>>,
}

impl App {
    pub fn new(context: Context) -> Self {
        let (tx, rx) = mpsc::unbounded_channel();

        Self {
            context,
            ui: UI::new(),
            exit: false,
            tx,
            rx,
            double_tap_window: Duration::from_millis(350),
            held_key: None,
            hold_start: None,
            last_press: None,
            double_tap_pending: false,
            regen_triggered: false,
            loading_context: None,
        }
    }

    pub async fn run(&mut self, terminal: &mut DefaultTerminal) -> io::Result<()> {
        while !self.exit {
            terminal.draw(|frame| self.draw(frame))?;
            self.handle_events().await?;

            if let Ok(content) = self.rx.try_recv() {
                self.ui.run(content);
                self.loading_context = None;
                self.context.set_mode(Mode::Interaction);
            }
        }
        Ok(())
    }

    fn draw(&mut self, frame: &mut Frame) {
        frame.render_widget(self, frame.area());
    }

    async fn handle_events(&mut self) -> io::Result<()> {
        if event::poll(Duration::from_millis(50))?
            && let Event::Key(key_event) = event::read()?
        {
            self.handle_key_event(key_event).await;
        }

        self.process_timers();
        Ok(())
    }

    fn handle_navigation_key_event(&mut self, key_event: KeyEvent) -> Option<Action> {
        match key_event.code {
            KeyCode::Char('q') => self.exit(),
            KeyCode::Char('r') => self.on_special_key_press(KeyCode::Char('r')),
            KeyCode::Enter => self.navigate(false),
            _ => {
                self.clear_key_state();
            }
        }

        None
    }

    fn handle_navigation_input_key_event(&mut self, key_event: KeyEvent) -> Option<Action> {
        match key_event.code {
            KeyCode::Char(c) => {
                self.context.append_char(c);
            }
            KeyCode::Backspace => {
                self.context.remove_last_char();
            }
            KeyCode::Enter => {
                let url = normalize_url(&self.context.url_to_string());

                if is_valid_url(&url) {
                    self.context.set_url(url);
                    self.navigate(false);
                } else {


                    // ======================================================================================================
                    // TODO: stopgap=
                    let input = url;
                    let search_url = url::Url::parse_with_params(
                        "https://dogpile.com/search",
                        &[("q", input)],
                    )
                    .ok()?;

                    self.context.set_url(search_url.to_string());
                    self.navigate(false);
                    // ======================================================================================================



                }
            }
            _ => {}
        }

        None
    }

    fn handle_universal_key_event(&mut self, key_event: KeyEvent) -> Option<Action> {
        match key_event.code {
            KeyCode::Esc => {
                self.context.set_mode(Mode::Navigation);
            }
            KeyCode::Char('/') => {
                self.context.set_mode(Mode::NavigationInput);
            }
            _ => {}
        }

        None
    }

    async fn handle_key_event(&mut self, key_event: KeyEvent) {
        self.handle_universal_key_event(key_event);

        let action = {
            match self.context.get_mode().clone() {
                Mode::Navigation => self.handle_navigation_key_event(key_event),
                Mode::Interaction => self.ui.handle_key_event(key_event),
                Mode::NavigationInput => self.handle_navigation_input_key_event(key_event),
            }
        };

        if let Some(action) = action {
            self.handle_action(action);
        }
    }

    fn on_special_key_press(&mut self, code: KeyCode) {
        let now = Instant::now();

        if self.held_key != Some(code) {
            self.clear_key_state();
            self.held_key = Some(code);
        }

        if self.hold_start.is_none() {
            self.hold_start = Some(now);
            self.regen_triggered = false;
        }

        if self.double_tap_pending
            && let Some(last) = self.last_press
            && now.duration_since(last) > Duration::from_millis(100)
            && now.duration_since(last) <= self.double_tap_window
        {
            self.refresh();
            self.clear_key_state();
            return;
        }

        self.double_tap_pending = true;
        self.last_press = Some(now);
    }

    fn process_timers(&mut self) {
        if let Some(start) = self.hold_start
            && !self.regen_triggered
            && start.elapsed() >= Duration::from_secs(HOLD_TO_REGENERATE_SECONDS)
        {
            self.regenerate();
            self.regen_triggered = true;
            self.double_tap_pending = false;
        }

        if self.double_tap_pending
            && let Some(last) = self.last_press
            && last.elapsed() > self.double_tap_window
        {
            self.double_tap_pending = false;
            self.last_press = None;
        }
    }

    fn clear_key_state(&mut self) {
        self.held_key = None;
        self.hold_start = None;
        self.last_press = None;
        self.double_tap_pending = false;
        self.regen_triggered = false;
    }

    fn exit(&mut self) {
        self.exit = true;
    }

    fn regenerate(&mut self) {
        self.navigate(true);
    }

    fn refresh(&mut self) {
        self.navigate(false);
    }

    fn handle_action(&mut self, action: Action) {
        match action {
            Action::Open(url) => {
                self.context.set_url(url);
                self.navigate(false);
            }
            Action::OpenUsingRenderingEngine(url) => {
                self.context.open_using_system(url);
            }
        }
    }

    fn navigate(&mut self, regenerate: bool) {
        let loading_context = Arc::new(RwLock::new(LoadingContext::new()));
        self.loading_context = Some(Arc::clone(&loading_context));

        let (tx, mut rx) = mpsc::unbounded_channel();
        let execution_context = ExecutionContext::with_progress(tx);

        let loading_context_clone = Arc::clone(&loading_context);
        tokio::spawn(async move {
            while let Some(event) = rx.recv().await {
                let mut loading_context = loading_context_clone.write().unwrap();

                match event {
                    ProgressEvent::StageStart { id, parent, name } => {
                        loading_context.stage_started(&id.to_string(), parent.map(|p| p.to_string()).as_deref(), name);
                    }
                    ProgressEvent::StageDone { id } => loading_context.stage_done(&id.to_string()),
                    ProgressEvent::Event { stage, event_name, tokens, cost } => {
                        loading_context.stage_event(&stage.to_string(), event_name, tokens, cost);
                    }
                }
            }
        });

        let context_clone = self.context.clone();
        let execution_context_clone = execution_context.clone();
        let tx_clone = self.tx.clone();

        tokio::spawn(async move {
            let content_payload: ContentPayload = context_clone
                .open(execution_context_clone, regenerate)
                .await
                .expect("Could not open URL");

            tx_clone.send(content_payload).unwrap();
        });
    }
}

impl App {
    fn render_header(&mut self, area: Rect, buf: &mut Buffer) {
        let title = Line::from(" pori ".bold());
        let block = Block::bordered()
            .title(title.centered())
            .border_set(border::ROUNDED);

        let url = self.context.url_to_string();

        let search_text = if let Mode::NavigationInput = self.context.get_mode() {
            Text::from(vec![Line::from(vec![
                Span::raw("Navigate: ").white(),
                Span::raw(url),
            ])])
        } else {
            Text::from(vec![Line::from(vec![Span::raw(url)])])
        };

        Paragraph::new(search_text)
            .centered()
            .block(block)
            .render(area, buf);
    }

    fn render_body(&mut self, area: Rect, buf: &mut Buffer) {
        let Some(loading) = &self.loading_context else {
            self.ui.render(area, buf);
            return;
        };
        let ctx = loading.read().unwrap();
        let now = Instant::now();
        let spinner = SPINNER[(ctx.started.elapsed().as_millis() / 120) as usize % SPINNER.len()];

        let mut lines: Vec<Line> = vec![Line::from(Span::styled(
                "Loading page",
                Style::default().add_modifier(Modifier::BOLD).fg(Color::Magenta),
        ))];

        for stage in &ctx.stages {
            let indent = "  ".repeat(stage.depth);
            let end = stage.finished.unwrap_or(now);
            let elapsed = format!("{:.1}s", end.duration_since(stage.started).as_secs_f32());

            let (icon, icon_style) = match &stage.status {
                StageStatus::Running => (spinner, Style::default().fg(Color::Yellow)),
                StageStatus::Done => ("✓", Style::default().fg(Color::Green)),
                StageStatus::Failed(_) => ("✗", Style::default().fg(Color::Red)),
            };

            lines.push(Line::from(vec![
                    Span::raw(indent.clone()),
                    Span::styled(icon, icon_style),
                    Span::raw(" "),
                    Span::styled(stage.name.clone(), Style::default().add_modifier(Modifier::BOLD)),
                    Span::styled(
                        format!("  {elapsed}  {} tokens", stage.tokens),
                        Style::default().fg(Color::DarkGray),
                    ),
            ]));

            for (name, count, tokens, cost) in group_events(&stage.events) {
                let count = if count > 1 { format!(" x{count}") } else { String::new() };
                lines.push(Line::from(Span::styled(
                            format!("{indent}    - {name}{count}  {tokens} tokens  ${cost:.4}"),
                            Style::default().fg(Color::Gray),
                )));
            }

            if let StageStatus::Failed(msg) = &stage.status {
                lines.push(Line::from(Span::styled(
                            format!("{indent}    {msg}"),
                            Style::default().fg(Color::Red),
                )));
            }
        }

        lines.push(Line::default());
        lines.push(Line::from(Span::styled(
                    format!(
                        "Elapsed {:.1}s   Total tokens: {}   Cost: ${:.4}",
                        ctx.started.elapsed().as_secs_f32(),
                        ctx.total_tokens,
                        ctx.total_cost,
                    ),
                    Style::default().add_modifier(Modifier::BOLD).fg(Color::Green),
        )));

        Paragraph::new(lines).render(area, buf);
    }

    fn render_status_bar(&mut self, area: Rect, buf: &mut Buffer) {
        let layout = Layout::default()
            .direction(Direction::Horizontal)
            .constraints(vec![Constraint::Percentage(50), Constraint::Percentage(50)])
            .split(area);

        let mode = self.context.get_mode();

        let style = {
            match mode {
                Mode::Navigation => Style::default().fg(STATUS_BAR_NAVIGATION_COLOR),
                Mode::Interaction => Style::default().fg(STATUS_BAR_INTERACTION_COLOR),
                Mode::NavigationInput => Style::default().fg(STATUS_BAR_NAVIGATION_INPUT_COLOR),
            }
        };

        Paragraph::new(mode.as_str())
            .style(style)
            .render(layout[0], buf);

        Paragraph::new(format!("v{}", env!("CARGO_PKG_VERSION")))
            .style(Style::default())
            .alignment(Alignment::Right)
            .render(layout[1], buf);
    }
}

impl Widget for &mut App {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let layout = Layout::default()
            .direction(Direction::Vertical)
            .constraints(vec![
                Constraint::Length(3),
                Constraint::Min(0),
                Constraint::Length(1),
            ])
            .split(area);

        self.render_header(layout[0], buf);
        self.render_body(layout[1], buf);
        self.render_status_bar(layout[2], buf);
    }
}
