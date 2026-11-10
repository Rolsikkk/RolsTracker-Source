use std::collections::HashMap;
use ratatui::layout::Rect;
use crate::agents::AgentDatabase;
use crate::riot::models::{MatchState, PlayerWeaponLoadout, WeaponSkinInfo};
use crate::skins::WeaponDb;

#[derive(PartialEq, Eq, Clone, Copy, Debug)]
pub enum ViewMode {
    Main,
    AutoPicker,
    SkinsInspector,
}

pub struct App {
    pub mode: ViewMode,
    pub profile_tab: usize, // 0 = SKINS, 1 = STATS
    pub match_state: MatchState,
    pub selected_player_idx: usize,
    pub selected_agent_idx: usize,
    pub selected_skin_player_puuid: String,
    pub selected_skin_detail: Option<WeaponSkinInfo>,
    pub owned_agents: Vec<String>,
    pub fixed_agent_uuid: String,
    pub fixed_agent_name: String,
    pub status_message: String,
    pub player_loadouts: HashMap<String, PlayerWeaponLoadout>,
    pub agent_db: AgentDatabase,
    pub weapon_db: WeaponDb,
    pub should_quit: bool,
    pub dodge_confirm: bool,
    pub frame_count: usize,
    pub client_connected: bool,

    // Mouse & Hitboxes
    pub mouse_x: u16,
    pub mouse_y: u16,
    pub mouse_down: bool,
    pub restart_btn_rect: Rect,
    pub pick_btn_rect: Rect,
    pub my_stats_btn_rect: Rect,
    pub player_row_rects: Vec<(Rect, usize)>,
    pub modal_close_btn_rect: Rect,
    pub agent_item_rects: Vec<(Rect, usize)>,
    pub tab_skins_rect: Rect,
    pub tab_stats_rect: Rect,
    pub back_btn_rect: Rect,
    pub open_tracker_btn_rect: Rect,
    pub skin_row_rects: Vec<(Rect, String)>,
    pub last_click: std::time::Instant,
}

impl App {
    pub fn new(agent_db: AgentDatabase, weapon_db: WeaponDb) -> Self {
        Self {
            mode: ViewMode::Main,
            profile_tab: 0,
            match_state: MatchState::default(),
            selected_player_idx: 0,
            selected_agent_idx: 0,
            selected_skin_player_puuid: String::new(),
            selected_skin_detail: None,
            owned_agents: Vec::new(),
            fixed_agent_uuid: String::new(),
            fixed_agent_name: String::new(),
            status_message: "Ожидание подключения к клиенту Valorant...".to_string(),
            player_loadouts: HashMap::new(),
            agent_db,
            weapon_db,
            should_quit: false,
            dodge_confirm: false,
            frame_count: 0,
            client_connected: false,

            mouse_x: 0,
            mouse_y: 0,
            mouse_down: false,
            restart_btn_rect: Rect::default(),
            pick_btn_rect: Rect::default(),
            my_stats_btn_rect: Rect::default(),
            player_row_rects: Vec::new(),
            modal_close_btn_rect: Rect::default(),
            agent_item_rects: Vec::new(),
            tab_skins_rect: Rect::default(),
            tab_stats_rect: Rect::default(),
            back_btn_rect: Rect::default(),
            open_tracker_btn_rect: Rect::default(),
            skin_row_rects: Vec::new(),
            last_click: std::time::Instant::now(),
        }
    }

    pub fn next_player(&mut self) {
        if !self.match_state.players.is_empty() {
            self.selected_player_idx = (self.selected_player_idx + 1) % self.match_state.players.len();
        }
    }

    pub fn prev_player(&mut self) {
        if !self.match_state.players.is_empty() {
            if self.selected_player_idx == 0 {
                self.selected_player_idx = self.match_state.players.len() - 1;
            } else {
                self.selected_player_idx -= 1;
            }
        }
    }

    pub fn get_selected_player_puuid(&self) -> Option<String> {
        self.match_state.players.get(self.selected_player_idx).map(|p| p.puuid.clone())
    }

    pub fn handle_mouse_click(&mut self, x: u16, y: u16) {
        if self.last_click.elapsed() < std::time::Duration::from_millis(200) {
            return;
        }
        self.last_click = std::time::Instant::now();

        match self.mode {
            ViewMode::Main => {
                // Click on player rows
                for (rect, idx) in &self.player_row_rects {
                    if x >= rect.x && x < rect.x + rect.width && y >= rect.y && y < rect.y + rect.height {
                        self.selected_player_idx = *idx;
                        if let Some(puuid) = self.get_selected_player_puuid() {
                            self.selected_skin_player_puuid = puuid;
                            self.mode = ViewMode::SkinsInspector;
                        }
                        return;
                    }
                }

                // Click on [ ВЫБРАТЬ АГЕНТА ]
                let p_rect = self.pick_btn_rect;
                if x >= p_rect.x && x < p_rect.x + p_rect.width && y >= p_rect.y && y < p_rect.y + p_rect.height {
                    self.mode = ViewMode::AutoPicker;
                    return;
                }

                // Click on [ Мои скины и статистика ]
                let s_rect = self.my_stats_btn_rect;
                if x >= s_rect.x && x < s_rect.x + s_rect.width && y >= s_rect.y && y < s_rect.y + s_rect.height {
                    if let Some(puuid) = self.match_state.players.first().map(|p| p.puuid.clone()) {
                        self.selected_skin_player_puuid = puuid;
                        self.mode = ViewMode::SkinsInspector;
                    }
                    return;
                }
                // Click on [ 🔄 ПЕРЕЗАПУСК ]
                let r_rect = self.restart_btn_rect;
                if x >= r_rect.x && x < r_rect.x + r_rect.width && y >= r_rect.y && y < r_rect.y + r_rect.height {
                    if let Ok(exe) = std::env::current_exe() {
                        let _ = std::process::Command::new(exe).spawn();
                        std::process::exit(0);
                    }
                    return;
                }
            }
            ViewMode::AutoPicker => {
                let c_rect = self.modal_close_btn_rect;
                if x >= c_rect.x && x < c_rect.x + c_rect.width && y >= c_rect.y && y < c_rect.y + c_rect.height {
                    self.mode = ViewMode::Main;
                    return;
                }

                for (rect, idx) in &self.agent_item_rects {
                    if x >= rect.x && x < rect.x + rect.width && y >= rect.y && y < rect.y + rect.height {
                        self.selected_agent_idx = *idx;
                        let available: Vec<_> = crate::agents::ALL_AGENTS
                            .iter()
                            .filter(|ag| {
                                if self.owned_agents.is_empty() {
                                    true
                                } else {
                                    self.owned_agents.contains(&ag.uuid.to_lowercase())
                                }
                            })
                            .collect();

                        if let Some(selected) = available.get(self.selected_agent_idx) {
                            self.fixed_agent_uuid = selected.uuid.to_string();
                            self.fixed_agent_name = selected.name.to_string();
                        }
                        self.mode = ViewMode::Main;
                        return;
                    }
                }
            }
            ViewMode::SkinsInspector => {
                if self.selected_skin_detail.is_some() {
                    self.selected_skin_detail = None;
                    return;
                }

                // Click [ Назад ]
                let b_rect = self.back_btn_rect;
                if x >= b_rect.x && x < b_rect.x + b_rect.width && y >= b_rect.y && y < b_rect.y + b_rect.height {
                    self.mode = ViewMode::Main;
                    return;
                }

                // Click [ Открыть Tracker.gg ]
                let tr_rect = self.open_tracker_btn_rect;
                if x >= tr_rect.x && x < tr_rect.x + tr_rect.width && y >= tr_rect.y && y < tr_rect.y + tr_rect.height {
                    if let Some(p) = self.match_state.players.get(self.selected_player_idx) {
                        crate::tracker::open_tracker_in_browser(&p.game_name, &p.tag_line);
                    }
                    return;
                }

                // Click [ Выбрать агента ]
                let pa_rect = self.pick_btn_rect;
                if x >= pa_rect.x && x < pa_rect.x + pa_rect.width && y >= pa_rect.y && y < pa_rect.y + pa_rect.height {
                    self.mode = ViewMode::AutoPicker;
                    return;
                }

                // Click [ 🔄 Перезапуск ]
                let r_rect = self.restart_btn_rect;
                if x >= r_rect.x && x < r_rect.x + r_rect.width && y >= r_rect.y && y < r_rect.y + r_rect.height {
                    if let Ok(exe) = std::env::current_exe() {
                        let _ = std::process::Command::new(exe).spawn();
                        std::process::exit(0);
                    }
                    return;
                }

                // Click Tab 1: [ * СКИНЫ ОРУЖИЯ (1/S) ]
                let t1_rect = self.tab_skins_rect;
                if x >= t1_rect.x && x < t1_rect.x + t1_rect.width && y >= t1_rect.y && y < t1_rect.y + t1_rect.height {
                    self.profile_tab = 0;
                    return;
                }

                // Click Tab 2: [   СТАТИСТИКА БОЯ (2/T) ]
                let t2_rect = self.tab_stats_rect;
                if x >= t2_rect.x && x < t2_rect.x + t2_rect.width && y >= t2_rect.y && y < t2_rect.y + t2_rect.height {
                    self.profile_tab = 1;
                    return;
                }

                // Click on weapon rows
                for (rect, weapon_uuid) in &self.skin_row_rects {
                    if x >= rect.x && x < rect.x + rect.width && y >= rect.y && y < rect.y + rect.height {
                        let puuid = self.get_selected_player_puuid().unwrap_or_default();
                        if let Some(loadout) = self.player_loadouts.get(&puuid) {
                            if let Some(wsi) = loadout.weapons.get(weapon_uuid) {
                                self.selected_skin_detail = Some(wsi.clone());
                            }
                        }
                        return;
                    }
                }
            }
        }
    }
}
