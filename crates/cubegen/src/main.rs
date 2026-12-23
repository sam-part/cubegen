use color_eyre::eyre::Result;

use app::App;
use config::Config;

mod app;
mod config;
mod ui;

fn main() -> Result<()> {
    color_eyre::install()?;

    let mut app = App::new(Config::default());
    ratatui::run(|terminal| app.run(terminal))
}
