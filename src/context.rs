use std::fs;
use std::env;
use std::path::Path;
use headless_chrome::Browser;
use parversion::prelude::{ExecutionContext, Metadata, Options};
use parversion::provider::sqlite::SqliteProvider;
use parversion::reasoner::openrouter::OpenRouterReasoner;
use parversion::translation;
use parversion::normalization;
use parversion::document_format::DocumentFormat;
use parversion::document::{DocumentType, DocumentRole};
use std::sync::Arc;

use crate::content::{Content, ContentPayload, ContentType};
use crate::prelude::*;

#[derive(Clone)]
pub struct Context {
    browser: Browser,
    provider: Arc<SqliteProvider>,
    reasoner: Arc<OpenRouterReasoner>,
    url: Option<String>,
    mode: Mode,
}

impl Context {
    pub fn new(provider: Arc<SqliteProvider>, reasoner: Arc<OpenRouterReasoner>, browser: Browser) -> Self {
        Context {
            browser,
            provider,
            reasoner,
            url: None,
            mode: Mode::NavigationInput,
        }
    }

    pub fn get_url(&self) -> Option<String> {
        self.url.clone()
    }

    pub fn set_url(&mut self, url: String) {
        self.url = Some(url);
    }

    pub fn has_url(&self) -> bool {
        self.url.is_some()
    }

    pub fn url_to_string(&self) -> String {
        if let Some(url) = &self.url {
            url.clone()
        } else {
            String::new()
        }
    }

    pub fn append_char(&mut self, ch: char) {
        if self.url.is_none() {
            self.url = Some(String::new());
        }

        if let Some(url) = &mut self.url {
            url.push(ch);
        }
    }

    pub fn remove_last_char(&mut self) {
        if let Some(url) = &mut self.url {
            url.pop();
        }
    }

    pub fn get_mode(&self) -> &Mode {
        &self.mode
    }

    pub fn set_mode(&mut self, mode: Mode) {
        self.mode = mode;
    }

    pub fn open_using_system(&self, url: String) {
        let _ = std::process::Command::new("open").arg(&url).spawn();
    }

    pub async fn open(
        &self,
        execution_context: Arc<ExecutionContext>,
        regenerate: bool,
    ) -> Result<ContentPayload, Errors> {
        log::trace!("In open");

        let document = self.fetch_document()?;
        let url = self
            .get_url()
            .ok_or_else(|| Errors::UnexpectedError("URL not found".into()))?;

        #[cfg(debug_assertions)]
        {
            self.debug_document(&url, "input.html", &document.to_string());
        }





        let options = Options {
            regenerate,
        };

        let metadata = Metadata {
            url: Some(url.clone()),
            date: None,
            document_type: Some(DocumentType::Html),
            role: DocumentRole::Instance,
            lineage: None, // TODO: TLD? something else?
        };

        let document_format = DocumentFormat::default();

        let normalized_documents = normalization::normalize_text_to_document(
            self.provider.clone(),
            self.reasoner.clone(),
            document.clone(),
            &options,
            &metadata,
            &document_format,
            execution_context.clone()
        )
        .await
        .map_err(|e| {
            Errors::NormalizationError(format!("Could not normalize paage: {:?}", e))
        })?;

        #[cfg(debug_assertions)]
        {
            self.debug_document(&url, "normalized.json", &normalized_documents.first().unwrap().data.to_string());
        }



        let semantic_types = normalized_documents
            .first()
            .and_then(|d| d.metadata.semantic_content_types.clone())
            .unwrap_or_default();
        let content_type: Option<ContentType> = Content::match_content_names(semantic_types.clone());

        if let Some(content_type) = content_type {
            let json_schema = Content::get_json_schema_by_content_type(&content_type);

            let options = Options {
                regenerate,
            };

            let schema_metadata = Metadata {
                url: None,
                date: None,
                document_type: Some(DocumentType::Json),
                role: DocumentRole::Schema,
                lineage: None,
            };

            log::debug!("json_schema: {}", json_schema);

            let translated_document = translation::translate_text_to_document(
                self.provider.clone(),
                self.reasoner.clone(),
                (document, &metadata),
                (json_schema.to_string(), &schema_metadata),
                &options,
                &document_format,
                execution_context.clone(),
            )
            .await
            .map_err(|e| {
                Errors::TranslationError(format!("Could not translate content: {:?}", e))
            })?;

            #[cfg(debug_assertions)]
            {
                self.debug_document(&url, "translated.json", &translated_document.to_string());
            }

            let payload = Content::content_data_to_payload(&content_type, &translated_document.data)
                .expect("Could not deserialize translated content");

            Ok(payload)
        } else {
            Err(Errors::UnexpectedContentType(format!(
                "Could not match any expected content type. Received: {:?}",
                semantic_types
            )))
        }
    }

    fn fetch_document(&self) -> Result<String, Errors> {
        let url = self
            .get_url()
            .ok_or_else(|| Errors::UnexpectedError("URL not found".into()))?;

        if !is_valid_url(&url) {
            log::warn!("url is not valid: {}", url);
            return Err(Errors::InvalidUrl);
        }

        let tab = self
            .browser
            .new_tab()
            .map_err(|e| Errors::BrowserError(format!("Could not create new tab: {}", e)))?;

        tab.navigate_to(&url)
            .map_err(|e| Errors::BrowserError(format!("Could not navigate: {}", e)))?;

        tab.wait_until_navigated()
            .map_err(|e| Errors::BrowserError(format!("Could not wait: {}", e)))?;

        let document = tab
            .evaluate("document.documentElement.outerHTML", false)
            .map_err(|e| Errors::BrowserError(format!("Could not evaluate JavaScript: {}", e)))?
            .value
            .ok_or_else(|| Errors::BrowserError("No content returned".into()))?
            .as_str()
            .ok_or_else(|| Errors::BrowserError("Content is not a string".into()))?
            .to_string();

        Ok(document)
    }

    fn debug_document(&self, dir_name: &str, name: &str, content: &str) {
        let debug_subdir = to_safe_dir_name(&dir_name);
        let path = env::current_dir().expect("Could not getting current directory");
        let path = path.join("debug").join(debug_subdir);
        fs::create_dir_all(&path).expect("Could not create directory");

        let input_document_path = Path::new(&path).join(name);
        fs::write(input_document_path, content).expect("Could not write to file");
    }
}
