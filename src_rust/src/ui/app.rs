use std::collections::HashMap;
use crate::agents::AgentDatabase;
use crate::riot::models::{MatchState, PlayerWeaponLoadout};
use crate::skins::WeaponDb;

#[derive(PartialEq, Eq, Clone, Copy, Debug)]
pub enum ViewMode {
    Main,
    AutoPicker,
    SkinsInspector,
    Help,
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
}
