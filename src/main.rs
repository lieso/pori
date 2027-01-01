use clap::{App as ClapApp, Arg};
use fern::Dispatch;
use headless_chrome::{Browser, LaunchOptions};
use log::LevelFilter;
use parversion::provider::sqlite::SqliteProvider;
use parversion::reasoner::openrouter::OpenRouterReasoner;
use parversion::prompt_registry::PromptRegistry;
use std::fs;
use std::fs::File;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;
use dotenv;

mod app;
mod constants;
mod content;
mod context;
mod loading_context;
mod prelude;
mod types;
mod ui;
mod utilities;

use crate::app::App;
use crate::context::Context;
use crate::prelude::*;

const VERSION: &str = env!("CARGO_PKG_VERSION");
const PROGRAM_NAME: &str = "pori";

fn parse_arguments() -> clap::ArgMatches {
    ClapApp::new(PROGRAM_NAME)
        .version(VERSION)
        .arg(
            Arg::with_name("version")
                .short('v')
                .long("version")
                .help("Display program version"),
        )
        .get_matches()
}

async fn init_reasoner() -> Result<Arc<OpenRouterReasoner>, Errors> {
    log::info!("Initializing reasoner...");
    log::info!("Using openrouter reasoner");

    let prompts_dir = std::env::var("PORI_PROMPTS_DIR").unwrap_or_else(|_| {
        "/Users/dave/sw/lieso/parversion/prompts".to_string()
    });
    log::info!("Location of prompts: {}", prompts_dir);

    let prompt_registry = PromptRegistry::load(format!("file://{}", prompts_dir))
        .map_err(|e| Errors::UnexpectedError(format!("Could not load prompts: {:?}", e)))?;

    log::info!("Using OpenRouter reasoner");
    Ok(Arc::new(OpenRouterReasoner::new(prompt_registry)))
}

async fn init_provider() -> Result<Arc<SqliteProvider>, Errors> {
    log::info!("Initializing data provider...");

    log::info!("Using sqlite file provider");

    let data_dir: PathBuf = dirs::data_dir().ok_or_else(|| {
        Errors::ProviderError(
            "Could not find data
directory"
                .into(),
        )
    })?;

    let provider_path = data_dir.join(PROGRAM_NAME).join("provider.sqlite");

    if let Some(parent_dir) = provider_path.parent() {
        fs::create_dir_all(parent_dir).expect("Unable to create directory");
    }

    log::debug!("provider_path: {}", provider_path.display());

    Ok(Arc::new(SqliteProvider::new(
        &provider_path.to_string_lossy().into_owned(),
    ).expect("Could not initialize sqlite provider")))
}

async fn init_browser() -> Result<Browser, Errors> {
    log::info!("Initializing web browser...");

    Browser::new(LaunchOptions {
        headless: false,
        idle_browser_timeout: Duration::MAX,
        ..Default::default()
    })
    .map_err(|e| Errors::BrowserError(format!("Could not start web browser: {}", e)))
}

fn init_logging() {
    let log_file = File::create("debug.log").expect("Could not create log file");

    Dispatch::new()
        .format(|out, message, record| {
            out.finish(format_args!(
                "{date} [{level}] {file}:{line} - {message}",
                date = chrono::Local::now().format("%Y-%m-%d %H:%M:%S"),
                level = record.level(),
                file = record.file().unwrap_or("unknown"),
                line = record.line().unwrap_or(0),
                message = message
            ))
        })
        .level(LevelFilter::Off)
        .level_for("parversion", LevelFilter::Trace)
        .level_for("parversion::xpath", LevelFilter::Off)
        .level_for("parversion::xslt", LevelFilter::Off)
        .level_for("parversion::basis_network", LevelFilter::Off)
        .level_for(PROGRAM_NAME, LevelFilter::Trace)
        .chain(log_file)
        .apply()
        .expect("Could not initialize logging");
}

fn setup() {
    #[cfg(debug_assertions)]
    init_logging();

    dotenv::dotenv().ok();
}

async fn run() -> Result<(), Errors> {
    setup();

    let matches = parse_arguments();

    if matches.is_present("version") {
        println!("{} {}", PROGRAM_NAME, VERSION);
        return Ok(());
    }

    let provider = init_provider().await?;

    let reasoner = init_reasoner().await?;

    let browser = init_browser().await?;

    let context = Context::new(provider, reasoner, browser);

    let mut terminal = ratatui::init();
    let mut app = App::new(context);
    let result = app.run(&mut terminal).await;

    log::debug!("result: {:?}", result);

    ratatui::restore();

    Ok(())
}

#[tokio::main]
async fn main() {
    if let Err(e) = run().await {
        println!("Error occurred: {:?}", e);
        std::process::exit(1);
    }
    std::process::exit(0);
}
