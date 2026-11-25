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
    pub shard: String,
    pub pd_host: String,
    pub glz_host: String,
}

#[derive(Clone, Debug, Default)]
pub struct RankCacheEntry {
    pub tier: i32,
    pub rr: i32,
    pub wins: i32,
    pub losses: i32,
    pub peak_tier: i32,
    pub peak_rr: i32,
}

#[derive(Clone, Debug)]
pub struct PlayerStats {
    pub kd_ratio: f32,
    pub hs_percent: f32,
    pub headshots: i32,
    pub bodyshots: i32,
    pub legshots: i32,
    pub matches_won: i32,
    pub matches_played: i32,
    pub acs: i32,
    pub fav_agent: String,
    pub is_private: bool,
    pub has_data: bool,
    pub is_loaded: bool,
    pub source: String,
}

impl Default for PlayerStats {
    fn default() -> Self {
        Self {
            kd_ratio: -1.0,
            hs_percent: 0.0,
            headshots: 0,
            bodyshots: 0,
            legshots: 0,
            matches_won: 0,
            matches_played: 0,
            acs: 0,
            fav_agent: String::new(),
            is_private: false,
            has_data: false,
            is_loaded: false,
            source: String::new(),
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct WeaponSkinInfo {
    pub weapon_uuid: String,
    pub weapon_name: String,
    pub category: String,
    pub category_order: i32,
    pub weapon_order: i32,
    pub skin_uuid: String,
    pub skin_name: String,
    pub chroma_uuid: String,
    pub chroma_name: String,
    pub full_name: String,
    pub is_custom: bool,
    pub has_chromas: bool,
}

#[derive(Clone, Debug, Default)]
pub struct PlayerWeaponLoadout {
    pub puuid: String,
    pub weapons: HashMap<String, WeaponSkinInfo>,
    pub loaded: bool,
}

#[derive(Clone, Debug)]
pub struct PlayerInfo {
    pub puuid: String,
    pub team_id: String,
    pub character_id: String,
    pub party_id: String,
    pub game_name: String,
    pub tag_line: String,
    pub agent_name: String,
    pub rank_tier: i32,
    pub rank_rr: i32,
    pub rank_peak_tier: i32,
    pub rank_peak_rr: i32,
    pub rank_wins: i32,
    pub rank_losses: i32,
    pub stats: PlayerStats,
    pub is_loading: bool,
    pub is_connected: bool,
    pub is_reconnectable: bool,
    pub connection_status: String,
    pub is_muted: bool,
    pub is_booster: bool,
    pub custom_skin_count: i32,
    pub skins_loaded: bool,
    pub detected_party_size: i32,
    pub detected_shared_matches: i32,
    pub detected_party_label: String,
    pub detected_party_partners: String,
    pub has_kuronami: bool,
    pub kuronami_weapon: String,
    pub has_nocturnum: bool,
    pub nocturnum_weapon: String,
    pub has_primordium: bool,
    pub primordium_weapon: String,
    pub has_neo_frontier: bool,
    pub neo_frontier_weapon: String,
}

impl Default for PlayerInfo {
    fn default() -> Self {
        Self {
            puuid: String::new(),
            team_id: String::new(),
            character_id: String::new(),
            party_id: String::new(),
            game_name: String::new(),
            tag_line: String::new(),
            agent_name: String::new(),
            rank_tier: 0,
            rank_rr: 0,
            rank_peak_tier: 0,
            rank_peak_rr: 0,
            rank_wins: -1,
            rank_losses: -1,
            stats: PlayerStats::default(),
            is_loading: false,
            is_connected: true,
            is_reconnectable: true,
            connection_status: String::new(),
            is_muted: false,
            is_booster: false,
            custom_skin_count: -1,
            skins_loaded: false,
            detected_party_size: 0,
            detected_shared_matches: 0,
            detected_party_label: String::new(),
            detected_party_partners: String::new(),
            has_kuronami: false,
            kuronami_weapon: String::new(),
            has_nocturnum: false,
            nocturnum_weapon: String::new(),
            has_primordium: false,
            primordium_weapon: String::new(),
            has_neo_frontier: false,
            neo_frontier_weapon: String::new(),
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct MatchState {
    pub phase: String, // "none", "pregame", "coregame"
    pub match_id: String,
    pub map_id: String,
    pub game_mode: String,
    pub players: Vec<PlayerInfo>,
    pub is_error: bool,
}

#[derive(Clone, Debug)]
pub struct DetectedPartyInfo {
    pub party_number: i32,
    pub party_size: i32,
    pub shared_matches: i32,
    pub party_label: String,
    pub partner_names: Vec<String>,
    pub party_id: String,
}

#[derive(Clone, Debug, Default)]
pub struct PostMatchInfo {
    pub match_id: String,
    pub tier_after: i32,
    pub tier_before: i32,
    pub rr_after: i32,
    pub rr_before: i32,
    pub rr_earned: i32,
    pub performance_bonus: i32,
    pub movement: String,
    pub afk_penalty: i32,
}

#[derive(Clone, Debug, Default)]
pub struct UpdateInfo {
    pub available: bool,
    pub latest_version: String,
    pub release_title: String,
    pub release_notes: String,
    pub download_url: String,
    pub is_downloading: bool,
    pub status_text: String,
    pub download_percent: i32,
}
