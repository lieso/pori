use crate::prelude::*;

pub mod digest;
pub mod discussion;
pub mod article;
pub mod search;

use crate::content::digest::{Digest, deserialize_to_digest};
use crate::content::discussion::{Discussion, deserialize_to_discussion};
use crate::content::article::{Article, deserialize_to_article};
use crate::content::search::{Search, deserialize_to_search};

#[derive(Debug, Clone)]
pub enum ContentType {
    Digest,
    Discussion,
    Article,
    Search,
}

const DIGEST_NAMES: &[&str] = &[
    "digest",
    "feed",
    "aggregator",
    "list",
    "submission",
    "story",
    "submission_feed",
    "forum_post",
    "discussion_board",
];
const DISCUSSION_NAMES: &[&str] = &[
    "comment",
    "reply",
    "message",
    "comment_entry",
    "user_comment",
    "discussion_post",
    "comment_feed",
    "comment_stream",
    "comment_listing",
    "comment_section"
];
const ARTICLE_NAMES: &[&str] = &[
    "article",
    "news_article",
    "feature_article",
    "blog_post",
    "essay",
    "editorial",
    "opinion_piece",
];
const SEARCH_NAMES: &[&str] = &[
    "search_result",
    "result_item",
    "listing",
    "web_result",
];

#[derive(Debug, Clone)]
pub enum ContentPayload {
    Digest(digest::Digest),
    Discussion(discussion::Discussion),
    Article(article::Article),
    Search(search::Search),
}

pub struct Content {}

impl Content {
    pub fn match_content_names(content_names: &[String]) -> Option<ContentType> {
        let known_names = [
            (DIGEST_NAMES, ContentType::Digest),
            (DISCUSSION_NAMES, ContentType::Discussion),
            (ARTICLE_NAMES, ContentType::Article),
            (SEARCH_NAMES, ContentType::Search),
        ];

        let content_names: std::collections::HashSet<String> = content_names
            .iter()
            .map(|name| name.to_lowercase())
            .collect();

        let mut best_match = None;
        let mut best_score = 0;

        for (names, content_type) in known_names {
            let score = names
                .iter()
                .filter(|&&name| content_names.contains(name))
                .count();

            if score > best_score {
                best_score = score;
                best_match = Some(content_type);
            }
        }

        best_match
    }

    pub fn get_json_schema_by_content_type(content_type: &ContentType) -> &str {
        match content_type {
            ContentType::Digest => Digest::get_json_schema(),
            ContentType::Discussion => Discussion::get_json_schema(),
            ContentType::Article => Article::get_json_schema(),
            ContentType::Search => Search::get_json_schema(),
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
            ContentType::Article => {
                let article: Article = deserialize_to_article(data).map_err(|e| {
                    Errors::TranslationError(format!(
                        "Could not deserialize translated content: {}",
                        e
                    ))
                })?;

                Ok(ContentPayload::Article(article))
            }
            ContentType::Search => {
                let search: Search = deserialize_to_search(data).map_err(|e| {
                    Errors::TranslationError(format!(
                        "Could not deserialize translated content: {}",
                        e
                    ))
                })?;

                Ok(ContentPayload::Search(search))
            }
        }
    }
}
