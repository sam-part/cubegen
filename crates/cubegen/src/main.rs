use color_eyre::eyre::{OptionExt, Result};

use app::App;
use config::Config;

mod app;
mod config;
mod ui;

fn main() -> Result<()> {
    color_eyre::install()?;

    if std::env::args_os().any(|arg| arg == "--config") {
        let path = Config::path().ok_or_eyre("no home directory to find the config in")?;
        println!("{}", path.display());
        return Ok(());
    }

    let mut app = App::new(Config::load()?);
    ratatui::run(|terminal| app.run(terminal))
}
