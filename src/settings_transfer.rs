use crate::config::Config;
use anyhow::{Context, Result};
use ashpd::desktop::ResponseError;
use ashpd::desktop::file_chooser::{FileFilter, SelectedFiles};
use std::path::PathBuf;

pub enum Outcome {
    Imported(Config),
    Exported,
    Cancelled,
}

/// Run on a worker thread so the native file chooser never blocks the popup.
pub fn transfer(export: Option<Config>) -> Result<Outcome> {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()?;
    let Some(path) = runtime.block_on(choose_file(export.is_some()))? else {
        return Ok(Outcome::Cancelled);
    };
    match export {
        Some(cfg) => {
            cfg.write_to(&path)?;
            Ok(Outcome::Exported)
        }
        None => Ok(Outcome::Imported(Config::read_from(&path)?)),
    }
}

async fn choose_file(export: bool) -> Result<Option<PathBuf>> {
    // Keep the connection on this worker's runtime; ashpd's cached connection
    // would outlive it and stop processing subsequent chooser requests.
    let connection = zbus::Connection::session().await?;
    let filter = FileFilter::new("Settings (*.toml)").glob("*.toml");
    let selection = async {
        if export {
            SelectedFiles::save_file()
                .connection(Some(connection))
                .title("Export AI Translate settings")
                .accept_label("Export")
                .current_name("ai-translate-settings.toml")
                .filter(filter)
                .modal(true)
                .send()
                .await?
                .response()
        } else {
            SelectedFiles::open_file()
                .connection(Some(connection))
                .title("Import AI Translate settings")
                .accept_label("Import")
                .filter(filter)
                .modal(true)
                .send()
                .await?
                .response()
        }
    }
    .await;
    let files = match selection {
        Ok(files) => files,
        Err(ashpd::Error::Response(ResponseError::Cancelled)) => return Ok(None),
        Err(error) => return Err(error).context("opening settings file chooser"),
    };
    let uri = files.uris().first().context("no settings file selected")?;
    let path = url::Url::parse(uri.as_str())?
        .to_file_path()
        .map_err(|_| anyhow::anyhow!("select a local settings file"))?;
    Ok(Some(path))
}
