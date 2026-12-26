use crate::prelude::*;

pub mod digest;
pub mod discussion;

use crate::content::digest::{Digest, deserialize_to_digest};
use crate::content::discussion::{Discussion, deserialize_to_discussion};

#[derive(Debug, Clone)]
pub enum ContentType {
    Digest,
    Discussion,
}

const DIGEST_NAMES: &[&str] = &["digest", "feed", "aggregator", "list", "post", "submission", "story", "submission_feed"];
const DISCUSSION_NAMES: &[&str] = &["comment", "reply", "message", "comment_entry", "user_comment", "discussion_post", "comment_feed", "comment_stream", "comment_listing", "comment_section"];

#[derive(Debug, Clone)]
pub enum ContentPayload {
    Digest(digest::Digest),
    Discussion(discussion::Discussion),
}

pub struct Content {}

impl Content {
    pub fn match_content_names(content_names: Vec<String>) -> Option<ContentType> {
        let known_names = [(DIGEST_NAMES, ContentType::Digest), (DISCUSSION_NAMES, ContentType::Discussion)];

        for (names, content_type) in known_names {
            let has_match = content_names
                .iter()
                .any(|item| names.contains(&item.to_lowercase().as_str()));

            if has_match {
                return Some(content_type);
            }
        }

        None
    }

    pub fn get_json_schema_by_content_type(content_type: &ContentType) -> &str {
        match content_type {
            ContentType::Digest => Digest::get_json_schema(),
            ContentType::Discussion => Discussion::get_json_schema(),
        }
    }

    pub fn content_data_to_payload(
        content_type: &ContentType,
        data: &str,
    ) -> Result<ContentPayload, Errors> {
        match content_type {
            ContentType::Digest => {
                let digest: Digest = deserialize_to_digest(data).map_err(|e| {
                    Errors::TranslationError(format!(
                        "Could not deserialize translated content: {}",
                        e
                    ))
                })?;

                log::debug!("digest: {:?}", digest);

                Ok(ContentPayload::Digest(digest))
            }
            ContentType::Discussion => {
                let discussion: Discussion = deserialize_to_discussion(data).map_err(|e| {
                    Errors::TranslationError(format!(
                        "Could not deserialize translated content: {}",
                        e
                    ))
                })?;

                Ok(ContentPayload::Discussion(discussion))
            }
        }
    }
}
