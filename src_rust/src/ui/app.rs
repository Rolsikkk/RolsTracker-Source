use std::collections::HashMap;
use ratatui::layout::Rect;
use crate::agents::AgentDatabase;
use crate::riot::models::{MatchState, PlayerWeaponLoadout};
use crate::skins::WeaponDb;

#[derive(PartialEq, Eq, Clone, Copy, Debug)]
pub enum ViewMode {
    Main,
    AutoPicker,
    SkinsInspector,
}

pub struct App {
    pub mode: ViewMode,
    pub match_state: MatchState,
    pub selected_player_idx: usize,
    pub selected_agent_idx: usize,
    pub selected_skin_player_puuid: String,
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
}

impl App {
    pub fn new(agent_db: AgentDatabase, weapon_db: WeaponDb) -> Self {
        Self {
            mode: ViewMode::Main,
            match_state: MatchState::default(),
            selected_player_idx: 0,
            selected_agent_idx: 0,
            selected_skin_player_puuid: String::new(),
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
                let c_rect = self.modal_close_btn_rect;
                if x >= c_rect.x && x < c_rect.x + c_rect.width && y >= c_rect.y && y < c_rect.y + c_rect.height {
                    self.mode = ViewMode::Main;
                    return;
                }
            }
        }
    }
}
