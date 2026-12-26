use std::ops::Range;

use crossterm::event::{KeyCode, KeyEvent, KeyEventKind};
use ratatui::{
    buffer::Buffer,
    layout::{Constraint, Layout, Rect},
    style::{Color, Style, Stylize},
    text::{Line, Span},
    widgets::Widget,
};

use crate::content::discussion::{Discussion, Reply};
use crate::prelude::Action;

pub struct DiscussionApp {
    replies: Vec<(usize, Reply)>,
    lines: Vec<Line<'static>>,
    reply_lines: Vec<Range<usize>>,
    selected: usize,
    wrapped_width: u16,
    page_height: usize,
    scroll: usize,
}

impl DiscussionApp {
    pub fn new() -> Self {
        Self {
            replies: Vec::new(),
            lines: Vec::new(),
            reply_lines: Vec::new(),
            selected: 0,
            wrapped_width: 0,
            page_height: 0,
            scroll: 0,
        }
    }

    pub fn run(&mut self, discussion: Discussion) {
        self.replies.clear();
        flatten_replies(discussion.replies, 0, &mut self.replies);
        self.lines.clear();
        self.reply_lines.clear();
        self.selected = 0;
        self.wrapped_width = 0;
        self.page_height = 0;
        self.scroll = 0;
    }

    pub fn render(&mut self, area: Rect, buf: &mut Buffer) {
        let [header, body, footer] = Layout::vertical([
            Constraint::Length(1),
            Constraint::Min(0),
            Constraint::Length(1),
        ])
        .areas(area);

        let count = self.replies.len();
        let label = if count == 1 { "reply" } else { "replies" };
        Line::from(vec![
            Span::raw("Discussion").bold(),
            Span::raw(format!("   {count} {label}")).dark_gray(),
        ])
        .render(header, buf);

        if self.replies.is_empty() {
            Line::from("No replies").render(body, buf);
            return;
        }

        if body.is_empty() {
            return;
        }

        let rewrap = self.wrapped_width != body.width;
        if rewrap {
            self.wrap_replies(body.width);
        }
        let height_changed = self.page_height != usize::from(body.height);
        self.page_height = usize::from(body.height);
        self.scroll = self.scroll.min(self.last_scroll());
        if rewrap || height_changed {
            self.reveal_selected_reply();
        }

        let selected_lines = &self.reply_lines[self.selected];
        for (index, y) in (self.scroll..self.lines.len()).zip(body.top()..body.bottom()) {
            let row = Rect::new(body.x, y, body.width, 1);
            (&self.lines[index]).render(row, buf);
            if selected_lines.contains(&index) {
                buf.set_style(row, Style::new().bg(Color::Indexed(236)));
            }
        }

        let mut hints = vec![
            Span::raw("j/k").cyan().bold(),
            Span::raw(" select   ").dark_gray(),
        ];
        if self.last_scroll() > 0 {
            hints.extend([
                Span::raw("Space/b").cyan().bold(),
                Span::raw(" page down/up   ").dark_gray(),
            ]);
        }
        hints.extend([
            Span::raw("g/G").cyan().bold(),
            Span::raw(" first/last").dark_gray(),
        ]);
        Line::from(hints).render(footer, buf);
    }

    fn wrap_replies(&mut self, width: u16) {
        self.wrapped_width = width;
        self.lines.clear();
        self.reply_lines.clear();
        for (depth, reply) in &self.replies {
            let start = self.lines.len();
            let indent = (depth * 2).min(usize::from(width) / 3);
            let padding = " ".repeat(indent);
            let author = reply
                .author
                .as_ref()
                .and_then(|author| {
                    author
                        .author_name
                        .as_deref()
                        .or(author.author_username.as_deref())
                })
                .unwrap_or("Unknown author");
            self.lines.push(Line::from(vec![
                Span::raw(padding.clone()),
                Span::raw(author.to_owned()).cyan().bold(),
            ]));

            let content = reply.content.as_deref().unwrap_or("");
            let content = if content.trim().is_empty() {
                "No reply text"
            } else {
                content
            };
            for line in content.lines() {
                for wrapped in wrap_line(line, usize::from(width) - indent) {
                    self.lines.push(Line::from(format!("{padding}{wrapped}")));
                }
            }
            self.reply_lines.push(start..self.lines.len());
            self.lines.push(Line::default());
        }
        self.lines.pop();
    }

    fn last_scroll(&self) -> usize {
        self.lines.len().saturating_sub(self.page_height)
    }

    fn reveal_selected_reply(&mut self) {
        if let Some(lines) = self.reply_lines.get(self.selected) {
            if lines.start < self.scroll || lines.len() > self.page_height {
                self.scroll = lines.start.min(self.last_scroll());
            } else if lines.end > self.scroll + self.page_height {
                self.scroll = lines.end - self.page_height;
            }
        }
    }

    fn page_to(&mut self, scroll: usize) {
        self.scroll = scroll;
        if let Some(lines) = self.reply_lines.get(self.selected)
            && (lines.end <= scroll || lines.start >= scroll + self.page_height)
        {
            self.selected = self
                .reply_lines
                .partition_point(|lines| lines.end <= scroll);
        }
    }

    pub fn handle_key_event(&mut self, key_event: KeyEvent) -> Option<Action> {
        if key_event.kind == KeyEventKind::Release || self.replies.is_empty() {
            return None;
        }

        let last = self.replies.len() - 1;
        let selected = match key_event.code {
            KeyCode::Char('j') | KeyCode::Down => (self.selected + 1).min(last),
            KeyCode::Char('k') | KeyCode::Up => self.selected.saturating_sub(1),
            KeyCode::Char(' ') | KeyCode::PageDown => {
                self.page_to((self.scroll + self.page_height).min(self.last_scroll()));
                return None;
            }
            KeyCode::Char('b') | KeyCode::PageUp => {
                self.page_to(self.scroll.saturating_sub(self.page_height));
                return None;
            }
            KeyCode::Char('g') => {
                self.selected = 0;
                self.scroll = 0;
                return None;
            }
            KeyCode::Char('G') => {
                self.selected = last;
                self.scroll = self.last_scroll();
                return None;
            }
            _ => return None,
        };
        if selected != self.selected {
            self.selected = selected;
            self.reveal_selected_reply();
        }
        None
    }
}

fn wrap_line(line: &str, width: usize) -> Vec<String> {
    let mut lines = Vec::new();
    let mut row = String::new();
    let mut columns = 0;

    for word in line.split_inclusive(char::is_whitespace) {
        let word = word.replace('\t', "    ");
        if columns > 0 && columns + Span::raw(word.trim_end()).width() > width {
            lines.push(row.trim_end().to_owned());
            row.clear();
            columns = 0;
        }

        let span = Span::raw(word.as_str());
        for grapheme in span.styled_graphemes(Style::default()) {
            let symbol = grapheme.symbol;
            let symbol_width = Span::raw(symbol).width();
            if columns > 0 && columns + symbol_width > width {
                lines.push(std::mem::take(&mut row));
                columns = 0;
                if symbol.trim().is_empty() {
                    continue;
                }
            }
            row.push_str(symbol);
            columns += symbol_width;
        }
    }

    if !row.is_empty() || lines.is_empty() {
        lines.push(row);
    }
    lines
}

fn flatten_replies(replies: Vec<Reply>, depth: usize, rows: &mut Vec<(usize, Reply)>) {
    for mut reply in replies {
        let children = std::mem::take(&mut reply.replies);
        rows.push((depth, reply));
        flatten_replies(children, depth + 1, rows);
    }
}
