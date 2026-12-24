use crossterm::event::KeyEvent;
use ratatui::{buffer::Buffer, layout::Rect};

mod digest;
mod discussion;

use crate::content::{ContentPayload, ContentType};
use crate::prelude::*;
use digest::DigestApp;
use discussion::DiscussionApp;

pub struct UI {
    content_type: Option<ContentType>,
    digest: Option<DigestApp>,
    discussion: Option<DiscussionApp>,
}

impl UI {
    pub fn new() -> Self {
        UI {
            content_type: None,
            digest: None,
            discussion: None,
        }
    }

    pub fn set_content_type(&mut self, content_type: ContentType) {
        match content_type {
            ContentType::Digest => {
                self.content_type = Some(ContentType::Digest);
                self.digest = Some(DigestApp::new());
                self.discussion = None;
            }
            ContentType::Discussion => {
                self.content_type = Some(ContentType::Discussion);
                self.digest = None;
                self.discussion = Some(DiscussionApp::new());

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
            None => {}
        }

        None
    }
}
