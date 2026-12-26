use serde::Deserialize;
use serde_json::{self, Value};
use std::error::Error;

pub const JSON_SCHEMA: &str = r#"
{
  "$schema": "http://json-schema.org/draft-07/schema#",
  "title": "discussion",
  "type": "object",
  "description": "A discussion is a thread of replies on a single topic, typically started by a post or question. Replies may themselves receive replies, forming a tree of responses. Discussions often include user interactions such as votes, scores, or reactions, and may be linked to the content that prompted them.",
  "properties": {
    "replies": {
      "type": "array",
      "description": "The top-level replies to the discussion. Each reply may contain its own nested replies.",
      "items": {
        "$ref": "\#/definitions/reply"
      }
    }
  },
  "definitions": {
    "author": {
      "type": "object",
      "description": "Information about the author of a post or reply.",
      "properties": {
        "author_name": {
          "type": "string",
          "description": "The name of the author."
        },
        "author_username": {
          "type": "string",
          "description": "The username of the author."
        },
        "profile_url": {
          "type": "string",
          "format": "uri",
          "description": "The URL to the author's profile page."
        }
      }
    },
    "reply": {
      "type": "object",
      "description": "A reply within a discussion thread. Replies can be nested to any depth.",
      "properties": {
        "content": {
          "type": "string",
          "description": "The text of the reply."
        },
        "reply_url": {
          "type": "string",
          "format": "uri",
          "description": "The URL to this reply."
        },
        "author": {
          "$ref": "\#/definitions/author"
        },
        "reply_timestamp": {
          "type": "string",
          "format": "date-time",
          "description": "The date and time when the reply was posted."
        },
        "score": {
          "type": "string",
          "description": "The score or ranking of the reply, if applicable."
        },
        "replies": {
          "type": "array",
          "description": "Replies to this reply. Each nested reply may contain its own replies.",
          "items": {
            "$ref": "\#/definitions/reply"
          }
        }
      }
    }
  }
}
"#;

#[derive(Deserialize, Debug, Clone)]
pub struct Discussion {
    pub replies: Vec<Reply>,
}

impl Discussion {
    pub fn new() -> Self {
        Discussion {
            replies: Vec::new(),
        }
    }

    pub fn get_json_schema() -> &'static str {
        JSON_SCHEMA
    }
}

#[derive(Deserialize, Clone, Debug)]
pub struct Reply {
    pub content: Option<String>,
    pub reply_url: Option<String>,
    pub author: Option<Author>,
    pub reply_timestamp: Option<String>,
    pub score: Option<String>,
    #[serde(default, deserialize_with = "deserialize_reply_children")]
    pub replies: Vec<Reply>,
}

fn deserialize_reply_children<'de, D>(deserializer: D) -> Result<Vec<Reply>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum Children {
        Many(Vec<Reply>),
        One(Reply),
    }

    Ok(match Children::deserialize(deserializer)? {
        Children::Many(replies) => replies,
        Children::One(reply) => vec![reply],
    })
}

#[derive(Deserialize, Clone, Debug)]
pub struct Author {
    pub author_name: Option<String>,
    pub author_username: Option<String>,
    pub profile_url: Option<String>,
}

pub fn deserialize_to_discussion(json_data: &str) -> Result<Discussion, Box<dyn Error>> {
    let value: Value = serde_json::from_str(json_data)?;

    if let Some(obj) = value.as_object()
        && let Some(discussion_value) = obj.get("discussion")
    {
        return serde_json::from_value(discussion_value.clone()).map_err(|e| e.into());
    }

    serde_json::from_value(value).map_err(|e| e.into())
}
