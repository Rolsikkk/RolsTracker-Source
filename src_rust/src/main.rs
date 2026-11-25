use std::collections::HashMap;
use std::io::stdout;
use std::sync::Arc;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use crossterm::{
    event::{
        self, DisableMouseCapture, EnableMouseCapture, Event, KeyCode, KeyEventKind, KeyModifiers,
        MouseButton, MouseEventKind,
    },
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{backend::CrosstermBackend, Terminal};
use serde_json::Value;
use tokio::sync::{mpsc, Mutex};

mod agents;
mod config;
mod discord;
mod parties;
mod riot;
mod skins;
mod tpm;
mod tracker;
mod ui;
mod updater;
mod window;

use agents::AgentDatabase;
use config::{load_settings, log_msg};
use discord::DiscordRpc;
use riot::{
    endpoints::{
        dodge_match, fetch_latest_competitive_update, fetch_mmr, fetch_penalties,
        get_live_match_state, get_owned_agents, get_presences_party_map, lock_in_agent,
        make_riot_headers, resolve_display_names, resolve_own_party, update_names_from_local_chat,
    },
    lockfile::read_lockfile,
    models::{Lockfile, MatchState, PostMatchInfo, Session},
    session::get_session,
};
use skins::{apply_loadout_to_player, WeaponDb};
use ui::app::{App, AppAction, ViewMode};

fn random_delay_4_to_6_secs() -> f64 {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.subsec_nanos() as u64)
        .unwrap_or(500_000_000);
    let frac = ((nanos ^ (std::process::id() as u64 * 2_654_435_761)) % 201) as f64 / 100.0;
    4.0 + frac
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let settings = load_settings();
    log_msg(&format!(
        "Starting Rust main() (setupCompleted={}, mode={})",
        settings.setup_completed, settings.install_mode
    ));

    // 1. Console & Window setup (120x31, 1080x680, disable QuickEdit, title "RolsTracker")
    window::setup_console_and_window(settings.window_width, settings.window_height);

    // 2. HTTP Clients
    let riot_client = reqwest::Client::builder()
        .danger_accept_invalid_certs(true)
        .timeout(Duration::from_secs(4))
        .build()?;

    let general_client = reqwest::Client::builder()
        .timeout(Duration::from_secs(6))
        .build()?;

    // 3. Verify TPM hardware ban status on startup & start AFK mouse tracker
    if !tpm::verify_device_ban_status(&general_client, &settings.client_id, &settings.tpm_device_id).await {
        tpm::show_ban_message_and_exit();
    }
    tpm::spawn_afk_tracker();

    // 4. Load Databases
    let weapon_db = WeaponDb::load_from_disk_and_spawn_refresh(general_client.clone());
    let agent_db = AgentDatabase::load_or_fetch(&general_client).await;

    // 5. Shared App State & Action Channel
    let (action_tx, mut action_rx) = mpsc::unbounded_channel::<AppAction>();
    let app = Arc::new(Mutex::new(App::new(
        settings.clone(),
        agent_db,
        weapon_db,
        action_tx,
    )));

    // 6. Discord RPC
    let discord_rpc = Arc::new(Mutex::new(DiscordRpc::new(settings.discord_client_id.clone())));
    {
        let mut rpc = discord_rpc.lock().await;
        rpc.update_presence("В приложении", "rolstracker.3fun.workers.dev");
    }

    // 7. Auto-update checker (every 4 minutes)
    {
        let app_upd = Arc::clone(&app);
        let gen_upd = general_client.clone();
        let gh_tok = settings.github_token.clone();
        tokio::spawn(async move {
            loop {
                updater::check_auto_update(&gen_upd, &app_upd, &gh_tok).await;
                tokio::time::sleep(Duration::from_secs(240)).await;
            }
        });
    }

    // 8. Telemetry Heartbeat (every 60s)
    {
        let app_hb = Arc::clone(&app);
        let gen_hb = general_client.clone();
        let c_id = settings.client_id.clone();
        let tpm_id = settings.tpm_device_id.clone();
        tokio::spawn(async move {
            tokio::time::sleep(Duration::from_secs(2)).await;
            loop {
                let phase = {
                    let a = app_hb.lock().await;
                    a.match_state.phase.clone()
                };
                if !tpm::check_heartbeat(&gen_hb, &c_id, &tpm_id, &phase).await {
                    tpm::show_ban_message_and_exit();
                }
                tokio::time::sleep(Duration::from_secs(60)).await;
            }
        });
    }

    // Shared latest session & lockfile for action worker
    let shared_session: Arc<Mutex<Option<Session>>> = Arc::new(Mutex::new(None));
    let shared_lock: Arc<Mutex<Option<Lockfile>>> = Arc::new(Mutex::new(None));

    // 9. Action Worker (handles button clicks asynchronously)
    {
        let app_act = Arc::clone(&app);
        let riot_act = riot_client.clone();
        let gen_act = general_client.clone();
        let sess_act = Arc::clone(&shared_session);
        let gh_tok = settings.github_token.clone();

        tokio::spawn(async move {
            while let Some(action) = action_rx.recv().await {
                let sess_opt = sess_act.lock().await.clone();
                match action {
                    AppAction::DodgeMatch(match_id) => {
                        if let Some(sess) = sess_opt {
                            let _ = dodge_match(&sess, &riot_act, &match_id).await;
                        }
                    }
                    AppAction::LockInAgent {
                        match_id,
                        agent_id,
                        agent_name,
                    } => {
                        if let Some(sess) = sess_opt {
                            let res = lock_in_agent(&sess, &riot_act, &match_id, &agent_id).await;
                            {
                                let mut a = app_act.lock().await;
                                a.is_locking_agent = false;
                                match &res {
                                    Ok(()) => {
                                        a.pick_status_msg = format!("[OK] УСПЕШНО ЗАБЛОКИРОВАН: {}!", agent_name);
                                    }
                                    Err(err) => {
                                        a.pick_status_msg = format!("[ОШИБКА] {}", err);
                                    }
                                }
                            }
                            if res.is_ok() {
                                tokio::time::sleep(Duration::from_millis(900)).await;
                                let mut a = app_act.lock().await;
                                a.mode = ViewMode::Main;
                            }
                        } else {
                            let mut a = app_act.lock().await;
                            a.is_locking_agent = false;
                            a.pick_status_msg = "[ОШИБКА] Сессия Riot не активна".to_string();
                        }
                    }
                    AppAction::FetchOwnedAgents => {
                        if let Some(sess) = sess_opt {
                            let owned = get_owned_agents(&sess, &riot_act).await;
                            if !owned.is_empty() {
                                let mut a = app_act.lock().await;
                                a.owned_agents = owned;
                            }
                        }
                    }
                    AppAction::RefreshLocalMmr(puuid) => {
                        if let Some(sess) = sess_opt {
                            if let Some(rk) = fetch_mmr(&sess, &riot_act, &puuid).await {
                                let mut a = app_act.lock().await;
                                a.rank_cache.insert(puuid.clone(), rk);
                                a.sync_selected_player();
                            }
                        }
                    }
                    AppAction::FetchPlayerLoadout(puuid) => {
                        if let Some(sess) = sess_opt {
                            let (match_id, phase, already_loaded, wdb) = {
                                let a = app_act.lock().await;
                                (
                                    a.match_state.match_id.clone(),
                                    a.match_state.phase.clone(),
                                    a.get_loadout(&puuid).is_some(),
                                    a.weapon_db.clone(),
                                )
                            };
                            if !already_loaded && !puuid.is_empty() {
                                let headers = make_riot_headers(&sess);
                                let mut loaded = false;
                                if !sess.pd_host.is_empty() {
                                    let url = format!(
                                        "https://{}/personalization/v2/players/{}/playerloadout",
                                        sess.pd_host, puuid
                                    );
                                    if let Ok(res) = riot_act.get(&url).headers(headers.clone()).send().await {
                                        if res.status() == 200 {
                                            if let Ok(j) = res.json::<Value>().await {
                                                let parsed = wdb.parse_loadouts_json(&j, &puuid);
                                                let mut a = app_act.lock().await;
                                                for (k, v) in parsed {
                                                    a.player_loadouts.insert(k, v);
                                                }
                                                a.sync_selected_player();
                                                loaded = true;
                                            }
                                        }
                                    }
                                }
                                if !loaded && !match_id.is_empty() && !sess.glz_host.is_empty() {
                                    let ep = if phase == "coregame" {
                                        format!("https://{}/core-game/v1/matches/{}/loadouts", sess.glz_host, match_id)
                                    } else {
                                        format!("https://{}/pregame/v1/matches/{}/loadouts", sess.glz_host, match_id)
                                    };
                                    if let Ok(res) = riot_act.get(&ep).headers(headers).send().await {
                                        if res.status() == 200 {
                                            if let Ok(j) = res.json::<Value>().await {
                                                let parsed = wdb.parse_loadouts_json(&j, &puuid);
                                                let mut a = app_act.lock().await;
                                                for (k, v) in parsed {
                                                    a.player_loadouts.insert(k, v);
                                                }
                                                a.sync_selected_player();
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                    AppAction::FetchPlayerStats {
                        puuid,
                        game_name,
                        tag_line,
                    } => {
                        if let Some(sess) = sess_opt {
                            let (rk, md_cache, adb, resolved_name, resolved_tag) = {
                                let a = app_act.lock().await;
                                let (rn, rt) = if game_name.is_empty() || game_name == "Player" || tag_line.is_empty() {
                                    a.name_cache
                                        .get(&puuid)
                                        .cloned()
                                        .unwrap_or((game_name, tag_line))
                                } else {
                                    (game_name, tag_line)
                                };
                                (
                                    a.rank_cache.get(&puuid).cloned(),
                                    Arc::clone(&a.match_details_cache),
                                    AgentDatabase {
                                        agents: a.agent_db.agents.clone(),
                                        maps: a.agent_db.maps.clone(),
                                    },
                                    rn,
                                    rt,
                                )
                            };
                            let st = tracker::fetch_player_stats(
                                &gen_act,
                                &riot_act,
                                &sess,
                                &puuid,
                                &resolved_name,
                                &resolved_tag,
                                rk.as_ref(),
                                &md_cache,
                                &adb,
                            )
                            .await;
                            let mut a = app_act.lock().await;
                            a.stats_fetching.remove(&puuid);
                            a.stats_cache.insert(puuid.clone(), st.clone());
                            for p in &mut a.match_state.players {
                                if p.puuid == puuid {
                                    p.stats = st.clone();
                                    p.is_loading = false;
                                }
                            }
                            if a.selected_puuid == puuid {
                                a.selected_player_info.stats = st;
                                a.selected_player_info.is_loading = false;
                            }
                        }
                    }
                    AppAction::StartUpdateDownload => {
                        updater::start_update_download(gen_act.clone(), Arc::clone(&app_act), gh_tok.clone());
                    }
                }
            }
        });
    }

    // 10. Background Polling Task
    {
        let app_poll = Arc::clone(&app);
        let riot_c = riot_client.clone();
        let gen_c = general_client.clone();
        let rpc_poll = Arc::clone(&discord_rpc);
        let sess_shared = Arc::clone(&shared_session);
        let lock_shared = Arc::clone(&shared_lock);

        tokio::spawn(async move {
            let mut history_cache: HashMap<String, Vec<String>> = HashMap::new();
            let mut prev_lock: Option<Lockfile> = None;
            let mut consecutive_lock_fails = 0u32;
            let mut last_owned_puuid = String::new();
            let mut last_owned_attempt = Instant::now() - Duration::from_secs(60);
            let mut local_mmr_fetched = false;
            let mut last_loaded_match_id = String::new();
            let mut last_loadout_fetch = Instant::now() - Duration::from_secs(10);
            let mut last_party_check_match_id = String::new();
            let mut last_party_check = Instant::now() - Duration::from_secs(10);
            let mut last_auto_picked_match_id = String::new();
            let auto_pick_in_progress = Arc::new(std::sync::atomic::AtomicBool::new(false));
            let mut prev_phase = "none".to_string();
            let mut last_checked_update_match_id = String::new();
            let mut last_penalty_check = Instant::now() - Duration::from_secs(60);
            let mut last_offline_rpc = Instant::now() - Duration::from_secs(30);
            let mut last_idle_rpc = Instant::now() - Duration::from_secs(30);
            let mut last_check = Instant::now() - Duration::from_secs(10);

            loop {
                let (cur_phase, agent_fixed) = {
                    let a = app_poll.lock().await;
                    (a.match_state.phase.clone(), a.agent_fixed)
                };
                let poll_interval = if cur_phase == "coregame" {
                    5
                } else if cur_phase == "pregame" {
                    3
                } else if agent_fixed {
                    2
                } else {
                    4
                };

                if last_check.elapsed().as_secs() >= poll_interval {
                    last_check = Instant::now();

                    let mut new_lock = read_lockfile();
                    if new_lock.is_none() {
                        consecutive_lock_fails += 1;
                        if last_offline_rpc.elapsed().as_secs() >= 5 {
                            last_offline_rpc = Instant::now();
                            let mut rpc = rpc_poll.lock().await;
                            rpc.update_presence("В приложении", "RolsTracker");
                        }
                        if consecutive_lock_fails < 4 && prev_lock.is_some() {
                            new_lock = prev_lock.clone();
                        }
                    } else {
                        consecutive_lock_fails = 0;
                    }

                    let mut new_state = MatchState {
                        phase: "none".to_string(),
                        ..Default::default()
                    };
                    let mut new_session: Option<Session> = None;

                    if let Some(ref lock) = new_lock {
                        {
                            let mut a = app_poll.lock().await;
                            a.client_connected = true;
                        }
                        new_session = get_session(lock, &riot_c, &gen_c).await;
                        if let Some(ref sess) = new_session {
                            *sess_shared.lock().await = Some(sess.clone());
                            *lock_shared.lock().await = Some(lock.clone());

                            {
                                let mut a = app_poll.lock().await;
                                a.local_puuid = sess.puuid.clone();
                                a.server_region = sess.region.clone();
                            }

                            // Fetch owned agents
                            let owned_len = {
                                let a = app_poll.lock().await;
                                a.owned_agents.len()
                            };
                            if (last_owned_puuid != sess.puuid
                                || (owned_len <= 5 && last_owned_attempt.elapsed().as_secs() >= 10))
                                && !sess.access_token.is_empty()
                            {
                                last_owned_puuid = sess.puuid.clone();
                                last_owned_attempt = Instant::now();
                                let s_cl = sess.clone();
                                let rc_cl = riot_c.clone();
                                let app_cl = Arc::clone(&app_poll);
                                tokio::spawn(async move {
                                    let owned = get_owned_agents(&s_cl, &rc_cl).await;
                                    if !owned.is_empty() {
                                        let mut a = app_cl.lock().await;
                                        a.owned_agents = owned;
                                    }
                                });
                            }

                            // Fetch local MMR once on startup
                            if !local_mmr_fetched && !sess.puuid.is_empty() {
                                local_mmr_fetched = true;
                                let s_cl = sess.clone();
                                let rc_cl = riot_c.clone();
                                let app_cl = Arc::clone(&app_poll);
                                tokio::spawn(async move {
                                    if let Some(rk) = fetch_mmr(&s_cl, &rc_cl, &s_cl.puuid).await {
                                        let mut a = app_cl.lock().await;
                                        a.rank_cache.insert(s_cl.puuid.clone(), rk);
                                    }
                                });
                            }

                            // Live match state
                            new_state = get_live_match_state(sess, &riot_c).await;

                            if !new_state.is_error && new_state.phase != "none" {
                                resolve_own_party(sess, &riot_c, &mut new_state.players).await;

                                // Discord RPC
                                {
                                    let map_name = {
                                        let a = app_poll.lock().await;
                                        let m = a.agent_db.get_map_name(&new_state.map_id);
                                        if m.is_empty() { "RolsTracker".to_string() } else { format!("Карта: {}", m) }
                                    };
                                    let mut rpc = rpc_poll.lock().await;
                                    if new_state.phase == "coregame" {
                                        rpc.update_presence("В матче", &map_name);
                                    } else {
                                        rpc.update_presence("Выбор агента", &map_name);
                                    }
                                }

                                // Streamer bypass + party presences
                                let mut local_name_cache = {
                                    let a = app_poll.lock().await;
                                    a.name_cache.clone()
                                };
                                update_names_from_local_chat(lock, &riot_c, &mut local_name_cache).await;
                                let presence_party_map = get_presences_party_map(lock, &riot_c).await;

                                for p in &mut new_state.players {
                                    if (p.game_name.is_empty() || p.game_name == "Player")
                                        && local_name_cache.contains_key(&p.puuid)
                                    {
                                        let (gn, tl) = &local_name_cache[&p.puuid];
                                        if !gn.is_empty() && gn != "Player" {
                                            p.game_name = gn.clone();
                                            p.tag_line = tl.clone();
                                        }
                                    }
                                    if p.party_id.is_empty() {
                                        if let Some(pid) = presence_party_map.get(&p.puuid) {
                                            p.party_id = pid.clone();
                                        }
                                    }
                                }

                                resolve_display_names(sess, &riot_c, &mut new_state.players, &mut local_name_cache).await;
                                {
                                    let mut a = app_poll.lock().await;
                                    a.name_cache = local_name_cache;
                                }

                                // Trigger async MMR & Stats for uncached players
                                let mut mmr_delay = 0u64;
                                let mut stats_delay = 0u64;
                                for p in &mut new_state.players {
                                    if p.puuid.is_empty() {
                                        continue;
                                    }
                                    let (cached_rk, cached_st, already_mmr, already_st) = {
                                        let mut a = app_poll.lock().await;
                                        let rk = a.rank_cache.get(&p.puuid).cloned();
                                        let st = a.stats_cache.get(&p.puuid).cloned();
                                        let mmr_key = format!("{}_mmr", p.puuid);
                                        let f_mmr = a.stats_fetching.contains(&mmr_key);
                                        let f_st = a.stats_fetching.contains(&p.puuid);
                                        if rk.is_none() && !f_mmr {
                                            a.stats_fetching.insert(mmr_key);
                                        }
                                        if st.is_none() && !f_st {
                                            a.stats_fetching.insert(p.puuid.clone());
                                        }
                                        (rk, st, f_mmr, f_st)
                                    };

                                    if let Some(rk) = cached_rk {
                                        p.rank_tier = rk.tier;
                                        p.rank_rr = rk.rr;
                                        p.rank_wins = rk.wins;
                                        p.rank_losses = rk.losses;
                                        p.rank_peak_tier = rk.peak_tier;
                                        p.rank_peak_rr = rk.peak_rr;
                                    } else if !already_mmr {
                                        let s_cl = sess.clone();
                                        let rc_cl = riot_c.clone();
                                        let app_cl = Arc::clone(&app_poll);
                                        let puuid = p.puuid.clone();
                                        let d = mmr_delay;
                                        mmr_delay += 100;
                                        tokio::spawn(async move {
                                            if d > 0 {
                                                tokio::time::sleep(Duration::from_millis(d)).await;
                                            }
                                            if let Some(rk) = fetch_mmr(&s_cl, &rc_cl, &puuid).await {
                                                let mut a = app_cl.lock().await;
                                                a.rank_cache.insert(puuid.clone(), rk.clone());
                                                for lp in &mut a.match_state.players {
                                                    if lp.puuid == puuid {
                                                        lp.rank_tier = rk.tier;
                                                        lp.rank_rr = rk.rr;
                                                        lp.rank_wins = rk.wins;
                                                        lp.rank_losses = rk.losses;
                                                        lp.rank_peak_tier = rk.peak_tier;
                                                        lp.rank_peak_rr = rk.peak_rr;
                                                    }
                                                }
                                            }
                                            let mut a = app_cl.lock().await;
                                            a.stats_fetching.remove(&format!("{}_mmr", puuid));
                                        });
                                    }

                                    if let Some(st) = cached_st {
                                        p.stats = st;
                                        p.is_loading = false;
                                    } else {
                                        p.is_loading = true;
                                        if !already_st {
                                            let s_cl = sess.clone();
                                            let rc_cl = riot_c.clone();
                                            let gc_cl = gen_c.clone();
                                            let app_cl = Arc::clone(&app_poll);
                                            let puuid = p.puuid.clone();
                                            let gname = p.game_name.clone();
                                            let tline = p.tag_line.clone();
                                            let d = stats_delay;
                                            stats_delay += 60;
                                            tokio::spawn(async move {
                                                if d > 0 {
                                                    tokio::time::sleep(Duration::from_millis(d)).await;
                                                }
                                                let (rk, md_cache, adb) = {
                                                    let a = app_cl.lock().await;
                                                    (
                                                        a.rank_cache.get(&puuid).cloned(),
                                                        Arc::clone(&a.match_details_cache),
                                                        AgentDatabase {
                                                            agents: a.agent_db.agents.clone(),
                                                            maps: a.agent_db.maps.clone(),
                                                        },
                                                    )
                                                };
                                                let st = tracker::fetch_player_stats(
                                                    &gc_cl,
                                                    &rc_cl,
                                                    &s_cl,
                                                    &puuid,
                                                    &gname,
                                                    &tline,
                                                    rk.as_ref(),
                                                    &md_cache,
                                                    &adb,
                                                )
                                                .await;
                                                let mut a = app_cl.lock().await;
                                                a.stats_fetching.remove(&puuid);
                                                a.stats_cache.insert(puuid.clone(), st.clone());
                                                for lp in &mut a.match_state.players {
                                                    if lp.puuid == puuid {
                                                        lp.stats = st.clone();
                                                        lp.is_loading = false;
                                                    }
                                                }
                                            });
                                        }
                                    }
                                }

                                // Update match loadouts (coregame / pregame + per-player fallback)
                                let match_changed = last_loaded_match_id != new_state.match_id;
                                if match_changed {
                                    let mut a = app_poll.lock().await;
                                    a.player_loadouts.clear();
                                    last_loaded_match_id = new_state.match_id.clone();
                                }
                                let all_loadouts_ok = {
                                    let a = app_poll.lock().await;
                                    new_state.players.iter().filter(|p| !p.puuid.is_empty()).all(|p| a.get_loadout(&p.puuid).is_some())
                                };
                                if (!all_loadouts_ok || match_changed) && (match_changed || last_loadout_fetch.elapsed().as_secs() >= 2) {
                                    last_loadout_fetch = Instant::now();
                                    let s_cl = sess.clone();
                                    let rc_cl = riot_c.clone();
                                    let app_cl = Arc::clone(&app_poll);
                                    let m_id = new_state.match_id.clone();
                                    let ph = new_state.phase.clone();
                                    let puuids: Vec<String> = new_state.players.iter().map(|p| p.puuid.clone()).filter(|s| !s.is_empty()).collect();
                                    tokio::spawn(async move {
                                        let headers = make_riot_headers(&s_cl);
                                        let wdb = {
                                            let a = app_cl.lock().await;
                                            a.weapon_db.clone()
                                        };
                                        let ep = if ph == "coregame" {
                                            format!("https://{}/core-game/v1/matches/{}/loadouts", s_cl.glz_host, m_id)
                                        } else {
                                            format!("https://{}/pregame/v1/matches/{}/loadouts", s_cl.glz_host, m_id)
                                        };
                                        if let Ok(res) = rc_cl.get(&ep).headers(headers.clone()).send().await {
                                            if res.status() == 200 {
                                                if let Ok(j) = res.json::<Value>().await {
                                                    let parsed = wdb.parse_loadouts_json(&j, "");
                                                    let mut a = app_cl.lock().await;
                                                    for (k, v) in parsed {
                                                        a.player_loadouts.insert(k, v);
                                                    }
                                                }
                                            }
                                        }
                                        for pid in puuids {
                                            let has = {
                                                let a = app_cl.lock().await;
                                                a.get_loadout(&pid).is_some()
                                            };
                                            if !has {
                                                let url = format!("https://{}/personalization/v2/players/{}/playerloadout", s_cl.pd_host, pid);
                                                if let Ok(res) = rc_cl.get(&url).headers(headers.clone()).send().await {
                                                    if res.status() == 200 {
                                                        if let Ok(j) = res.json::<Value>().await {
                                                            let parsed = wdb.parse_loadouts_json(&j, &pid);
                                                            let mut a = app_cl.lock().await;
                                                            for (k, v) in parsed {
                                                                a.player_loadouts.insert(k, v);
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    });
                                }

                                // Detect parties from recent 20 matches
                                let party_match_changed = last_party_check_match_id != new_state.match_id;
                                let all_hist_cached = new_state
                                    .players
                                    .iter()
                                    .filter(|p| !p.puuid.is_empty())
                                    .all(|p| history_cache.contains_key(&p.puuid));
                                if (party_match_changed || !all_hist_cached)
                                    && (party_match_changed || last_party_check.elapsed().as_secs() >= 4)
                                {
                                    last_party_check_match_id = new_state.match_id.clone();
                                    last_party_check = Instant::now();
                                    let detected = parties::detect_parties(sess, &riot_c, &new_state, &mut history_cache).await;
                                    {
                                        let mut a = app_poll.lock().await;
                                        a.detected_parties = detected;
                                    }
                                }
                            } else if !new_state.is_error {
                                last_loaded_match_id.clear();
                                last_party_check_match_id.clear();
                                {
                                    let mut a = app_poll.lock().await;
                                    a.detected_parties.clear();
                                }
                                // Fetch local player loadout in lobby
                                if !sess.puuid.is_empty() {
                                    let has_local = {
                                        let a = app_poll.lock().await;
                                        a.get_loadout(&sess.puuid).is_some()
                                    };
                                    if !has_local {
                                        let s_cl = sess.clone();
                                        let rc_cl = riot_c.clone();
                                        let app_cl = Arc::clone(&app_poll);
                                        tokio::spawn(async move {
                                            let headers = make_riot_headers(&s_cl);
                                            let url = format!(
                                                "https://{}/personalization/v2/players/{}/playerloadout",
                                                s_cl.pd_host, s_cl.puuid
                                            );
                                            if let Ok(res) = rc_cl.get(&url).headers(headers).send().await {
                                                if res.status() == 200 {
                                                    if let Ok(j) = res.json::<Value>().await {
                                                        let mut a = app_cl.lock().await;
                                                        let parsed = a.weapon_db.parse_loadouts_json(&j, &s_cl.puuid);
                                                        for (k, v) in parsed {
                                                            a.player_loadouts.insert(k, v);
                                                        }
                                                    }
                                                }
                                            }
                                        });
                                    }
                                }

                                if last_idle_rpc.elapsed().as_secs() >= 5 {
                                    last_idle_rpc = Instant::now();
                                    let mut rpc = rpc_poll.lock().await;
                                    rpc.update_presence("В главном меню", "rolstracker.3fun.workers.dev");
                                }
                            }

                            // Periodic penalties check (every 60s)
                            if last_penalty_check.elapsed().as_secs() >= 60 {
                                last_penalty_check = Instant::now();
                                let s_cl = sess.clone();
                                let rc_cl = riot_c.clone();
                                let app_cl = Arc::clone(&app_poll);
                                tokio::spawn(async move {
                                    if let Some(status) = fetch_penalties(&s_cl, &rc_cl).await {
                                        let mut a = app_cl.lock().await;
                                        a.penalties_status = status;
                                    }
                                });
                            }
                        }
                    } else {
                        let mut a = app_poll.lock().await;
                        a.client_connected = false;
                        a.match_state = MatchState {
                            phase: "none".to_string(),
                            ..Default::default()
                        };
                    }

                    prev_lock = new_lock.clone();

                    // Commit match state
                    let (committed_phase, committed_match_id, should_auto_pick, fixed_uuid, fixed_name) = {
                        let mut a = app_poll.lock().await;
                        if !new_state.is_error || new_lock.is_none() {
                            a.match_state = new_state;
                        }
                        if prev_phase == "none"
                            && (a.match_state.phase == "pregame" || a.match_state.phase == "coregame")
                            && a.mode == ViewMode::AgentPick
                        {
                            a.mode = ViewMode::Main;
                        }
                        if a.match_state.phase == "none" {
                            a.auto_pick_status_text.clear();
                            last_auto_picked_match_id.clear();
                        }
                        let trigger = a.match_state.phase == "pregame"
                            && a.agent_fixed
                            && !a.fixed_agent_uuid.is_empty()
                            && !a.match_state.match_id.is_empty()
                            && last_auto_picked_match_id != a.match_state.match_id
                            && !auto_pick_in_progress.load(std::sync::atomic::Ordering::Relaxed);

                        (
                            a.match_state.phase.clone(),
                            a.match_state.match_id.clone(),
                            trigger,
                            a.fixed_agent_uuid.clone(),
                            a.fixed_agent_name.clone(),
                        )
                    };

                    // Auto-pick with 4-6s random delay & live countdown
                    if should_auto_pick {
                        if let Some(sess) = new_session.clone() {
                            last_auto_picked_match_id = committed_match_id.clone();
                            auto_pick_in_progress.store(true, std::sync::atomic::Ordering::Relaxed);
                            let delay_sec = random_delay_4_to_6_secs();
                            let app_ap = Arc::clone(&app_poll);
                            let rc_ap = riot_c.clone();
                            let target_match_id = committed_match_id.clone();
                            let ap_flag = Arc::clone(&auto_pick_in_progress);

                            log_msg(&format!(
                                "[AUTO-PICK] Match found (pregame)! ID: {}. Auto-picking {} in {:.2}s...",
                                target_match_id, fixed_name, delay_sec
                            ));

                            tokio::spawn(async move {
                                let start = Instant::now();
                                let total_ms = (delay_sec * 1000.0) as i64;
                                loop {
                                    let elapsed_ms = start.elapsed().as_millis() as i64;
                                    let rem_ms = total_ms - elapsed_ms;
                                    if rem_ms <= 0 {
                                        break;
                                    }
                                    {
                                        let mut a = app_ap.lock().await;
                                        if a.match_state.phase != "pregame"
                                            || a.match_state.match_id != target_match_id
                                        {
                                            a.auto_pick_status_text.clear();
                                            ap_flag.store(false, std::sync::atomic::Ordering::Relaxed);
                                            return;
                                        }
                                        a.auto_pick_status_text = format!(
                                            "⚡ Авто-пик {} через {:.2}с...",
                                            fixed_name,
                                            rem_ms as f64 / 1000.0
                                        );
                                    }
                                    tokio::time::sleep(Duration::from_millis(100)).await;
                                }

                                {
                                    let mut a = app_ap.lock().await;
                                    if a.match_state.phase != "pregame"
                                        || a.match_state.match_id != target_match_id
                                    {
                                        a.auto_pick_status_text.clear();
                                        ap_flag.store(false, std::sync::atomic::Ordering::Relaxed);
                                        return;
                                    }
                                    a.auto_pick_status_text = format!("⚡ Пикаем {}...", fixed_name);
                                }

                                let res = lock_in_agent(&sess, &rc_ap, &target_match_id, &fixed_uuid).await;
                                let mut a = app_ap.lock().await;
                                ap_flag.store(false, std::sync::atomic::Ordering::Relaxed);
                                match res {
                                    Ok(()) => {
                                        log_msg(&format!("[AUTO-PICK] SUCCESS! Agent locked: {}", fixed_name));
                                        a.auto_pick_status_text = format!("✔ УСПЕШНО ВЫБРАН: {}", fixed_name);
                                    }
                                    Err(err) => {
                                        log_msg(&format!("[AUTO-PICK] FAILED: {}", err));
                                        a.auto_pick_status_text = format!("✖ ОШИБКА: {}", err);
                                    }
                                }
                            });
                        }
                    }

                    // Detect end of coregame -> fetch competitive updates for PostMatchOverlay
                    if prev_phase == "coregame" && committed_phase != "coregame" {
                        if let Some(sess) = new_session {
                            let app_pm = Arc::clone(&app_poll);
                            let rc_pm = riot_c.clone();
                            let prev_mid = last_checked_update_match_id.clone();
                            tokio::spawn(async move {
                                tokio::time::sleep(Duration::from_secs(2)).await;
                                for _ in 0..5 {
                                    if let Some(pmi) = fetch_latest_competitive_update(&sess, &rc_pm).await {
                                        if pmi.match_id != prev_mid {
                                            let mut a = app_pm.lock().await;
                                            if let Some(rk) = a.rank_cache.get_mut(&sess.puuid) {
                                                rk.rr = pmi.rr_after;
                                                if pmi.tier_after > 0 {
                                                    rk.tier = pmi.tier_after;
                                                }
                                            }
                                            a.post_match_info = pmi;
                                            a.post_match_start_time = Instant::now();
                                            a.show_post_match = true;
                                            break;
                                        }
                                    }
                                    tokio::time::sleep(Duration::from_secs(2)).await;
                                }
                            });
                            last_checked_update_match_id = committed_match_id;
                        }
                    }

                    prev_phase = committed_phase;
                }

                // Sync live players & selected player with caches
                {
                    let mut a = app_poll.lock().await;
                    let name_cache = a.name_cache.clone();
                    let rank_cache = a.rank_cache.clone();
                    let stats_cache = a.stats_cache.clone();
                    let loadouts = a.player_loadouts.clone();
                    let parties = a.detected_parties.clone();

                    for p in &mut a.match_state.players {
                        if let Some((gn, tl)) = name_cache.get(&p.puuid) {
                            p.game_name = gn.clone();
                            p.tag_line = tl.clone();
                        }
                        if let Some(rk) = rank_cache.get(&p.puuid) {
                            p.rank_tier = rk.tier;
                            p.rank_rr = rk.rr;
                            p.rank_wins = rk.wins;
                            p.rank_losses = rk.losses;
                            p.rank_peak_tier = rk.peak_tier;
                            p.rank_peak_rr = rk.peak_rr;
                        }
                        if let Some(sc) = stats_cache.get(&p.puuid) {
                            p.stats = sc.clone();
                            p.is_loading = false;
                        }
                        if let Some(pl) = loadouts.get(&p.puuid.to_lowercase()).or_else(|| loadouts.get(&p.puuid)) {
                            apply_loadout_to_player(pl, p);
                        }
                        if let Some(dpi) = parties.get(&p.puuid) {
                            p.detected_party_size = dpi.party_size;
                            p.detected_shared_matches = dpi.shared_matches;
                            p.detected_party_label = dpi.party_label.clone();
                            p.detected_party_partners = dpi.partner_names.first().cloned().unwrap_or_default();
                            if p.party_id.is_empty() || p.party_id == "00000000-0000-0000-0000-000000000000" {
                                p.party_id = dpi.party_id.clone();
                            }
                        }
                    }
                    if a.mode == ViewMode::PlayerStats {
                        a.sync_selected_player();
                    }
                }

                tokio::time::sleep(Duration::from_millis(200)).await;
            }
        });
    }

    // 11. Setup Terminal with Mouse Capture
    enable_raw_mode()?;
    execute!(stdout(), EnterAlternateScreen, EnableMouseCapture)?;
    let mut terminal = Terminal::new(CrosstermBackend::new(stdout()))?;

    // 12. Main 30 FPS Event & Render Loop
    loop {
        {
            let mut a = app.lock().await;
            a.frame_count = a.frame_count.wrapping_add(1);
            terminal.draw(|f| ui::render(f, &mut a))?;
        }

        if event::poll(Duration::from_millis(33))? {
            match event::read()? {
                Event::Mouse(mouse_event) => {
                    let mut a = app.lock().await;
                    match mouse_event.kind {
                        MouseEventKind::Moved | MouseEventKind::Drag(_) => {
                            a.mouse_x = mouse_event.column;
                            a.mouse_y = mouse_event.row;
                        }
                        MouseEventKind::Down(MouseButton::Left) => {
                            a.handle_mouse_pressed(mouse_event.column, mouse_event.row);
                        }
                        MouseEventKind::Up(MouseButton::Left) => {
                            a.handle_mouse_released(mouse_event.column, mouse_event.row);
                        }
                        _ => {}
                    }
                }
                Event::Key(key) => {
                    if key.kind == KeyEventKind::Press {
                        let mut a = app.lock().await;

                        // Block Ctrl+C
                        if key.modifiers.contains(KeyModifiers::CONTROL)
                            && matches!(key.code, KeyCode::Char('c') | KeyCode::Char('C'))
                        {
                            continue;
                        }

                        if a.show_restart_modal {
                            if key.code == KeyCode::Esc {
                                a.show_restart_modal = false;
                            }
                            continue;
                        }
                        if a.show_first_run_modal {
                            if key.code == KeyCode::Esc {
                                config::run_portable_mode(&mut a.settings);
                                a.show_first_run_modal = false;
                            }
                            continue;
                        }
                        if a.show_open_log_modal {
                            if key.code == KeyCode::Esc {
                                a.show_open_log_modal = false;
                            }
                            continue;
                        }
                        if a.show_update_modal {
                            match key.code {
                                KeyCode::Enter | KeyCode::Char('y') | KeyCode::Char('Y') | KeyCode::Char('н') | KeyCode::Char('Н') => {
                                    let _ = a.action_tx.send(AppAction::StartUpdateDownload);
                                }
                                KeyCode::Esc | KeyCode::Char('n') | KeyCode::Char('N') | KeyCode::Char('т') | KeyCode::Char('Т') => {
                                    a.show_update_modal = false;
                                }
                                _ => {}
                            }
                            continue;
                        }

                        match key.code {
                            KeyCode::Esc => {
                                if a.show_post_match {
                                    a.show_post_match = false;
                                } else if a.dodge_confirm {
                                    a.dodge_confirm = false;
                                } else if a.mode == ViewMode::PlayerStats
                                    && !a.selected_skin_weapon_uuid.is_empty()
                                {
                                    a.selected_skin_weapon_uuid.clear();
                                } else if a.mode != ViewMode::Main {
                                    a.selected_skin_weapon_uuid.clear();
                                    a.mode = ViewMode::Main;
                                }
                            }
                            KeyCode::F(8) => {
                                a.post_match_info = PostMatchInfo {
                                    match_id: "preview-match".to_string(),
                                    tier_before: 14, // Gold 3
                                    tier_after: 15,  // Platinum 1
                                    rr_before: 84,
                                    rr_after: 21,
                                    rr_earned: 37,
                                    performance_bonus: 5,
                                    movement: String::new(),
                                    afk_penalty: 0,
                                };
                                a.post_match_start_time = Instant::now();
                                a.show_post_match = true;
                            }
                            _ => {
                                // All other keys ignored (100% mouse-driven like C++)
                            }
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

    disable_raw_mode()?;
    execute!(stdout(), LeaveAlternateScreen, DisableMouseCapture)?;
    Ok(())
}
