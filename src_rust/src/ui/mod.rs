pub mod app;
pub mod modals;
pub mod view_main;
pub mod view_picker;
pub mod view_skins;
pub mod widgets;

use app::{App, ViewMode};
use ratatui::Frame;

pub fn render(f: &mut Frame, app: &mut App) {
    let area = f.area();

    if app.show_first_run_modal {
        modals::render_first_run_modal(f, area, app);
    } else if app.show_open_log_modal {
        view_main::render_main(f, app);
        modals::render_open_log_modal(f, area, app);
    } else if app.show_update_modal {
        modals::render_update_modal(f, area, app);
    } else if app.show_post_match {
        if app.post_match_start_time.elapsed().as_secs() >= 15 {
            app.show_post_match = false;
            render_active_view(f, app);
        } else {
            modals::render_post_match_overlay(f, area, app);
        }
    } else {
        render_active_view(f, app);
    }

    if app.show_restart_modal {
        modals::render_restart_modal(f, area, app);
    }
}

fn render_active_view(f: &mut Frame, app: &mut App) {
    match app.mode {
        ViewMode::Main => view_main::render_main(f, app),
        ViewMode::PlayerStats => view_skins::render_player_profile(f, app),
        ViewMode::AgentPick => view_picker::render_picker(f, app),
    }
}
