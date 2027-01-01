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
use headless_chrome::protocol::cdp::Target::CreateTarget;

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

        let tab = self.navigate_to_document()?;
        let mut document = self.extract_document(&tab)?;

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




        const MAX_RETRIES: usize = 13;
        const RETRY_DELAY_MS: u64 = 1000;

        let mut retries = 0;

        let (document, semantic_types) = loop {
            let document = self.extract_document(&tab)?;

            #[cfg(debug_assertions)]
            {
                self.debug_document(&url, "input.html", &document);
            }

            let normalized_documents = normalization::normalize_text_to_document(
                self.provider.clone(),
                self.reasoner.clone(),
                document.clone(),
                &options,
                &metadata,
                &document_format,
                execution_context.clone(),
            )
            .await
            .map_err(|e| {
                Errors::NormalizationError(format!(
                    "Could not normalize page: {:?}",
                    e
                ))
            })?;

            #[cfg(debug_assertions)]
            if let Some(normalized) = normalized_documents.first() {
                self.debug_document(
                    &url,
                    "normalized.json",
                    &normalized.data.to_string(),
                );
            }

            let semantic_types = normalized_documents
                .first()
                .and_then(|d| d.metadata.semantic_content_types.clone())
                .unwrap_or_default();

            if !semantic_types.is_empty() || retries >= MAX_RETRIES {
                break (document, semantic_types);
            }

            retries += 1;

            log::info!(
                "No semantic content types detected. Retrying extraction ({}/{})",
                retries,
                MAX_RETRIES
            );

            tokio::time::sleep(
                std::time::Duration::from_millis(RETRY_DELAY_MS)
            )
            .await;
        };

        let content_type = Content::match_content_names(&semantic_types);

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

    fn navigate_to_document(&self) -> Result<Arc<headless_chrome::Tab>, Errors> {
        let url = self
            .get_url()
            .ok_or_else(|| Errors::UnexpectedError("URL not found".into()))?;

        if !is_valid_url(&url) {
            return Err(Errors::InvalidUrl);
        }

        let tab = self.browser.new_tab_with_options(CreateTarget {
            url: "about:blank".to_string(),
            background: Some(true),
            new_window: Some(false),
            left: None,
            top: None,
            width: None,
            height: None,
            window_state: None,
            browser_context_id: None,
            enable_begin_frame_control: None,
            for_tab: None,
            hidden: None,
        })
        .map_err(|e| Errors::BrowserError(e.to_string()))?;

        tab.navigate_to(&url)
            .map_err(|e| Errors::BrowserError(e.to_string()))?;

        tab.wait_until_navigated()
            .map_err(|e| Errors::BrowserError(e.to_string()))?;

        Ok(tab)
    }

    fn extract_document(
        &self,
        tab: &headless_chrome::Tab,
    ) -> Result<String, Errors> {
        tab.get_content()
            .map_err(|e| Errors::BrowserError(e.to_string()))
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
