#![allow(dead_code)]

use std::collections::HashMap;

#[derive(Clone, Debug, Default)]
pub struct Lockfile {
    pub name: String,
    pub pid: u32,
    pub port: u16,
    pub password: String,
    pub protocol: String,
}

#[derive(Clone, Debug, Default)]
pub struct Session {
    pub puuid: String,
    pub access_token: String,
    pub token: String,
    pub client_version: String,
    pub region: String,
    pub pd_host: String,
    pub glz_host: String,
}

#[derive(Clone, Debug, Default)]
pub struct PlayerStats {
    pub kd: f32,
    pub hs_percent: f32,
    pub win_rate: f32,
    pub acs: f32,
    pub matches_played: i32,
    pub is_private: bool,
    pub is_loaded: bool,
}

#[derive(Clone, Debug, Default)]
pub struct WeaponSkinInfo {
    pub weapon_uuid: String,
    pub weapon_name: String,
    pub category: String,
    pub skin_uuid: String,
    pub skin_name: String,
    pub chroma_uuid: String,
    pub chroma_name: String,
    pub full_name: String,
    pub is_custom: bool,
}

#[derive(Clone, Debug, Default)]
pub struct PlayerWeaponLoadout {
    pub puuid: String,
    pub weapons: HashMap<String, WeaponSkinInfo>,
    pub loaded: bool,
}

#[derive(Clone, Debug, Default)]
pub struct PlayerInfo {
    pub puuid: String,
    pub game_name: String,
    pub tag_line: String,
    pub team_id: String,
    pub character_id: String,
    pub character_selection_state: String,
    pub account_level: i32,
    pub incognito: bool,
    pub rank_tier: i32,
    pub rank_rr: i32,
    pub rank_peak_tier: i32,
    pub rank_peak_rr: i32,
    pub rank_wins: i32,
    pub rank_losses: i32,
    pub stats: PlayerStats,
    pub is_booster: bool,
    pub custom_skin_count: i32,
    pub skins_loaded: bool,
    pub has_kuronami: bool,
    pub kuronami_weapon: String,
    pub has_nocturnum: bool,
    pub nocturnum_weapon: String,
    pub has_primordium: bool,
    pub primordium_weapon: String,
    pub has_neo_frontier: bool,
    pub neo_frontier_weapon: String,
    pub party_id: String,
    pub detected_party_size: i32,
    pub detected_shared_matches: i32,
    pub detected_party_label: String,
}

#[derive(Clone, Debug, Default)]
pub struct MatchState {
    pub match_id: String,
    pub map_id: String,
    pub mode: String,
    pub phase: String, // "none", "pregame", "coregame"
    pub players: Vec<PlayerInfo>,
    pub is_error: bool,
}

#[derive(Clone, Debug)]
pub struct DetectedPartyInfo {
    pub party_size: i32,
    pub shared_matches: i32,
    pub party_label: String,
    pub partner_names: Vec<String>,
}
