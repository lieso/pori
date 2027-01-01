use crossterm::event::KeyEvent;
use ratatui::{buffer::Buffer, layout::Rect};

mod digest;
mod discussion;
mod article;
mod search;

use crate::content::{ContentPayload, ContentType};
use crate::prelude::*;
use digest::DigestApp;
use discussion::DiscussionApp;
use article::ArticleApp;
use search::SearchApp;

pub struct UI {
    content_type: Option<ContentType>,
    digest: Option<DigestApp>,
    discussion: Option<DiscussionApp>,
    article: Option<ArticleApp>,
    search: Option<SearchApp>,
}

impl UI {
    pub fn new() -> Self {
        UI {
            content_type: None,
            digest: None,
            discussion: None,
            article: None,
            search: None,
        }
    }

    pub fn set_content_type(&mut self, content_type: ContentType) {
        match content_type {
            ContentType::Digest => {
                self.content_type = Some(ContentType::Digest);
                self.search = None;
                self.article = None;
                self.digest = Some(DigestApp::new());
                self.discussion = None;
            }
            ContentType::Discussion => {
                self.content_type = Some(ContentType::Discussion);
                self.search = None;
                self.article = None;
                self.digest = None;
                self.discussion = Some(DiscussionApp::new());
            }
            ContentType::Article => {
                self.content_type = Some(ContentType::Article);
                self.search = None;
                self.digest = None;
                self.discussion = None;
                self.article = Some(ArticleApp::new());
            }
            ContentType::Search => {
                self.content_type = Some(ContentType::Search);
                self.digest = None;
                self.discussion = None;
                self.article = None;
                self.search = Some(SearchApp::new());
            }
        }
    }

    pub fn run(&mut self, content_payload: ContentPayload) {
        match content_payload {
            ContentPayload::Digest(digest) => {
                if let Some(app) = &mut self.digest {
                    app.run(digest);
                } else {
                    self.set_content_type(ContentType::Digest);
                    let app = &mut self.digest.as_mut().unwrap();
                    app.run(digest);
                }
            }
            ContentPayload::Discussion(discussion) => {
                if let Some(app) = &mut self.discussion {
                    app.run(discussion);
                } else {
                    self.set_content_type(ContentType::Discussion);
                    let app = &mut self.discussion.as_mut().unwrap();
                    app.run(discussion);
                }
            }
            ContentPayload::Article(article) => {
                if let Some(app) = &mut self.article {
                    app.run(article);
                } else {
                    self.set_content_type(ContentType::Article);
                    let app = &mut self.article.as_mut().unwrap();
                    app.run(article);
                }
            }
            ContentPayload::Search(search) => {
                if let Some(app) = &mut self.search {
                    app.run(search);
                } else {
                    self.set_content_type(ContentType::Search);
                    let app = &mut self.search.as_mut().unwrap();
                    app.run(search);
                }
            }
        }
    }

    pub fn render(&mut self, area: Rect, buf: &mut Buffer) {
        match self.content_type {
            Some(ContentType::Digest) => {
                if let Some(app) = &mut self.digest {
                    app.render(area, buf);
                }
            }
            Some(ContentType::Discussion) => {
                if let Some(app) = &mut self.discussion {
                    app.render(area, buf);
                }
            }
            Some(ContentType::Article) => {
                if let Some(app) = &mut self.article {
                    app.render(area, buf);
                }
            }
            Some(ContentType::Search) => {
                if let Some(app) = &mut self.search {
                    app.render(area, buf);
                }
            }
            None => {}
        }
    }

    pub fn handle_key_event(&mut self, key_event: KeyEvent) -> Option<Action> {
        match self.content_type {
            Some(ContentType::Digest) => {
                if let Some(app) = &mut self.digest {
                    return app.handle_key_event(key_event);
                }
            }
            Some(ContentType::Discussion) => {
                if let Some(app) = &mut self.discussion {
                    return app.handle_key_event(key_event);
                }
            }
            Some(ContentType::Article) => {
                if let Some(app) = &mut self.article {
                    return app.handle_key_event(key_event);
                }
            }
            Some(ContentType::Search) => {
                if let Some(app) = &mut self.search {
                    return app.handle_key_event(key_event);
                }
            }
            None => {}
        }

        None
    }
}
