use serde::Deserialize;
use serde_json::{self, Value};
use std::error::Error;

pub const JSON_SCHEMA: &str = r#"
{
  "$schema": "http://json-schema.org/draft-07/schema#",
  "title": "article",
  "type": "object",
  "description": "A standalone written work, such as a news article, essay, blog post, or reference page.",
  "required": ["body"],
  "properties": {
    "headline": {
      "type": "string",
      "description": "The headline displayed with the article, when present."
    },
    "body": {
      "type": "string",
      "minLength": 1,
      "description": "The full main text in reading order, preserving section headings and paragraph breaks. Omit site navigation, ads, related stories, and comments."
    },
    "byline": {
      "type": "string",
      "description": "The author or organization credit as displayed on the page."
    },
    "published_at": {
      "type": "string",
      "description": "The original publication date or timestamp, expressed in ISO 8601 at the precision available on the page."
    }
  }
}
"#;

#[derive(Deserialize, Debug, Clone)]
pub struct Article {
    #[serde(default, deserialize_with = "deserialize_first_string")]
    pub headline: Option<String>,
    #[serde(deserialize_with = "deserialize_body")]
    pub body: String,
    #[serde(default, deserialize_with = "deserialize_first_string")]
    pub byline: Option<String>,
    #[serde(default, deserialize_with = "deserialize_first_string")]
    pub published_at: Option<String>,
}

impl Article {
    pub fn get_json_schema() -> &'static str {
        JSON_SCHEMA
    }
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

fn deserialize_body<'de, D>(deserializer: D) -> Result<String, D::Error>
where
    D: serde::Deserializer<'de>,
{
    deserialize_first_string(deserializer)?
        .ok_or_else(|| serde::de::Error::custom("article body must not be empty"))
}

pub fn deserialize_to_article(json_data: &str) -> Result<Article, Box<dyn Error>> {
    let value: Value = serde_json::from_str(json_data)?;

    if let Some(obj) = value.as_object()
        && let Some(article_value) = obj.get("article")
    {
        return serde_json::from_value(article_value.clone()).map_err(|e| e.into());
    }

    serde_json::from_value(value).map_err(|e| e.into())
}
