use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex as StdMutex};
use std::time::Instant;
use ratatui::layout::Rect;
use serde_json::Value;
use tokio::sync::mpsc::UnboundedSender;

use crate::agents::AgentDatabase;
use crate::config::{
    install_to_appdata_and_create_shortcut, open_log_folder, restart_app, run_portable_mode,
    save_settings, Settings,
};
use crate::riot::models::{
    DetectedPartyInfo, MatchState, PlayerInfo, PlayerStats, PlayerWeaponLoadout, PostMatchInfo,
    RankCacheEntry, UpdateInfo,
};
use crate::skins::{apply_loadout_to_player, WeaponDb};
use crate::tracker::open_tracker_in_browser;
use crate::ui::widgets::rect_contains;

#[derive(PartialEq, Eq, Clone, Copy, Debug)]
pub enum ViewMode {
    Main,
    PlayerStats,
    AgentPick,
}

#[derive(PartialEq, Eq, Clone, Copy, Debug)]
pub enum ProfileTab {
    Skins,
    Stats,
}

#[derive(Debug, Clone)]
pub enum AppAction {
    DodgeMatch(String),
    LockInAgent { match_id: String, agent_id: String, agent_name: String },
    FetchOwnedAgents,
    FetchPlayerLoadout(String),
    FetchPlayerStats { puuid: String, game_name: String, tag_line: String },
    RefreshLocalMmr(String),
    StartUpdateDownload,
}

pub struct App {
    pub mode: ViewMode,
    pub profile_tab: ProfileTab,
    pub settings: Settings,
    pub action_tx: UnboundedSender<AppAction>,

    pub match_state: MatchState,
    pub client_connected: bool,
    pub local_puuid: String,
    pub server_region: String,

    pub selected_puuid: String,
    pub selected_player_info: PlayerInfo,
    pub selected_skin_weapon_uuid: String,

    pub owned_agents: HashSet<String>,
    pub fixed_agent_uuid: String,
    pub fixed_agent_name: String,
    pub agent_fixed: bool,
    pub pick_status_msg: String,
    pub is_locking_agent: bool,
    pub auto_pick_status_text: String,

    pub name_cache: HashMap<String, (String, String)>,
    pub rank_cache: HashMap<String, RankCacheEntry>,
    pub stats_cache: HashMap<String, PlayerStats>,
    pub stats_fetching: HashSet<String>,
    pub player_loadouts: HashMap<String, PlayerWeaponLoadout>,
    pub detected_parties: HashMap<String, DetectedPartyInfo>,
    pub match_details_cache: Arc<StdMutex<HashMap<String, Value>>>,

    pub agent_db: AgentDatabase,
    pub weapon_db: WeaponDb,

    pub penalties_status: String,
    pub update_info: UpdateInfo,
    pub update_status: String,

    // Modals & Overlays
    pub show_first_run_modal: bool,
    pub show_open_log_modal: bool,
    pub show_restart_modal: bool,
    pub show_update_modal: bool,
    pub show_post_match: bool,
    pub post_match_info: PostMatchInfo,
    pub post_match_start_time: Instant,
    pub dodge_confirm: bool,

    pub frame_count: usize,
    pub should_quit: bool,

    // Mouse & Hitboxes
    pub mouse_x: u16,
    pub mouse_y: u16,
    pub mouse_pressed: bool,
    pub active_button: String,
    pub last_button_click_time: Instant,

    pub player_boxes: Vec<(Rect, String)>,
    pub my_stats_box: Rect,
    pub back_button_box: Rect,
    pub open_tracker_box: Rect,
    pub skin_row_boxes: Vec<(Rect, String)>,
    pub skin_modal_close_box: Rect,
    pub skin_modal_box: Rect,
    pub tab_skins_rect: Rect,
    pub tab_stats_rect: Rect,

    pub pick_agent_btn_box: Rect,
    pub agent_picker_back_box: Rect,
    pub agent_picker_clear_box: Rect,
    pub agent_boxes: Vec<(Rect, String)>,

    pub dodge_button_box: Rect,
    pub dodge_confirm_box: Rect,
    pub dodge_cancel_box: Rect,

    pub restart_btn_box: Rect,
    pub restart_yes_box: Rect,
    pub restart_no_box: Rect,
    pub restart_reset_cache_box: Rect,
    pub restart_modal_box: Rect,

    pub hidden_log_btn_box: Rect,
    pub open_log_yes_box: Rect,
    pub open_log_no_box: Rect,
    pub open_log_modal_box: Rect,

    pub first_run_opt1_box: Rect,
    pub first_run_opt2_box: Rect,

    pub update_now_box: Rect,
    pub update_later_box: Rect,
    pub update_badge_box: Rect,
}

impl App {
    pub fn new(
        settings: Settings,
        agent_db: AgentDatabase,
        weapon_db: WeaponDb,
        action_tx: UnboundedSender<AppAction>,
    ) -> Self {
        let show_first_run = !settings.setup_completed;
        Self {
            mode: ViewMode::Main,
            profile_tab: ProfileTab::Skins,
            settings,
            action_tx,

            match_state: MatchState {
                phase: "none".to_string(),
                ..Default::default()
            },
            client_connected: false,
            local_puuid: String::new(),
            server_region: "N/A".to_string(),

            selected_puuid: String::new(),
            selected_player_info: PlayerInfo::default(),
            selected_skin_weapon_uuid: String::new(),

            owned_agents: HashSet::new(),
            fixed_agent_uuid: String::new(),
            fixed_agent_name: String::new(),
            agent_fixed: false,
            pick_status_msg: String::new(),
            is_locking_agent: false,
            auto_pick_status_text: String::new(),

            name_cache: HashMap::new(),
            rank_cache: HashMap::new(),
            stats_cache: HashMap::new(),
            stats_fetching: HashSet::new(),
            player_loadouts: HashMap::new(),
            detected_parties: HashMap::new(),
            match_details_cache: Arc::new(StdMutex::new(HashMap::new())),

            agent_db,
            weapon_db,

            penalties_status: String::new(),
            update_info: UpdateInfo {
                download_percent: -1,
                ..Default::default()
            },
            update_status: String::new(),

            show_first_run_modal: show_first_run,
            show_open_log_modal: false,
            show_restart_modal: false,
            show_update_modal: false,
            show_post_match: false,
            post_match_info: PostMatchInfo::default(),
            post_match_start_time: Instant::now(),
            dodge_confirm: false,

            frame_count: 0,
            should_quit: false,

            mouse_x: u16::MAX,
            mouse_y: u16::MAX,
            mouse_pressed: false,
            active_button: String::new(),
            last_button_click_time: Instant::now() - std::time::Duration::from_secs(10),

            player_boxes: Vec::new(),
            my_stats_box: Rect::default(),
            back_button_box: Rect::default(),
            open_tracker_box: Rect::default(),
            skin_row_boxes: Vec::new(),
            skin_modal_close_box: Rect::default(),
            skin_modal_box: Rect::default(),
            tab_skins_rect: Rect::default(),
            tab_stats_rect: Rect::default(),

            pick_agent_btn_box: Rect::default(),
            agent_picker_back_box: Rect::default(),
            agent_picker_clear_box: Rect::default(),
            agent_boxes: Vec::new(),

            dodge_button_box: Rect::default(),
            dodge_confirm_box: Rect::default(),
            dodge_cancel_box: Rect::default(),

            restart_btn_box: Rect::default(),
            restart_yes_box: Rect::default(),
            restart_no_box: Rect::default(),
            restart_reset_cache_box: Rect::default(),
            restart_modal_box: Rect::default(),

            hidden_log_btn_box: Rect::default(),
            open_log_yes_box: Rect::default(),
            open_log_no_box: Rect::default(),
            open_log_modal_box: Rect::default(),

            first_run_opt1_box: Rect::default(),
            first_run_opt2_box: Rect::default(),

            update_now_box: Rect::default(),
            update_later_box: Rect::default(),
            update_badge_box: Rect::default(),
        }
    }

    pub fn trigger_button(&mut self, btn_id: &str) {
        self.active_button = btn_id.to_string();
        self.last_button_click_time = Instant::now();
    }

    pub fn get_loadout(&self, puuid: &str) -> Option<PlayerWeaponLoadout> {
        if puuid.is_empty() {
            return None;
        }
        self.player_loadouts
            .get(&puuid.to_lowercase())
            .or_else(|| self.player_loadouts.get(puuid))
            .filter(|l| l.loaded)
            .cloned()
    }

    pub fn sync_selected_player(&mut self) {
        if self.selected_puuid.is_empty() {
            return;
        }
        let puuid = self.selected_puuid.clone();
        if let Some(p) = self.match_state.players.iter().find(|p| p.puuid == puuid) {
            self.selected_player_info = p.clone();
        }
        if let Some((gn, tl)) = self.name_cache.get(&puuid) {
            self.selected_player_info.game_name = gn.clone();
            self.selected_player_info.tag_line = tl.clone();
        }
        if let Some(rk) = self.rank_cache.get(&puuid) {
            self.selected_player_info.rank_tier = rk.tier;
            self.selected_player_info.rank_rr = rk.rr;
            self.selected_player_info.rank_wins = rk.wins;
            self.selected_player_info.rank_losses = rk.losses;
            self.selected_player_info.rank_peak_tier = rk.peak_tier;
            self.selected_player_info.rank_peak_rr = rk.peak_rr;
        }
        if let Some(sc) = self.stats_cache.get(&puuid) {
            self.selected_player_info.stats = sc.clone();
            self.selected_player_info.is_loading = false;
        }
        if let Some(pl) = self.get_loadout(&puuid) {
            apply_loadout_to_player(&pl, &mut self.selected_player_info);
        }
        if let Some(dpi) = self.detected_parties.get(&puuid) {
            self.selected_player_info.detected_party_size = dpi.party_size;
            self.selected_player_info.detected_shared_matches = dpi.shared_matches;
            self.selected_player_info.detected_party_label = dpi.party_label.clone();
            self.selected_player_info.detected_party_partners =
                dpi.partner_names.first().cloned().unwrap_or_default();
        }
    }

    fn open_player_profile(&mut self, puuid: String, is_local: bool) {
        self.selected_puuid = puuid.clone();
        if let Some(p) = self.match_state.players.iter().find(|p| p.puuid == puuid) {
            self.selected_player_info = p.clone();
        } else {
            self.selected_player_info = PlayerInfo {
                puuid: puuid.clone(),
                game_name: if is_local { "Вы".to_string() } else { "Player".to_string() },
                ..Default::default()
            };
        }

        if let Some((gn, tl)) = self.name_cache.get(&puuid) {
            self.selected_player_info.game_name = gn.clone();
            self.selected_player_info.tag_line = tl.clone();
        }
        if let Some(rk) = self.rank_cache.get(&puuid) {
            self.selected_player_info.rank_tier = rk.tier;
            self.selected_player_info.rank_rr = rk.rr;
            self.selected_player_info.rank_wins = rk.wins;
            self.selected_player_info.rank_losses = rk.losses;
            self.selected_player_info.rank_peak_tier = rk.peak_tier;
            self.selected_player_info.rank_peak_rr = rk.peak_rr;
        }

        if is_local {
            let _ = self.action_tx.send(AppAction::RefreshLocalMmr(puuid.clone()));
            if let Some(sc) = self.stats_cache.get(&puuid) {
                if sc.matches_played <= 5 {
                    self.stats_cache.remove(&puuid);
                }
            }
        }

        if let Some(sc) = self.stats_cache.get(&puuid) {
            self.selected_player_info.stats = sc.clone();
            self.selected_player_info.is_loading = false;
        } else if !self.stats_fetching.contains(&puuid) {
            self.selected_player_info.is_loading = true;
            self.stats_fetching.insert(puuid.clone());
            let _ = self.action_tx.send(AppAction::FetchPlayerStats {
                puuid: puuid.clone(),
                game_name: self.selected_player_info.game_name.clone(),
                tag_line: self.selected_player_info.tag_line.clone(),
            });
        }

        if let Some(pl) = self.get_loadout(&puuid) {
            apply_loadout_to_player(&pl, &mut self.selected_player_info);
        }

        self.profile_tab = ProfileTab::Skins;
        self.selected_skin_weapon_uuid.clear();
        let _ = self.action_tx.send(AppAction::FetchPlayerLoadout(puuid));
        self.mode = ViewMode::PlayerStats;
    }

    pub fn handle_mouse_pressed(&mut self, x: u16, y: u16) {
        self.mouse_x = x;
        self.mouse_y = y;
        self.mouse_pressed = true;

        if self.show_restart_modal {
            if rect_contains(self.restart_yes_box, x, y) {
                self.trigger_button("restart_yes");
                restart_app(false);
            }
            if rect_contains(self.restart_reset_cache_box, x, y) {
                self.trigger_button("restart_reset_cache");
                restart_app(true);
            }
            if rect_contains(self.restart_no_box, x, y) || !rect_contains(self.restart_modal_box, x, y) {
                self.trigger_button("restart_no");
                self.show_restart_modal = false;
            }
            return;
        }

        if rect_contains(self.restart_btn_box, x, y)
            && !self.show_first_run_modal
            && !self.show_open_log_modal
            && !self.show_update_modal
            && !self.show_post_match
        {
            self.trigger_button("restart_open");
            self.show_restart_modal = true;
            return;
        }

        if rect_contains(self.pick_agent_btn_box, x, y)
            && self.mode != ViewMode::AgentPick
            && !self.show_first_run_modal
            && !self.show_open_log_modal
            && !self.show_update_modal
            && !self.show_post_match
        {
            self.trigger_button("pick_agent_open");
            self.pick_status_msg.clear();
            self.mode = ViewMode::AgentPick;
            if self.owned_agents.len() <= 5 {
                let _ = self.action_tx.send(AppAction::FetchOwnedAgents);
            }
            return;
        }

        if self.show_first_run_modal {
            if rect_contains(self.first_run_opt1_box, x, y) {
                self.trigger_button("first_run_opt1");
                install_to_appdata_and_create_shortcut(&mut self.settings);
                self.show_first_run_modal = false;
                return;
            }
            if rect_contains(self.first_run_opt2_box, x, y) {
                self.trigger_button("first_run_opt2");
                run_portable_mode(&mut self.settings);
                self.show_first_run_modal = false;
                return;
            }
            return;
        }

        if self.show_open_log_modal {
            if rect_contains(self.open_log_yes_box, x, y) {
                self.trigger_button("open_log_yes");
                self.show_open_log_modal = false;
                open_log_folder();
                return;
            }
            if rect_contains(self.open_log_no_box, x, y)
                || !rect_contains(self.open_log_modal_box, x, y)
            {
                self.trigger_button("open_log_no");
                self.show_open_log_modal = false;
            }
            return;
        }

        if self.show_update_modal {
            if rect_contains(self.update_now_box, x, y) {
                self.trigger_button("update_now");
                let _ = self.action_tx.send(AppAction::StartUpdateDownload);
                return;
            }
            if rect_contains(self.update_later_box, x, y) {
                self.trigger_button("update_later");
                self.show_update_modal = false;
            }
        }
    }

    pub fn handle_mouse_released(&mut self, x: u16, y: u16) {
        self.mouse_x = x;
        self.mouse_y = y;
        self.mouse_pressed = false;

        if self.show_restart_modal
            || self.show_first_run_modal
            || self.show_open_log_modal
            || self.show_update_modal
            || self.show_post_match
        {
            return;
        }

        if self.match_state.phase == "pregame" {
            if !self.dodge_confirm {
                if rect_contains(self.dodge_button_box, x, y) {
                    self.trigger_button("dodge");
                    self.dodge_confirm = true;
                    return;
                }
            } else if rect_contains(self.dodge_confirm_box, x, y) {
                self.trigger_button("dodge_confirm");
                self.dodge_confirm = false;
                let _ = self
                    .action_tx
                    .send(AppAction::DodgeMatch(self.match_state.match_id.clone()));
                return;
            } else if rect_contains(self.dodge_cancel_box, x, y) {
                self.trigger_button("dodge_cancel");
                self.dodge_confirm = false;
                return;
            } else {
                self.dodge_confirm = false;
            }
        }

        match self.mode {
            ViewMode::Main => {
                if rect_contains(self.hidden_log_btn_box, x, y) {
                    self.show_open_log_modal = true;
                    return;
                }
                if rect_contains(self.update_badge_box, x, y) {
                    self.trigger_button("update_badge");
                    self.show_update_modal = true;
                    return;
                }
                if rect_contains(self.my_stats_box, x, y) && !self.local_puuid.is_empty() {
                    self.trigger_button("my_stats");
                    let lp = self.local_puuid.clone();
                    self.open_player_profile(lp, true);
                    return;
                }

                let clicked_puuid = self
                    .player_boxes
                    .iter()
                    .find(|(rect, _)| rect_contains(*rect, x, y))
                    .map(|(_, p)| p.clone());

                if let Some(puuid) = clicked_puuid {
                    self.trigger_button(&format!("player_{}", puuid));
                    self.open_player_profile(puuid, false);
                }
            }
            ViewMode::PlayerStats => {
                if !self.selected_skin_weapon_uuid.is_empty() {
                    self.selected_skin_weapon_uuid.clear();
                    return;
                }
                if self.profile_tab == ProfileTab::Skins {
                    if let Some((_, w_uuid)) = self
                        .skin_row_boxes
                        .iter()
                        .find(|(rect, _)| rect_contains(*rect, x, y))
                    {
                        self.selected_skin_weapon_uuid = w_uuid.clone();
                        return;
                    }
                }
                if rect_contains(self.tab_skins_rect, x, y) {
                    self.trigger_button("tab_skins");
                    self.profile_tab = ProfileTab::Skins;
                    self.selected_skin_weapon_uuid.clear();
                    let _ = self
                        .action_tx
                        .send(AppAction::FetchPlayerLoadout(self.selected_puuid.clone()));
                    return;
                }
                if rect_contains(self.tab_stats_rect, x, y) {
                    self.trigger_button("tab_stats");
                    self.profile_tab = ProfileTab::Stats;
                    self.selected_skin_weapon_uuid.clear();
                    return;
                }
                if rect_contains(self.open_tracker_box, x, y) {
                    self.trigger_button("open_tracker");
                    open_tracker_in_browser(
                        &self.selected_player_info.game_name,
                        &self.selected_player_info.tag_line,
                    );
                    return;
                }
                if rect_contains(self.back_button_box, x, y) {
                    self.trigger_button("back");
                    self.selected_skin_weapon_uuid.clear();
                    self.mode = ViewMode::Main;
                }
            }
            ViewMode::AgentPick => {
                if rect_contains(self.agent_picker_clear_box, x, y) {
                    self.trigger_button("agent_picker_clear");
                    self.fixed_agent_uuid.clear();
                    self.fixed_agent_name.clear();
                    self.agent_fixed = false;
                    self.pick_status_msg = "[OK] Выбор агента сброшен".to_string();
                    save_settings(&self.settings);
                    return;
                }
                if rect_contains(self.agent_picker_back_box, x, y) {
                    self.trigger_button("agent_picker_back");
                    self.mode = ViewMode::Main;
                    return;
                }
                let clicked_agent = self
                    .agent_boxes
                    .iter()
                    .find(|(rect, _)| rect_contains(*rect, x, y))
                    .map(|(_, id)| id.clone());

                if let Some(agent_id) = clicked_agent {
                    if !self.is_locking_agent {
                        self.trigger_button(&format!("agent_{}", agent_id));
                        let cur_name = self.agent_db.get_agent_name(&agent_id);
                        if self.match_state.phase == "pregame" {
                            self.is_locking_agent = true;
                            self.pick_status_msg = format!("Блокируем {}...", cur_name);
                            let _ = self.action_tx.send(AppAction::LockInAgent {
                                match_id: self.match_state.match_id.clone(),
                                agent_id,
                                agent_name: cur_name,
                            });
                            return;
                        }
                        self.fixed_agent_uuid = agent_id;
                        self.fixed_agent_name = cur_name.clone();
                        self.agent_fixed = true;
                        save_settings(&self.settings);
                        self.pick_status_msg = format!(
                            "[OK] Зафиксирован: {} (авто-пик через 4-6 сек в матче)",
                            cur_name
                        );
                    }
                }
            }
        }
    }
}
