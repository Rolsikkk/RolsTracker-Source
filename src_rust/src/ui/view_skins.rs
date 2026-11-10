use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, BorderType, Borders, Clear, Paragraph},
    Frame,
};

use super::app::App;
use crate::riot::models::{PlayerInfo, WeaponSkinInfo};
use crate::skins::DEFAULT_WEAPONS;

pub fn format_rank(tier: i32, rr: i32) -> (String, Color) {
    let (name, col) = match tier {
        3 => ("Iron 1", Color::DarkGray),
        4 => ("Iron 2", Color::DarkGray),
        5 => ("Iron 3", Color::DarkGray),
        6 => ("Bronze 1", Color::Rgb(150, 90, 40)),
        7 => ("Bronze 2", Color::Rgb(150, 90, 40)),
        8 => ("Bronze 3", Color::Rgb(150, 90, 40)),
        9 => ("Silver 1", Color::Rgb(190, 195, 200)),
        10 => ("Silver 2", Color::Rgb(190, 195, 200)),
        11 => ("Silver 3", Color::Rgb(190, 195, 200)),
        12 => ("Gold 1", Color::Yellow),
        13 => ("Gold 2", Color::Yellow),
        14 => ("Gold 3", Color::Yellow),
        15 => ("Platinum 1", Color::Cyan),
        16 => ("Platinum 2", Color::Cyan),
        17 => ("Platinum 3", Color::Cyan),
        18 => ("Diamond 1", Color::Rgb(180, 130, 255)),
        19 => ("Diamond 2", Color::Rgb(180, 130, 255)),
        20 => ("Diamond 3", Color::Rgb(180, 130, 255)),
        21 => ("Ascendant 1", Color::LightGreen),
        22 => ("Ascendant 2", Color::LightGreen),
        23 => ("Ascendant 3", Color::LightGreen),
        24 => ("Immortal 1", Color::LightRed),
        25 => ("Immortal 2", Color::LightRed),
        26 => ("Immortal 3", Color::LightRed),
        27 => ("Radiant", Color::Yellow),
        _ => ("Без ранга", Color::DarkGray),
    };

    if tier > 2 {
        (format!("{} ({} RR)", name, rr), col)
    } else {
        (name.to_string(), col)
    }
}

pub fn get_chroma_color(name: &str) -> Color {
    let low = name.to_lowercase();
    if name == "Базовая" {
        Color::Gray
    } else if low.contains("красн") || low.contains("red") {
        Color::LightRed
    } else if low.contains("син") || low.contains("blue") {
        Color::LightBlue
    } else if low.contains("зел") || low.contains("green") {
        Color::LightGreen
    } else if low.contains("желт") || low.contains("золот") || low.contains("gold") || low.contains("yellow") {
        Color::Yellow
    } else if low.contains("розов") || low.contains("фиол") || low.contains("пурпур") || low.contains("pink") || low.contains("purple") {
        Color::LightMagenta
    } else if low.contains("оранж") || low.contains("orange") {
        Color::Rgb(255, 165, 0)
    } else if low.contains("черн") || low.contains("black") || low.contains("бел") || low.contains("white") {
        Color::White
    } else {
        Color::LightCyan
    }
}

pub fn render_skins(f: &mut Frame, app: &mut App) {
    let size = f.area();
    let container_width = size.width.min(116).max(80);
    let x_offset = (size.width.saturating_sub(container_width)) / 2;
    let full_area = Rect {
        x: x_offset,
        y: 0,
        width: container_width,
        height: size.height,
    };

    f.render_widget(Clear, full_area);

    let outer_block = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(Color::DarkGray));
    f.render_widget(outer_block, full_area);

    let inner_area = Rect {
        x: full_area.x + 1,
        y: full_area.y + 1,
        width: full_area.width.saturating_sub(2),
        height: full_area.height.saturating_sub(2),
    };

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(1), // Top Header: Player, Rank, Collection Badge
            Constraint::Length(1), // Separator
            Constraint::Length(1), // Tabs: [ * СКИНЫ ОРУЖИЯ (1/S) ]  [ СТАТИСТИКА БОЯ (2/T) ] ... Count
            Constraint::Min(20),   // Content: Two weapon columns or Stats
            Constraint::Length(1), // Separator
            Constraint::Length(1), // Bottom buttons: [ Назад ] [ Открыть Tracker.gg ] ...
        ])
        .split(inner_area);

    let selected_player = app.match_state.players.get(app.selected_player_idx).cloned().unwrap_or_default();
    let player_name = if !selected_player.game_name.is_empty() {
        format!("{}#{}", selected_player.game_name, selected_player.tag_line)
    } else {
        "Игрок".to_string()
    };

    let puuid = selected_player.puuid.as_str();
    let loadout = app.player_loadouts.get(puuid).cloned();

    let mut custom_count = selected_player.custom_skin_count;
    let mut total_weapons = 0;
    if let Some(ref l) = loadout {
        total_weapons = l.weapons.len();
        let cc = l.weapons.values().filter(|w| w.is_custom).count() as i32;
        if cc > 0 || l.loaded {
            custom_count = cc;
        }
    }
    if total_weapons < 19 {
        total_weapons = 19;
    }

    let (rank_str, rank_col) = format_rank(selected_player.rank_tier, selected_player.rank_rr);

    // 1. Top Header Row
    let mut header_spans = vec![
        Span::styled(" Игрок: ", Style::default().fg(Color::Gray).add_modifier(Modifier::BOLD)),
        Span::styled(
            &player_name,
            if custom_count == 0 && selected_player.skins_loaded {
                Style::default().fg(Color::LightRed).add_modifier(Modifier::BOLD)
            } else {
                Style::default().fg(Color::White).add_modifier(Modifier::BOLD)
            },
        ),
    ];
    if custom_count == 0 && selected_player.skins_loaded {
        header_spans.push(Span::styled(" [СМУРФ]", Style::default().fg(Color::LightRed).add_modifier(Modifier::BOLD)));
    }
    header_spans.push(Span::styled(format!("  [ {} ]", rank_str), Style::default().fg(rank_col).add_modifier(Modifier::BOLD)));

    let left_header_len: usize = header_spans.iter().map(|s| s.content.chars().count()).sum();
    let right_badge_text = " [ КОЛЛЕКЦИЯ СКИНОВ В ИГРЕ ] ";
    let right_badge_len = right_badge_text.chars().count();
    let available_w = chunks[0].width as usize;
    let spacer_len = available_w.saturating_sub(left_header_len + right_badge_len);

    header_spans.push(Span::raw(" ".repeat(spacer_len)));
    header_spans.push(Span::styled(
        right_badge_text,
        Style::default().fg(Color::LightCyan).add_modifier(Modifier::BOLD),
    ));
    f.render_widget(Paragraph::new(Line::from(header_spans)), chunks[0]);

    // 2. Separator Line
    let sep_text = "─".repeat(chunks[1].width as usize);
    f.render_widget(Paragraph::new(Span::styled(&sep_text, Style::default().fg(Color::DarkGray))), chunks[1]);

    // 3. Tabs & Badges Row
    let is_skins = app.profile_tab == 0;
    let tab1_text = " [ * СКИНЫ ОРУЖИЯ (1/S) ] ";
    let tab2_text = " [   СТАТИСТИКА БОЯ (2/T) ] ";

    app.tab_skins_rect = Rect {
        x: chunks[2].x,
        y: chunks[2].y,
        width: tab1_text.chars().count() as u16,
        height: 1,
    };
    app.tab_stats_rect = Rect {
        x: chunks[2].x + tab1_text.chars().count() as u16 + 1,
        y: chunks[2].y,
        width: tab2_text.chars().count() as u16,
        height: 1,
    };

    let mut tab_spans = vec![
        Span::styled(
            tab1_text,
            if is_skins {
                Style::default().fg(Color::LightCyan).bg(Color::Rgb(15, 45, 60)).add_modifier(Modifier::BOLD)
            } else {
                Style::default().fg(Color::Gray)
            },
        ),
        Span::raw(" "),
        Span::styled(
            tab2_text,
            if !is_skins {
                Style::default().fg(Color::LightCyan).bg(Color::Rgb(15, 45, 60)).add_modifier(Modifier::BOLD)
            } else {
                Style::default().fg(Color::Gray)
            },
        ),
    ];

    let mut right_spans = Vec::new();
    if selected_player.has_kuronami {
        right_spans.push(Span::styled(
            format!(" [ КУРОНАМИ: {} ] ", if selected_player.kuronami_weapon.is_empty() { "ВАНДАЛ/ФАНТОМ" } else { &selected_player.kuronami_weapon }),
            Style::default().fg(Color::LightCyan).bg(Color::Rgb(15, 45, 65)).add_modifier(Modifier::BOLD),
        ));
        right_spans.push(Span::raw(" "));
    }
    if selected_player.has_nocturnum {
        right_spans.push(Span::styled(
            format!(" [ ОСТРИЁ ТЬМЫ: {} ] ", if selected_player.nocturnum_weapon.is_empty() { "ФАНТОМ" } else { &selected_player.nocturnum_weapon }),
            Style::default().fg(Color::LightMagenta).bg(Color::Rgb(55, 10, 45)).add_modifier(Modifier::BOLD),
        ));
        right_spans.push(Span::raw(" "));
    }
    if selected_player.has_primordium {
        right_spans.push(Span::styled(
            format!(" [ ПЕРВОНАЧАЛО: {} ] ", if selected_player.primordium_weapon.is_empty() { "ВАНДАЛ/ФАНТОМ" } else { &selected_player.primordium_weapon }),
            Style::default().fg(Color::LightRed).bg(Color::Rgb(65, 20, 10)).add_modifier(Modifier::BOLD),
        ));
        right_spans.push(Span::raw(" "));
    }
    if selected_player.has_neo_frontier {
        right_spans.push(Span::styled(
            format!(" [ НОВЫЙ ФРОНТИР: {} ] ", if selected_player.neo_frontier_weapon.is_empty() { "ШЕРИФ/МАРШАЛ" } else { &selected_player.neo_frontier_weapon }),
            Style::default().fg(Color::Yellow).bg(Color::Rgb(50, 35, 10)).add_modifier(Modifier::BOLD),
        ));
        right_spans.push(Span::raw(" "));
    }

    right_spans.push(Span::styled(" Особых скинов: ", Style::default().fg(Color::White)));
    right_spans.push(Span::styled(
        format!("{} из {} ", custom_count, total_weapons),
        Style::default().fg(if custom_count <= 2 { Color::LightRed } else { Color::Yellow }).add_modifier(Modifier::BOLD),
    ));

    let tab_left_len: usize = tab_spans.iter().map(|s| s.content.chars().count()).sum();
    let tab_right_len: usize = right_spans.iter().map(|s| s.content.chars().count()).sum();
    let tab_spacer = available_w.saturating_sub(tab_left_len + tab_right_len);

    tab_spans.push(Span::raw(" ".repeat(tab_spacer)));
    tab_spans.extend(right_spans);
    f.render_widget(Paragraph::new(Line::from(tab_spans)), chunks[2]);

    // 4. Middle Content
    app.skin_row_rects.clear();

    if is_skins {
        render_skins_content(f, chunks[3], app, loadout.as_ref());
    } else {
        render_stats_content(f, chunks[3], &selected_player);
    }

    // 5. Separator Line
    f.render_widget(Paragraph::new(Span::styled(&sep_text, Style::default().fg(Color::DarkGray))), chunks[4]);

    // 6. Bottom Buttons Row (Centered)
    render_bottom_buttons(f, chunks[5], app);

    // 7. Optional Detail Modal
    if let Some(ref wsi) = app.selected_skin_detail {
        render_skin_detail_modal(f, full_area, wsi);
    }
}

fn render_skins_content(f: &mut Frame, area: Rect, app: &mut App, loadout: Option<&crate::riot::models::PlayerWeaponLoadout>) {
    let mut sidearms = Vec::new();
    let mut smgs = Vec::new();
    let mut shotguns = Vec::new();
    let mut rifles = Vec::new();
    let mut snipers = Vec::new();
    let mut heavies = Vec::new();
    let mut melee = Vec::new();

    for dw in DEFAULT_WEAPONS {
        let wsi = if let Some(l) = loadout {
            if let Some(w) = l.weapons.get(dw.uuid) {
                w.clone()
            } else {
                app.weapon_db.resolve_skin(dw.uuid, "", "")
            }
        } else {
            app.weapon_db.resolve_skin(dw.uuid, "", "")
        };

        match dw.category_order {
            1 => sidearms.push(wsi),
            2 => smgs.push(wsi),
            3 => shotguns.push(wsi),
            4 => rifles.push(wsi),
            5 => snipers.push(wsi),
            6 => heavies.push(wsi),
            7 => melee.push(wsi),
            _ => rifles.push(wsi),
        }
    }

    let cols = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(50), Constraint::Percentage(50)])
        .split(area);

    // Left Column Box
    let mut left_lines = Vec::new();
    let mut left_y = cols[0].y + 1;

    render_category_section("ПИСТОЛЕТЫ", Color::Cyan, &sidearms, &mut left_lines, cols[0].x + 1, &mut left_y, app);
    left_lines.push(Line::raw(""));
    left_y += 1;
    render_category_section("ПИСТОЛЕТЫ-ПУЛЕМЁТЫ", Color::LightMagenta, &smgs, &mut left_lines, cols[0].x + 1, &mut left_y, app);
    left_lines.push(Line::raw(""));
    left_y += 1;
    render_category_section("ДРОБОВИКИ", Color::LightRed, &shotguns, &mut left_lines, cols[0].x + 1, &mut left_y, app);

    let left_box = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(Color::DarkGray));
    f.render_widget(Paragraph::new(left_lines).block(left_box), cols[0]);

    // Right Column Box
    let mut right_lines = Vec::new();
    let mut right_y = cols[1].y + 1;

    render_category_section("ВИНТОВКИ", Color::LightGreen, &rifles, &mut right_lines, cols[1].x + 1, &mut right_y, app);
    right_lines.push(Line::raw(""));
    right_y += 1;
    render_category_section("СНАЙПЕРСКИЕ ВИНТОВКИ", Color::LightBlue, &snipers, &mut right_lines, cols[1].x + 1, &mut right_y, app);
    right_lines.push(Line::raw(""));
    right_y += 1;
    render_category_section("ПУЛЕМЕТЫ", Color::Yellow, &heavies, &mut right_lines, cols[1].x + 1, &mut right_y, app);
    right_lines.push(Line::raw(""));
    right_y += 1;
    render_category_section("ХОЛОДНОЕ ОРУЖИЕ", Color::Rgb(255, 215, 0), &melee, &mut right_lines, cols[1].x + 1, &mut right_y, app);

    let right_box = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(Color::DarkGray));
    f.render_widget(Paragraph::new(right_lines).block(right_box), cols[1]);
}

fn render_category_section(
    title: &str,
    title_color: Color,
    weapons: &[WeaponSkinInfo],
    lines: &mut Vec<Line<'static>>,
    start_x: u16,
    curr_y: &mut u16,
    app: &mut App,
) {
    lines.push(Line::from(vec![
        Span::styled(format!("── {} ──", title), Style::default().fg(title_color).add_modifier(Modifier::BOLD)),
    ]));
    *curr_y += 1;

    for w in weapons {
        let name_col = if w.is_custom { Color::LightCyan } else { Color::Gray };
        let star_col = if w.is_custom { Color::Yellow } else { Color::DarkGray };
        let skin_col = if w.is_custom { Color::LightGreen } else { Color::DarkGray };

        let star_span = if w.is_custom {
            Span::styled("* ", Style::default().fg(star_col).add_modifier(Modifier::BOLD))
        } else {
            Span::styled(".  ", Style::default().fg(Color::DarkGray))
        };

        let mut disp_skin = w.skin_name.clone();
        if disp_skin.is_empty() || !w.is_custom {
            disp_skin = format!("Стандартный {}", w.weapon_name);
        }

        let w_prefix = format!("{} ", w.weapon_name);
        if disp_skin.starts_with(&w_prefix) {
            disp_skin = disp_skin[w_prefix.len()..].to_string();
        }

        let mut row_spans = vec![
            Span::styled(format!("{:<10} ", w.weapon_name), Style::default().fg(name_col).add_modifier(Modifier::BOLD)),
            star_span,
            Span::styled(
                disp_skin,
                if w.is_custom {
                    Style::default().fg(skin_col).add_modifier(Modifier::BOLD)
                } else {
                    Style::default().fg(Color::DarkGray)
                },
            ),
        ];

        if w.is_custom && !w.chroma_name.is_empty() {
            let chroma_col = get_chroma_color(&w.chroma_name);
            row_spans.push(Span::raw(" "));
            row_spans.push(Span::styled(
                format!("[{}]", w.chroma_name),
                Style::default().fg(chroma_col).bg(Color::Rgb(22, 28, 38)).add_modifier(Modifier::BOLD),
            ));
        }

        let row_rect = Rect {
            x: start_x,
            y: *curr_y,
            width: 48,
            height: 1,
        };
        app.skin_row_rects.push((row_rect, w.weapon_uuid.clone()));

        lines.push(Line::from(row_spans));
        *curr_y += 1;
    }
}

fn render_stats_content(f: &mut Frame, area: Rect, p: &PlayerInfo) {
    let stat_cols = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(34), Constraint::Percentage(33), Constraint::Percentage(33)])
        .split(area);

    // Col 1: Combat
    let kd_str = if p.stats.is_private { "Профиль закрыт".to_string() } else if p.stats.kd > 0.0 { format!("{:.2}", p.stats.kd) } else { "N/A".to_string() };
    let kd_col = if p.stats.kd >= 1.0 { Color::LightGreen } else if p.stats.kd > 0.0 { Color::LightRed } else { Color::Gray };
    let win_str = if p.stats.is_private { "Профиль закрыт".to_string() } else if p.stats.win_rate > 0.0 { format!("{:.1}%", p.stats.win_rate) } else { "N/A".to_string() };
    let acs_str = if p.stats.is_private { "Профиль закрыт".to_string() } else if p.stats.acs > 0.0 { format!("{:.0}", p.stats.acs) } else { "N/A".to_string() };

    let combat_lines = vec![
        Line::from(Span::styled("── БОЕВАЯ СТАТИСТИКА ──", Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD))),
        Line::raw(""),
        Line::from(vec![Span::raw("  K/D Ratio:    "), Span::styled(kd_str, Style::default().fg(kd_col).add_modifier(Modifier::BOLD))]),
        Line::from(vec![Span::raw("  Винрейт:      "), Span::styled(win_str, Style::default().fg(Color::LightGreen).add_modifier(Modifier::BOLD))]),
        Line::from(vec![Span::raw("  ACS (Счёт):   "), Span::styled(acs_str, Style::default().fg(Color::LightMagenta).add_modifier(Modifier::BOLD))]),
        Line::from(vec![Span::raw("  Всего матчей: "), Span::styled(if p.stats.matches_played > 0 { p.stats.matches_played.to_string() } else { "N/A".to_string() }, Style::default().fg(Color::White).add_modifier(Modifier::BOLD))]),
    ];
    let b1 = Block::default().borders(Borders::ALL).border_type(BorderType::Rounded).style(Style::default().fg(Color::DarkGray));
    f.render_widget(Paragraph::new(combat_lines).block(b1), stat_cols[0]);

    // Col 2: Accuracy
    let hs_str = if p.stats.hs_percent > 0.0 { format!("{:.1}%", p.stats.hs_percent) } else { "N/A".to_string() };
    let acc_lines = vec![
        Line::from(Span::styled("── ТОЧНОСТЬ СТРЕЛЬБЫ ──", Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD))),
        Line::raw(""),
        Line::from(vec![Span::raw("  В голову (HS): "), Span::styled(hs_str, Style::default().fg(Color::LightRed).add_modifier(Modifier::BOLD))]),
        Line::from(vec![Span::raw("  В тело (BS):   "), Span::styled("N/A", Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD))]),
        Line::from(vec![Span::raw("  В ноги (LS):   "), Span::styled("N/A", Style::default().fg(Color::LightBlue).add_modifier(Modifier::BOLD))]),
    ];
    let b2 = Block::default().borders(Borders::ALL).border_type(BorderType::Rounded).style(Style::default().fg(Color::DarkGray));
    f.render_widget(Paragraph::new(acc_lines).block(b2), stat_cols[1]);

    // Col 3: Rank
    let (cur_name, cur_col) = format_rank(p.rank_tier, p.rank_rr);
    let (pk_name, pk_col) = format_rank(p.rank_peak_tier, p.rank_peak_rr);

    let rank_lines = vec![
        Line::from(Span::styled("── РЕЙТИНГ И СТАТУС ──", Style::default().fg(Color::LightGreen).add_modifier(Modifier::BOLD))),
        Line::raw(""),
        Line::from(vec![Span::raw("  Текущий ранг: "), Span::styled(cur_name, Style::default().fg(cur_col).add_modifier(Modifier::BOLD))]),
        Line::from(vec![Span::raw("  Пиковый ранг: "), Span::styled(pk_name, Style::default().fg(pk_col).add_modifier(Modifier::BOLD))]),
        Line::raw(""),
        Line::from(vec![Span::raw("  Источник:     "), Span::styled(if p.stats.is_private { "Профиль закрыт" } else { "Tracker.gg & Riot" }, Style::default().fg(Color::LightCyan))]),
    ];
    let b3 = Block::default().borders(Borders::ALL).border_type(BorderType::Rounded).style(Style::default().fg(Color::DarkGray));
    f.render_widget(Paragraph::new(rank_lines).block(b3), stat_cols[2]);
}

fn render_bottom_buttons(f: &mut Frame, area: Rect, app: &mut App) {
    let btn_back = "[ Назад ]";
    let btn_tracker = "[ Открыть Tracker.gg ]";
    let btn_pick = if !app.fixed_agent_name.is_empty() { "[ Сменить агента ]" } else { "[ Выбрать агента ]" };
    let btn_restart = "[ 🔄 Перезапуск ]";

    let gap = "     ";
    let total_len = btn_back.chars().count()
        + gap.chars().count()
        + btn_tracker.chars().count()
        + gap.chars().count()
        + btn_pick.chars().count()
        + gap.chars().count()
        + btn_restart.chars().count();

    let pad = (area.width as usize).saturating_sub(total_len) / 2;
    let mut x_cur = area.x + pad as u16;

    app.back_btn_rect = Rect { x: x_cur, y: area.y, width: btn_back.chars().count() as u16, height: 1 };
    x_cur += btn_back.chars().count() as u16 + gap.chars().count() as u16;

    app.open_tracker_btn_rect = Rect { x: x_cur, y: area.y, width: btn_tracker.chars().count() as u16, height: 1 };
    x_cur += btn_tracker.chars().count() as u16 + gap.chars().count() as u16;

    app.pick_btn_rect = Rect { x: x_cur, y: area.y, width: btn_pick.chars().count() as u16, height: 1 };
    x_cur += btn_pick.chars().count() as u16 + gap.chars().count() as u16;

    app.restart_btn_rect = Rect { x: x_cur, y: area.y, width: btn_restart.chars().count() as u16, height: 1 };

    let back_hover = app.mouse_y == area.y && app.mouse_x >= app.back_btn_rect.x && app.mouse_x < app.back_btn_rect.x + app.back_btn_rect.width;
    let tracker_hover = app.mouse_y == area.y && app.mouse_x >= app.open_tracker_btn_rect.x && app.mouse_x < app.open_tracker_btn_rect.x + app.open_tracker_btn_rect.width;
    let pick_hover = app.mouse_y == area.y && app.mouse_x >= app.pick_btn_rect.x && app.mouse_x < app.pick_btn_rect.x + app.pick_btn_rect.width;
    let restart_hover = app.mouse_y == area.y && app.mouse_x >= app.restart_btn_rect.x && app.mouse_x < app.restart_btn_rect.x + app.restart_btn_rect.width;

    let line = Line::from(vec![
        Span::raw(" ".repeat(pad)),
        Span::styled(
            btn_back,
            if back_hover {
                Style::default().bg(Color::Cyan).fg(Color::Black).add_modifier(Modifier::BOLD)
            } else {
                Style::default().fg(Color::LightCyan).add_modifier(Modifier::BOLD)
            },
        ),
        Span::raw(gap),
        Span::styled(
            btn_tracker,
            if tracker_hover {
                Style::default().bg(Color::Green).fg(Color::Black).add_modifier(Modifier::BOLD)
            } else {
                Style::default().fg(Color::LightGreen).add_modifier(Modifier::BOLD)
            },
        ),
        Span::raw(gap),
        Span::styled(
            btn_pick,
            if pick_hover {
                Style::default().bg(Color::Green).fg(Color::Black).add_modifier(Modifier::BOLD)
            } else {
                Style::default().fg(Color::LightGreen).add_modifier(Modifier::BOLD)
            },
        ),
        Span::raw(gap),
        Span::styled(
            btn_restart,
            if restart_hover {
                Style::default().bg(Color::Red).fg(Color::Black).add_modifier(Modifier::BOLD)
            } else {
                Style::default().fg(Color::LightRed).add_modifier(Modifier::BOLD)
            },
        ),
    ]);
    f.render_widget(Paragraph::new(line), area);
}

fn render_skin_detail_modal(f: &mut Frame, area: Rect, wsi: &WeaponSkinInfo) {
    let popup_w = 64;
    let popup_h = 11;
    let px = (area.width.saturating_sub(popup_w)) / 2 + area.x;
    let py = (area.height.saturating_sub(popup_h)) / 2 + area.y;
    let popup_rect = Rect { x: px, y: py, width: popup_w, height: popup_h };

    f.render_widget(Clear, popup_rect);

    let modal_block = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Double)
        .style(Style::default().fg(Color::Cyan).bg(Color::Black));
    f.render_widget(modal_block, popup_rect);

    let inner = Rect {
        x: popup_rect.x + 2,
        y: popup_rect.y + 1,
        width: popup_rect.width.saturating_sub(4),
        height: popup_rect.height.saturating_sub(2),
    };

    let title_line = Line::from(vec![
        Span::styled("🔍 ПОЛНОЕ НАЗВАНИЕ СКИНА", Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD)),
        Span::raw("    "),
        Span::styled("[ ESC / Клик — закрыть ]", Style::default().fg(Color::DarkGray)),
    ]);

    let skin_name = if wsi.is_custom { &wsi.skin_name } else { "Стандартный" };
    let chroma_name = if wsi.chroma_name.is_empty() { "Стандартная (без расцветок)" } else { &wsi.chroma_name };

    let content_lines = vec![
        title_line,
        Line::from(Span::styled("─".repeat(inner.width as usize), Style::default().fg(Color::DarkGray))),
        Line::raw(""),
        Line::from(vec![
            Span::styled("  ▸ Скин:      ", Style::default().fg(Color::Gray).add_modifier(Modifier::BOLD)),
            Span::styled(skin_name, Style::default().fg(Color::LightCyan).add_modifier(Modifier::BOLD)),
        ]),
        Line::raw(""),
        Line::from(vec![
            Span::styled("  ▸ Расцветка: ", Style::default().fg(Color::Gray).add_modifier(Modifier::BOLD)),
            Span::styled(chroma_name, Style::default().fg(Color::LightGreen).add_modifier(Modifier::BOLD)),
        ]),
        Line::raw(""),
        Line::from(Span::styled(" [ ✕ ЗАКРЫТЬ ] ", Style::default().bg(Color::Cyan).fg(Color::Black).add_modifier(Modifier::BOLD))),
    ];

    f.render_widget(Paragraph::new(content_lines), inner);
}
