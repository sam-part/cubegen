use color_eyre::eyre::Result;

use app::App;

mod app;
mod ui;

fn main() -> Result<()> {
    color_eyre::install()?;

    let mut app = App::new();
    ratatui::run(|terminal| app.run(terminal))
}
