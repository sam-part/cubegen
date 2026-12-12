use color_eyre::eyre::Result;

use app::App;

mod app;

fn main() -> Result<()> {
    color_eyre::install()?;

    let mut app = App::new();
    ratatui::run(|terminal| app.run(terminal))
}
