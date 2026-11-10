use std::collections::HashMap;
use std::io::stdout;
use std::sync::Arc;
use std::time::Duration;

use crossterm::{
    event::{self, DisableMouseCapture, EnableMouseCapture, Event, KeyCode, KeyEventKind, MouseButton, MouseEventKind},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{backend::CrosstermBackend, Terminal};
use tokio::sync::Mutex;

mod agents;
mod discord;
mod parties;
mod riot;
mod skins;
mod tpm;
mod tracker;
mod ui;
mod window;

use agents::AgentDatabase;
use discord::DiscordRpc;
use riot::{
    endpoints::{
        dodge_match, fetch_mmr, get_live_match_state, get_owned_agents, lock_in_agent,
        make_riot_headers, resolve_display_names, update_names_from_local_chat,
    },
    lockfile::read_lockfile,
    models::{Lockfile, Session},
    session::get_session,
};
use skins::WeaponDb;
use ui::app::{App, ViewMode};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // 1. Set optimal window size (1120x700, 120 cols x 35 lines)
    window::apply_optimal_window_size();

    // 2. HTTP Clients
    let riot_client = reqwest::Client::builder()
        .danger_accept_invalid_certs(true)
        .timeout(Duration::from_secs(5))
        .build()?;

    let general_client = reqwest::Client::builder()
        .timeout(Duration::from_secs(6))
        .build()?;

    // 3. Load databases
    let agent_db = AgentDatabase::load_or_fetch(&general_client).await;
    let weapon_db = WeaponDb::load_or_fetch(&general_client).await;

    // 4. Initialize Shared App State
    let app = Arc::new(Mutex::new(App::new(agent_db, weapon_db)));

    // 5. Setup Terminal with Mouse Capture
    enable_raw_mode()?;
    execute!(stdout(), EnterAlternateScreen, EnableMouseCapture)?;
    let mut terminal = Terminal::new(CrosstermBackend::new(stdout()))?;

    // 6. Discord RPC & Telemetry
    let mut discord_rpc = DiscordRpc::new();
    discord_rpc.update_presence("В приложении", "RolsTracker [Rust]");

    let client_id = tpm::get_client_id();

    // 7. Background Polling Task
    let app_poll = Arc::clone(&app);
    let riot_c = riot_client.clone();
    let gen_c = general_client.clone();

    tokio::spawn(async move {
        let mut name_cache: HashMap<String, (String, String)> = HashMap::new();
        let mut history_cache: HashMap<String, Vec<String>> = HashMap::new();
        let mut cached_lock: Option<Lockfile>;
        let mut cached_session: Option<Session> = None;

        loop {
            // Check lockfile
            let new_lock = read_lockfile();
            let is_connected = new_lock.is_some();
            if let Some(lock) = new_lock {
                cached_lock = Some(lock.clone());
                if cached_session.is_none() {
                    cached_session = get_session(&lock, &riot_c).await;
                }
            } else {
                cached_lock = None;
                cached_session = None;
            }

            {
                let mut a = app_poll.lock().await;
                a.client_connected = is_connected;
            }

            if let (Some(lock), Some(session)) = (&cached_lock, &cached_session) {
                // Streamer mode bypass
                update_names_from_local_chat(lock, &riot_c, &mut name_cache).await;

                // Live match state
                let mut state = get_live_match_state(session, &riot_c).await;

                // Always fetch local player's loadout if in lobby or game
                if !session.puuid.is_empty() {
                    let has_local_loadout = {
                        let a = app_poll.lock().await;
                        a.player_loadouts.contains_key(&session.puuid)
                    };

                    if !has_local_loadout {
                        let my_loadout_url = format!("https://{}/personalization/v2/players/{}/playerloadout", session.pd_host, session.puuid);
                        let headers = make_riot_headers(session);
                        if let Ok(res) = riot_c.get(&my_loadout_url).headers(headers).send().await {
                            if res.status() == 200 {
                                if let Ok(j) = res.json::<serde_json::Value>().await {
                                    let mut a = app_poll.lock().await;
                                    let parsed = a.weapon_db.parse_loadouts_json(&j, &session.puuid);
                                    for (k, v) in parsed {
                                        a.player_loadouts.insert(k, v);
                                    }
                                }
                            }
                        }
                    }
                }

                if state.phase != "none" {
                    // Fetch owned agents for auto-pick if not loaded
                    {
                        let a = app_poll.lock().await;
                        if a.owned_agents.is_empty() {
                            drop(a);
                            let owned = get_owned_agents(session, &riot_c).await;
                            let mut a = app_poll.lock().await;
                            a.owned_agents = owned;
                        }
                    }

                    // Resolve player names & streamer bypass
                    resolve_display_names(session, &riot_c, &mut state.players, &name_cache).await;

                    // Fetch MMR and Tracker.gg stats
                    for p in state.players.iter_mut() {
                        if p.rank_tier == 0 {
                            if let Some((tier, rr, wins, losses, peak_t, peak_r)) = fetch_mmr(session, &riot_c, &p.puuid).await {
                                p.rank_tier = tier;
                                p.rank_rr = rr;
                                p.rank_wins = wins;
                                p.rank_losses = losses;
                                p.rank_peak_tier = peak_t;
                                p.rank_peak_rr = peak_r;
                            }
                        }

                        if !p.stats.is_loaded && !p.game_name.is_empty() && p.game_name != "Player" {
                            p.stats = tracker::fetch_tracker_stats(&gen_c, &p.game_name, &p.tag_line).await;
                        }
                    }

                    // Fetch match loadouts from coregame or per-player
                    if state.phase == "coregame" {
                        let loadouts_url = format!("https://{}/core-game/v1/matches/{}/loadouts", session.glz_host, state.match_id);
                        let headers = make_riot_headers(session);
                        if let Ok(l_res) = riot_c.get(&loadouts_url).headers(headers.clone()).send().await {
                            if l_res.status() == 200 {
                                if let Ok(j) = l_res.json::<serde_json::Value>().await {
                                    let mut a = app_poll.lock().await;
                                    let parsed = a.weapon_db.parse_loadouts_json(&j, "");
                                    for (k, v) in parsed {
                                        a.player_loadouts.insert(k, v);
                                    }
                                }
                            }
                        }
                    }

                    // Also fetch per-player loadout for any player without loadout
                    for p in &state.players {
                        let has_it = {
                            let a = app_poll.lock().await;
                            a.player_loadouts.contains_key(&p.puuid)
                        };
                        if !has_it && !p.puuid.is_empty() {
                            let url = format!("https://{}/personalization/v2/players/{}/playerloadout", session.pd_host, p.puuid);
                            let headers = make_riot_headers(session);
                            if let Ok(res) = riot_c.get(&url).headers(headers).send().await {
                                if res.status() == 200 {
                                    if let Ok(j) = res.json::<serde_json::Value>().await {
                                        let mut a = app_poll.lock().await;
                                        let parsed = a.weapon_db.parse_loadouts_json(&j, &p.puuid);
                                        for (k, v) in parsed {
                                            a.player_loadouts.insert(k, v);
                                        }
                                    }
                                }
                            }
                        }
                    }

                    // Check loadout collections for each player
                    {
                        let a = app_poll.lock().await;
                        for p in state.players.iter_mut() {
                            if let Some(loadout) = a.player_loadouts.get(&p.puuid) {
                                let skins_vec: Vec<_> = loadout.weapons.values().cloned().collect();
                                skins::check_special_collections(&skins_vec, p);
                            }
                        }
                    }

                    // Detect parties from recent 20 matches
                    let detected_parties = parties::detect_parties(session, &riot_c, &state, &mut history_cache).await;
                    for p in state.players.iter_mut() {
                        if let Some(party_info) = detected_parties.get(&p.puuid) {
                            p.detected_party_size = party_info.party_size;
                            p.detected_shared_matches = party_info.shared_matches;
                            p.detected_party_label = party_info.party_label.clone();
                        }
                    }

                    // Auto-pick agent if pregame and agent fixed
                    {
                        let a = app_poll.lock().await;
                        if state.phase == "pregame" && !a.fixed_agent_uuid.is_empty() {
                            let match_id = state.match_id.clone();
                            let agent_uuid = a.fixed_agent_uuid.clone();
                            drop(a);
                            let _ = lock_in_agent(session, &riot_c, &match_id, &agent_uuid).await;
                        }
                    }

                    // Update UI state
                    let mut a = app_poll.lock().await;
                    a.status_message = format!("Синхронизировано ({} игроков)", state.players.len());
                    a.match_state = state;
                } else {
                    let mut a = app_poll.lock().await;
                    a.status_message = "Клиент Valorant активен. В ожидании матча...".to_string();
                    a.match_state.phase = "none".to_string();
                }
            } else {
                let mut a = app_poll.lock().await;
                a.status_message = "Ожидание запуска игры Valorant...".to_string();
            }

            tokio::time::sleep(Duration::from_millis(3000)).await;
        }
    });

    // 8. Periodic Telemetry Heartbeat (every 60s)
    let c_id = client_id.clone();
    let gen_c_hb = general_client.clone();
    let app_hb = Arc::clone(&app);
    tokio::spawn(async move {
        loop {
            let phase = {
                let a = app_hb.lock().await;
                a.match_state.phase.clone()
            };
            let is_alive = tpm::check_heartbeat(&gen_c_hb, &c_id, &phase, phase != "none").await;
            if !is_alive {
                std::process::exit(1);
            }
            tokio::time::sleep(Duration::from_secs(60)).await;
        }
    });

    // 9. Main Event & Render Loop
    loop {
        // Render
        {
            let mut a = app.lock().await;
            a.frame_count = a.frame_count.wrapping_add(1);
            terminal.draw(|f| ui::render(f, &mut a))?;
        }

        // Handle Events (Tick 33ms ~30 FPS)
        if event::poll(Duration::from_millis(33))? {
            match event::read()? {
                // Mouse event support (Clicking, Hovering, Scrolling)
                Event::Mouse(mouse_event) => {
                    let mut a = app.lock().await;
                    a.mouse_x = mouse_event.column;
                    a.mouse_y = mouse_event.row;

                    match mouse_event.kind {
                        MouseEventKind::Down(MouseButton::Left) => {
                            a.mouse_down = true;
                            a.handle_mouse_click(mouse_event.column, mouse_event.row);
                        }
                        MouseEventKind::Up(MouseButton::Left) => {
                            a.mouse_down = false;
                        }
                        MouseEventKind::ScrollDown => {
                            a.next_player();
                        }
                        MouseEventKind::ScrollUp => {
                            a.prev_player();
                        }
                        _ => {}
                    }
                }

                // Keyboard events
                Event::Key(key) => {
                    if key.kind == KeyEventKind::Press {
                        let mut a = app.lock().await;

                        match a.mode {
                            ViewMode::Main => {
                                if a.dodge_confirm {
                                    match key.code {
                                        KeyCode::Char('y') | KeyCode::Char('Y') => {
                                            a.dodge_confirm = false;
                                            let match_id = a.match_state.match_id.clone();
                                            if let Some(session) = get_session(&read_lockfile().unwrap_or_default(), &riot_client).await {
                                                let _ = dodge_match(&session, &riot_client, &match_id).await;
                                            }
                                        }
                                        _ => {
                                            a.dodge_confirm = false;
                                        }
                                    }
                                } else {
                                    match key.code {
                                        KeyCode::Char('q') | KeyCode::Char('Q') => {
                                            a.should_quit = true;
                                        }
                                        KeyCode::Down | KeyCode::Char('j') => {
                                            a.next_player();
                                        }
                                        KeyCode::Up | KeyCode::Char('k') => {
                                            a.prev_player();
                                        }
                                        KeyCode::Char('p') | KeyCode::Char('P') => {
                                            a.mode = ViewMode::AutoPicker;
                                        }
                                        KeyCode::Char('s') | KeyCode::Char('S') => {
                                            let puuid_opt = a.get_selected_player_puuid()
                                                .or_else(|| a.match_state.players.first().map(|p| p.puuid.clone()));
                                            if let Some(puuid) = puuid_opt {
                                                a.selected_skin_player_puuid = puuid;
                                                a.mode = ViewMode::SkinsInspector;
                                            }
                                        }
                                        KeyCode::Char('d') | KeyCode::Char('D') => {
                                            if a.match_state.phase == "pregame" {
                                                a.dodge_confirm = true;
                                            }
                                        }
                                        _ => {}
                                    }
                                }
                            }
                            ViewMode::AutoPicker => match key.code {
                                KeyCode::Esc => {
                                    a.mode = ViewMode::Main;
                                }
                                KeyCode::Char('c') | KeyCode::Char('C') => {
                                    a.fixed_agent_uuid.clear();
                                    a.fixed_agent_name.clear();
                                }
                                KeyCode::Char('r') | KeyCode::Char('R') => {
                                    if let Ok(exe) = std::env::current_exe() {
                                        let _ = std::process::Command::new(exe).spawn();
                                        std::process::exit(0);
                                    }
                                }
                                _ => {}
                            },
                            ViewMode::SkinsInspector => match key.code {
                                KeyCode::Esc => {
                                    if a.selected_skin_detail.is_some() {
                                        a.selected_skin_detail = None;
                                    } else {
                                        a.mode = ViewMode::Main;
                                    }
                                }
                                KeyCode::Char('1') | KeyCode::Char('s') | KeyCode::Char('S') => {
                                    a.profile_tab = 0;
                                }
                                KeyCode::Char('2') | KeyCode::Char('t') | KeyCode::Char('T') => {
                                    a.profile_tab = 1;
                                }
                                KeyCode::Char('a') | KeyCode::Char('A') => {
                                    a.mode = ViewMode::AutoPicker;
                                }
                                KeyCode::Char('r') | KeyCode::Char('R') => {
                                    if let Ok(exe) = std::env::current_exe() {
                                        let _ = std::process::Command::new(exe).spawn();
                                        std::process::exit(0);
                                    }
                                }
                                _ => {}
                            },
                        }

                        if a.should_quit {
                            break;
                        }
                    }
                }
                _ => {}
            }
        }

        let a = app.lock().await;
        if a.should_quit {
            break;
        }
    }

    // 10. Cleanup & Restore Terminal
    disable_raw_mode()?;
    execute!(stdout(), LeaveAlternateScreen, DisableMouseCapture)?;
    println!("RolsTracker завершил работу.");
    Ok(())
}
