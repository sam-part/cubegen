use color_eyre::eyre::Result;

use app::App;

mod app;

fn main() -> Result<()> {
    color_eyre::install()?;

    let _app = App::new();

    Ok(())
}
