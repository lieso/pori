use crossterm::event::{KeyCode, KeyEvent};
use ratatui::{
    buffer::Buffer,
    layout::{Constraint, Layout, Rect},
    style::{Color, Style, Stylize},
    text::{Line, Span},
    widgets::{Block, Borders, HighlightSpacing, List, ListItem, ListState, Paragraph, StatefulWidget, Widget},
};

use crate::content::discussion::{Reply, Discussion};
use crate::prelude::*;

const TITLE: Color = Color::White;
const TEXT: Color = Color::Gray;
const META: Color = Color::DarkGray;
const SCORE: Color = Color::Yellow;
const LINK: Color = Color::Blue;
const ACCENT: Color = Color::Cyan;
const SELECTED_BG: Color = Color::Indexed(236);

pub struct DiscussionApp {
    discussion: Option<Discussion>,
    list_state: ListState,
}

impl DiscussionApp {
    pub fn new() -> Self {
        Self {
            discussion: None,
            list_state: ListState::default(),
        }
    }

    pub fn run(&mut self, discussion: Discussion) {
        unimplemented!()
    }

    pub fn render(&mut self, area: Rect, buf: &mut Buffer) {
        unimplemented!()
    }

    pub fn handle_key_event(&mut self, key_event: KeyEvent) -> Option<Action> {
        unimplemented!()
    }
}
