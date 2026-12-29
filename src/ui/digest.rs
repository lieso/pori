use crossterm::event::{KeyCode, KeyEvent};
use ratatui::{
    buffer::Buffer,
    layout::{Constraint, Layout, Rect},
    style::{Color, Style, Stylize},
    text::{Line, Span},
    widgets::{Block, Borders, HighlightSpacing, List, ListItem, ListState, Paragraph, StatefulWidget, Widget},
};

use crate::content::digest::{ContentItem, Digest};
use crate::prelude::*;

const TITLE: Color = Color::White;
const TEXT: Color = Color::Gray;
const META: Color = Color::DarkGray;
const SCORE: Color = Color::Yellow;
const LINK: Color = Color::Blue;
const ACCENT: Color = Color::Cyan;
const SELECTED_BG: Color = Color::Indexed(236);

pub struct DigestApp {
    digest: Option<Digest>,
    list_state: ListState,
}

impl DigestApp {
    pub fn new() -> Self {
        Self {
            digest: None,
            list_state: ListState::default(),
        }
    }

    pub fn run(&mut self, digest: Digest) {
        let has_entries = !digest.entries.is_empty();
        self.digest = Some(digest);
        self.list_state
            .select(if has_entries { Some(0) } else { None });
    }

    pub fn render(&mut self, area: Rect, buf: &mut Buffer) {
        let Some(digest) = &self.digest else {
            return;
        };

        let [header, body, footer] = Layout::vertical([
            Constraint::Length(2),
            Constraint::Min(0),
            Constraint::Length(1),
        ])
        .areas(area);

        let title = digest.title.clone().unwrap_or_else(|| "Digest".to_string());
        let header_line = Line::from(vec![
            Span::styled(title, Style::new().fg(TITLE).bold()),
            Span::styled(format!("   {} entries", digest.entries.len()), META),
        ]);
        Paragraph::new(header_line)
            .block(Block::new().borders(Borders::BOTTOM).border_style(Style::new().fg(META)))
            .render(header, buf);

        let text_width = body.width.saturating_sub(3) as usize;
        let items: Vec<ListItem> = digest
            .entries
            .iter()
            .map(|entry| card(entry, text_width))
            .collect();

        let list = List::new(items)
            .highlight_symbol("▍ ")
            .highlight_style(Style::new().fg(ACCENT).bg(SELECTED_BG))
            .highlight_spacing(HighlightSpacing::Always)
            .repeat_highlight_symbol(true);

        StatefulWidget::render(list, body, buf, &mut self.list_state);

        let mut hints = vec![
            key("j/k"), hint(" move   "),
            key("o"), hint(" open in browser   "),
            key("enter"), hint(" open"),
        ];
        if self.selected_discussion_url().is_some() {
            hints.extend([hint("   "), key("d"), hint(" discussion")]);
        }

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
            KeyCode::Char('d') => {
                return self
                    .selected_discussion_url()
                    .map(|url| Action::Open(url.to_owned()));
                }
            _ => {}
        }
        None
    }

    fn open(&self, action: impl FnOnce(String) -> Action) -> Option<Action> {
        let digest = self.digest.as_ref()?;
        let entry = digest.entries.get(self.list_state.selected()?)?;
        entry.url.clone().map(action)
    }

    fn selected_discussion_url(&self) -> Option<&str> {
        self.digest
            .as_ref()?
            .entries
            .get(self.list_state.selected()?)?
            .discussion_url
            .as_deref()
    }
}

fn card(entry: &ContentItem, width: usize) -> ListItem<'static> {
    let mut lines = Vec::new();

    let title = entry.title.as_deref().unwrap_or("Untitled");
    lines.push(Line::styled(truncate(title, width), Style::new().fg(TITLE).bold()));

    let mut meta: Vec<Span> = Vec::new();
    if let Some(score) = entry.score.as_deref().filter(|score| !score.trim().is_empty()) {
        meta.push(Span::styled(format!("Score {}", score.trim()), SCORE));
    }
    if let Some(name) = entry.author.as_ref().and_then(|a| a.name.as_deref()) {
        meta.push(Span::styled(name.to_string(), META));
    }
    if let Some(ts) = &entry.timestamp {
        meta.push(Span::styled(ts.clone(), META))
    }
    if !meta.is_empty() {
        let mut spans = Vec::new();
        for (i, span) in meta.into_iter().enumerate() {
            if i > 0 {
                spans.push(Span::styled("  ·  ", META));
            }
            spans.push(span);
        }
        lines.push(Line::from(spans));
    }

    if let Some(content) = &entry.content {
        lines.push(Line::styled(truncate(content, width), Style::new().fg(TEXT)));
    }

    if let Some(url) = &entry.url {
        lines.push(Line::styled(
            truncate(&url, width),
            Style::new().fg(LINK),
        ));
    }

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
    s.chars().take(max - 1).chain(std::iter::once('…')).collect()
}

fn key(label: &'static str) -> Span<'static> {
    Span::styled(label, Style::new().fg(ACCENT).bold())
}

fn hint(label: &'static str) -> Span<'static> {
    Span::styled(label, META)
}
