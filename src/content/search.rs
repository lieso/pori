use serde::Deserialize;
use serde_json::{self, Value};
use std::error::Error;

pub const JSON_SCHEMA: &str = r#"
{
  "$schema": "http://json-schema.org/draft-07/schema#",
  "title": "search",
  "type": "object",
  "properties": {
    "query": {
      "type": "string",
      "description": "The search query displayed on the page."
    },
    "results": {
      "type": "array",
      "description": "Search results in page order, excluding navigation and menus.",
      "items": {
        "type": "object",
        "properties": {
          "title": { "type": "string", "description": "The displayed result title." },
          "url": { "type": "string", "format": "uri", "description": "The absolute destination URL." },
          "snippet": { "type": "string", "description": "The excerpt shown with the result." },
          "source": { "type": "string", "description": "The displayed website or publication name." },
          "date": { "type": "string", "description": "The date as displayed, including relative dates." }
        },
        "required": ["title", "url"],
        "additionalProperties": false
      }
    }
  },
  "required": ["results"],
  "additionalProperties": false
}
"#;

#[derive(Deserialize, Debug, Clone)]
pub struct Search {
    pub query: Option<String>,
    pub results: Vec<SearchResult>,
}

#[derive(Deserialize, Debug, Clone)]
pub struct SearchResult {
    pub title: String,
    pub url: String,
    pub snippet: Option<String>,
    pub source: Option<String>,
    pub date: Option<String>,
}

impl Search {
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

pub fn deserialize_to_search(json_data: &str) -> Result<Search, Box<dyn Error>> {
    let value: Value = serde_json::from_str(json_data)?;

    if let Some(obj) = value.as_object()
        && let Some(search_value) = obj.get("search")
    {
        return serde_json::from_value(search_value.clone()).map_err(|e| e.into());
    }

    serde_json::from_value(value).map_err(|e| e.into())
}
