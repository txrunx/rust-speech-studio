//! Every app lives in its own folder here and is switched on in `client.toml`.
//! This file is the only place that connects them to the rest of the program.

pub mod speech;

use crate::auth::Role;
use crate::config::Config;
use crate::db::Writer;
use crate::error::Result;
use crate::{alerts, App};
use axum::Router;

/// What the apps keep in memory while the program runs.
pub struct Running {
    pub speech: speech::Engine,
}

impl Running {
    pub fn new(_config: &Config) -> std::result::Result<Self, String> {
        Ok(Self {
            speech: speech::Engine::default(),
        })
    }
}

pub fn create_tables(w: &Writer) -> Result<()> {
    speech::create_tables(w)?;
    Ok(())
}

pub fn routes(config: &Config) -> Router<App> {
    let mut router = Router::new();
    if config.apps.speech {
        router = router.merge(speech::routes(&config.speech));
    }
    if config.apps.use_alerts() {
        router = router.merge(alerts::routes());
    }
    router
}

/// Menu entries of the enabled apps: address, label and the role that sees it.
/// The first one a person may see is their start page.
pub fn menu(config: &Config) -> Vec<(&'static str, &'static str, Role)> {
    let mut menu = Vec::new();
    if config.apps.speech {
        menu.extend(speech::MENU);
    }
    if config.apps.use_alerts() {
        menu.push(alerts::MENU);
    }
    menu
}

pub fn start_jobs(app: &App) {
    if app.config.apps.speech {
        tokio::spawn(speech::run_work(app.clone()));
    }
}

/// Runs every hour.
pub fn tidy(app: &App) -> Result<()> {
    speech::forget_old(app)?;
    Ok(())
}

