mod core;
mod gui;
mod utils;

fn main() -> Result<(), eframe::Error> {
    gui::launch_app()
}