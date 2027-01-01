use crossterm::event::{KeyCode, KeyEvent};
use ratatui::{
    buffer::Buffer,
    layout::{Constraint, Layout, Rect},
    style::{Color, Style, Stylize},
    text::{Line, Span},
    widgets::{
        Block, Borders, HighlightSpacing, List, ListItem, ListState, Paragraph, StatefulWidget,
        Widget,
    },
};

use crate::content::search::{Search, SearchResult};
use crate::prelude::*;

const TITLE: Color = Color::White;
const TEXT: Color = Color::Gray;
const META: Color = Color::DarkGray;

const LINK: Color = Color::Blue;
const ACCENT: Color = Color::Cyan;
const SELECTED_BG: Color = Color::Indexed(236);

pub struct SearchApp {
    search: Option<Search>,
    list_state: ListState,
}

impl SearchApp {
    pub fn new() -> Self {
        Self {
            search: None,
            list_state: ListState::default(),
        }
    }

    pub fn run(&mut self, search: Search) {
        let has_results = !search.results.is_empty();
        self.search = Some(search);
        self.list_state = ListState::default().with_selected(has_results.then_some(0));
    }

    pub fn render(&mut self, area: Rect, buf: &mut Buffer) {
        let Some(search) = &self.search else {
            return;
        };

        let [header, body, footer] = Layout::vertical([
            Constraint::Length(2),
            Constraint::Min(0),
            Constraint::Length(1),
        ])
        .areas(area);

        let title = search.query.clone().unwrap_or_else(|| "Search".to_string());
        let header_line = Line::from(vec![
            Span::styled(title, Style::new().fg(TITLE).bold()),
            Span::styled(format!("   {} results", search.results.len()), META),
        ]);
        Paragraph::new(header_line)
            .block(
                Block::new()
                    .borders(Borders::BOTTOM)
                    .border_style(Style::new().fg(META)),
            )
            .render(header, buf);

        if search.results.is_empty() {
            Paragraph::new("No results found.").render(body, buf);
            return;
        }

        let text_width = body.width.saturating_sub(3) as usize;
        let items: Vec<ListItem> = search
            .results
            .iter()
            .map(|entry| card(entry, text_width))
            .collect();

        let list = List::new(items)
            .highlight_symbol("▍ ")
            .highlight_style(Style::new().fg(ACCENT).bg(SELECTED_BG))
            .highlight_spacing(HighlightSpacing::Always)
            .repeat_highlight_symbol(true);

        StatefulWidget::render(list, body, buf, &mut self.list_state);

        let hints = vec![
            key("j/k"),
            hint(" move   "),
            key("o"),
            hint(" open in browser   "),
            key("enter"),
            hint(" open"),
        ];
        Line::from(hints).render(footer, buf);
    }

    pub fn handle_key_event(&mut self, key_event: KeyEvent) -> Option<Action> {
        match key_event.code {
            KeyCode::Char('j') | KeyCode::Down => self.list_state.select_next(),
            KeyCode::Char('k') | KeyCode::Up => self.list_state.select_previous(),
            KeyCode::Char('g') => self.list_state.select_first(),
            KeyCode::Char('G') => self.list_state.select_last(),
            KeyCode::Enter => return self.open(Action::Open),
            KeyCode::Char('o') => return self.open(Action::OpenUsingRenderingEngine),
            _ => {}
        }
        None
    }

    fn open(&self, action: impl FnOnce(String) -> Action) -> Option<Action> {
        let search = self.search.as_ref()?;
        let entry = search.results.get(self.list_state.selected()?)?;
        Some(action(entry.url.clone()))
    }
}

fn card(entry: &SearchResult, width: usize) -> ListItem<'static> {
    let mut lines = vec![Line::styled(
        truncate(&entry.title, width),
        Style::new().fg(TITLE).bold(),
    )];
    let meta = [entry.source.as_deref(), entry.date.as_deref()]
        .into_iter()
        .flatten()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join("  ·  ");
    if !meta.is_empty() {
        lines.push(Line::styled(truncate(&meta, width), META));
    }
    if let Some(snippet) = entry
        .snippet
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        lines.push(Line::styled(truncate(snippet, width), TEXT));
    }
    lines.push(Line::styled(truncate(&entry.url, width), LINK));
    lines.push(Line::default());
    ListItem::new(lines)
}

fn truncate(s: &str, max: usize) -> String {
    if s.chars().count() <= max {
        return s.to_string();
    }
    if max == 0 {
        return String::new();
    }
    s.chars()
        .take(max - 1)
        .chain(std::iter::once('…'))
        .collect()
}

fn key(label: &'static str) -> Span<'static> {
    Span::styled(label, Style::new().fg(ACCENT).bold())
}

fn hint(label: &'static str) -> Span<'static> {
    Span::styled(label, META)
}
