use crossterm::event::{KeyCode, KeyEvent};
use ratatui::{
    buffer::Buffer,
    layout::{Constraint, Layout, Rect},
    style::{Color, Style, Stylize},
    text::{Line, Span},
    widgets::{Block, Borders, HighlightSpacing, List, ListItem, ListState, Paragraph, StatefulWidget, Widget},
};

use crate::content::article::Article;
use crate::prelude::*;

pub struct ArticleApp {
    article: Option<Article>,
}

impl ArticleApp {
    pub fn new() -> Self {
        Self {
            article: None,
        }
    }

    pub fn run(&mut self, article: Article) {
        self.article = Some(article);
    }

    pub fn render(&mut self, area: Rect, buf: &mut Buffer) {
        unimplemented!()
    }

    pub fn handle_key_event(&mut self, key_event: KeyEvent) -> Option<Action> {
        unimplemented!()
    }
}
