mod config;
mod opencode;
mod phases;
mod ui;

use config::ConfigStore;
use opencode::OpencodePaths;
use ui::App;

fn main() {
    if let Err(error) = run() {
        eprintln!("{error}");
        std::process::exit(1);
    }
}

fn run() -> Result<(), Box<dyn std::error::Error>> {
    let config_store = ConfigStore::try_default()?;
    let config = config_store.load()?;
    let opencode_paths = OpencodePaths::try_default()?;

    let mut app = App::new(config_store, opencode_paths, config);
    app.run()?;
    Ok(())
}
