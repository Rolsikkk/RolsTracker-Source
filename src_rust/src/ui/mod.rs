pub mod app;
pub mod view_main;
pub mod view_picker;
pub mod view_skins;

use app::{App, ViewMode};
use ratatui::Frame;

pub fn render(f: &mut Frame, app: &mut App) {
    match app.mode {
        ViewMode::Main => {
            view_main::render_main(f, app);
        }
        ViewMode::AutoPicker => {
            view_picker::render_picker(f, app);
        }
        ViewMode::SkinsInspector => {
            view_skins::render_skins(f, app);
        }
    }
}
