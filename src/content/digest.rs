use serde::Deserialize;
use serde_json::{self, Value};
use std::error::Error;

pub const JSON_SCHEMA: &str = r#"
{
  "$schema": "http://json-schema.org/draft-07/schema#",
  "title": "digest",
  "type": "object",
  "description": "A digest is a type of digital platform or webpage that aggregates and presents a curated collection of content, typically organized in a concise and accessible format. It may be algorithmically generated, or derived from user submissions. These often feature summaries, snippets, or headlines that provide a quick overview of the content. Digests are designed to facilitate easy browsing and discovery, allowing users to quickly scan through a variety of topics and delve deeper into those of interest. They often include user interactions such as comments, votes, or recommendations",
  "properties": {
    "entries": {
      "type": "array",
      "description": "A list of content items on the page.",
      "items": {
        "type": "object",
        "description": "A content item object",
        "properties": {
          "title": {
            "type": "string",
            "description": "The title of the content item."
          },
          "content": {
            "type": "string",
            "description": "The main content or description of the item."
          },
          "url": {
            "type": "string",
            "format": "uri",
            "description": "The URL to the full content or external link."
          },
          "discussionUrl": {
            "type": "string",
            "format": "uri",
            "description": "The URL to the comments or discussion of the content item."
          },
          "author": {
            "type": "object",
            "description": "Information about the author of the content item.",
            "properties": {
              "name": {
                "type": "string",
                "description": "The name of the author."
              },
              "url": {
                "type": "string",
                "format": "uri",
                "description": "The URL to the author's profile page."
              }
            }
          },
          "timestamp": {
            "type": "string",
            "format": "date-time",
            "description": "The date and time when the item was published or created."
          },
          "score": {
            "type": "string",
            "description": "The score or ranking of the content item, if applicable."
          }
        }
      }
    }
  }
}
"#;

#[derive(Deserialize, Debug, Clone)]
pub struct Digest {
    pub title: Option<String>,
    pub entries: Vec<ContentItem>,
}

impl Digest {
    pub fn new() -> Self {
        Digest {
            title: None,
            entries: Vec::new(),
        }
    }

    pub fn get_json_schema() -> &'static str {
        JSON_SCHEMA
    }
}

#[derive(Deserialize, Clone, Debug)]
pub struct ContentItem {
    #[serde(default, deserialize_with = "deserialize_first_string")]
    pub title: Option<String>,
    #[serde(default, deserialize_with = "deserialize_first_string")]
    pub content: Option<String>,
    #[serde(default, deserialize_with = "deserialize_first_string")]
    pub url: Option<String>,
    #[serde(
        default,
        rename = "discussionUrl",
        alias = "discussion_url",
        deserialize_with = "deserialize_first_string"
    )]
    pub discussion_url: Option<String>,
    #[serde(default, deserialize_with = "deserialize_first")]
    pub author: Option<Author>,
    #[serde(default, deserialize_with = "deserialize_first_string")]
    pub timestamp: Option<String>,
    #[serde(default, deserialize_with = "deserialize_first_string")]
    pub score: Option<String>,
}

fn deserialize_first<'de, D, T>(deserializer: D) -> Result<Option<T>, D::Error>
where
    D: serde::Deserializer<'de>,
    T: Deserialize<'de>,
{
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum OneOrMany<T> {
        Many(Vec<T>),
        One(T),
    }

    Ok(match Option::<OneOrMany<T>>::deserialize(deserializer)? {
        Some(OneOrMany::Many(values)) => values.into_iter().next(),
        Some(OneOrMany::One(value)) => Some(value),
        None => None,
    })
}

fn deserialize_first_string<'de, D>(deserializer: D) -> Result<Option<String>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let value: Option<String> = deserialize_first(deserializer)?;
    Ok(value
        .map(|value| value.trim().to_owned())
        .filter(|value| !value.is_empty()))
}

#[derive(Deserialize, Clone, Debug)]
pub struct Author {
    #[serde(default, deserialize_with = "deserialize_first_string")]
    pub name: Option<String>,
    #[serde(default, deserialize_with = "deserialize_first_string")]
    pub url: Option<String>,
}

pub fn deserialize_to_digest(json_data: &str) -> Result<Digest, Box<dyn Error>> {
    let value: Value = serde_json::from_str(json_data)?;

    if let Some(obj) = value.as_object()
        && let Some(digest_value) = obj.get("digest")
    {
        return serde_json::from_value(digest_value.clone()).map_err(|e| e.into());
    }

    serde_json::from_value(value).map_err(|e| e.into())
}
