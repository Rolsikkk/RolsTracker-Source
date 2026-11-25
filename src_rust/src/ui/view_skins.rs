use ratatui::{
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, BorderType, Borders, Clear, Paragraph},
    Frame,
};

use crate::riot::models::{PlayerInfo, PlayerWeaponLoadout, WeaponSkinInfo};
use crate::skins::{
    is_kuronami_name, is_neo_frontier_name, is_nocturnum_name, is_primordium_name,
};
use super::app::{App, ProfileTab};
use super::widgets::{
    button_width, format_rank, get_rank_color, rect_contains, render_button, render_profile_tabs,
    utf8_len, utf8_substr,
};

fn get_chroma_color(name: &str) -> Color {
    if name == "Базовая" {
        return Color::Gray;
    }
    let low = name.to_lowercase();
    if low.contains("красн") || low.contains("red") {
        Color::LightRed
    } else if low.contains("син") || low.contains("blue") {
        Color::LightBlue
    } else if low.contains("зел") || low.contains("green") {
        Color::LightGreen
    } else if low.contains("желт")
        || low.contains("золот")
        || low.contains("gold")
        || low.contains("yellow")
    {
        Color::LightYellow
    } else if low.contains("фиол")
        || low.contains("пурпур")
        || low.contains("purple")
        || low.contains("розов")
        || low.contains("pink")
    {
        Color::LightMagenta
    } else if low.contains("оранж") || low.contains("orange") {
        Color::Rgb(255, 215, 0)
    } else {
        Color::LightCyan
    }
}

pub fn render_player_profile(f: &mut Frame, app: &mut App) {
    let size = f.area();
    let is_skins = app.profile_tab == ProfileTab::Skins;
    let container_w = if is_skins {
        size.width.clamp(80, 110).min(size.width)
    } else {
        size.width.max(66).min(size.width)
    };
    let x_offset = (size.width.saturating_sub(container_w)) / 2;
    let full_area = Rect {
        x: x_offset,
        y: 0,
        width: container_w,
        height: size.height,
    };

    f.render_widget(Clear, full_area);
    let outer_block = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Plain);
    f.render_widget(outer_block, full_area);

    let inner = Rect {
        x: full_area.x + 1,
        y: full_area.y + 1,
        width: full_area.width.saturating_sub(2),
        height: full_area.height.saturating_sub(2),
    };

    app.back_button_box = Rect::default();
    app.open_tracker_box = Rect::default();
    app.pick_agent_btn_box = Rect::default();
    app.restart_btn_box = Rect::default();
    app.tab_skins_rect = Rect::default();
    app.tab_stats_rect = Rect::default();
    app.skin_row_boxes.clear();
    app.skin_modal_close_box = Rect::default();
    app.skin_modal_box = Rect::default();

    let p = app.selected_player_info.clone();
    let loadout = app.get_loadout(&app.selected_puuid);

    let mut custom_count = 0i32;
    let mut total_weapons = 0usize;
    if let Some(ref l) = loadout {
        total_weapons = l.weapons.len();
        custom_count = l.weapons.values().filter(|w| w.is_custom).count() as i32;
    } else if p.skins_loaded {
        custom_count = p.custom_skin_count.max(0);
    }

    let is_local_pen = app.selected_puuid == app.local_puuid && !app.penalties_status.is_empty();
    let header_h: u16 = if is_local_pen { 4 } else { 3 };

    let extra_banners_h: u16 = if !is_skins {
        let mut cnt = 0u16;
        if p.detected_party_size >= 2 { cnt += 1; }
        if p.has_kuronami { cnt += 1; }
        if p.has_nocturnum { cnt += 1; }
        if p.has_primordium { cnt += 1; }
        if p.has_neo_frontier { cnt += 1; }
        cnt
    } else {
        0
    };

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(header_h),        // Top header + badge
            Constraint::Length(extra_banners_h), // Stats-only banners
            Constraint::Length(1),               // Sep
            Constraint::Length(3),               // Tabs row
            Constraint::Length(1),               // Sep
            Constraint::Min(10),                 // Body
            Constraint::Length(1),               // Sep
            Constraint::Length(3),               // Bottom buttons
        ])
        .split(inner);

    // 1. Header
    render_profile_header(f, chunks[0], &p, custom_count, loadout.as_ref().map(|l| l.loaded).unwrap_or(false), is_skins, is_local_pen, &app.penalties_status);

    // 2. Stats-only extra banners
    if !is_skins && extra_banners_h > 0 {
        let mut b_lines = Vec::new();
        if p.detected_party_size >= 2 {
            let mut pt = format!(" [ В ПАЧКЕ: {}", p.detected_party_label);
            if !p.detected_party_partners.is_empty() {
                pt.push_str(&format!(" с {}", p.detected_party_partners));
            }
            if p.detected_shared_matches > 0 {
                pt.push_str(&format!(" ({} общих игр из 20)", p.detected_shared_matches));
            }
            pt.push_str(" ] ");
            b_lines.push(Line::from(Span::styled(
                pt,
                Style::default().fg(Color::LightCyan).bg(Color::Rgb(15, 45, 60)).add_modifier(Modifier::BOLD),
            )).alignment(Alignment::Center));
        }
        if p.has_kuronami {
            let w = if p.kuronami_weapon.is_empty() { "ВАНДАЛ / ФАНТОМ" } else { &p.kuronami_weapon };
            b_lines.push(Line::from(Span::styled(
                format!(" [ ЭКИПИРОВАН СКИН КУРОНАМИ: {} ] ", w),
                Style::default().fg(Color::LightCyan).bg(Color::Rgb(15, 45, 65)).add_modifier(Modifier::BOLD),
            )).alignment(Alignment::Center));
        }
        if p.has_nocturnum {
            let w = if p.nocturnum_weapon.is_empty() { "ФАНТОМ" } else { &p.nocturnum_weapon };
            b_lines.push(Line::from(Span::styled(
                format!(" [ ЭКИПИРОВАН СКИН ОСТРИЁ ТЬМЫ: {} ] ", w),
                Style::default().fg(Color::LightMagenta).bg(Color::Rgb(55, 10, 45)).add_modifier(Modifier::BOLD),
            )).alignment(Alignment::Center));
        }
        if p.has_primordium {
            let w = if p.primordium_weapon.is_empty() { "ВАНДАЛ / ФАНТОМ" } else { &p.primordium_weapon };
            b_lines.push(Line::from(Span::styled(
                format!(" [ ЭКИПИРОВАН СКИН ПЕРВОНАЧАЛО: {} ] ", w),
                Style::default().fg(Color::LightRed).bg(Color::Rgb(65, 20, 10)).add_modifier(Modifier::BOLD),
            )).alignment(Alignment::Center));
        }
        if p.has_neo_frontier {
            let w = if p.neo_frontier_weapon.is_empty() { "ШЕРИФ / МАРШАЛ" } else { &p.neo_frontier_weapon };
            b_lines.push(Line::from(Span::styled(
                format!(" [ ЭКИПИРОВАН СКИН НОВЫЙ ФРОНТИР: {} ] ", w),
                Style::default().fg(Color::LightYellow).bg(Color::Rgb(50, 35, 10)).add_modifier(Modifier::BOLD),
            )).alignment(Alignment::Center));
        }
        f.render_widget(Paragraph::new(b_lines), chunks[1]);
    }

    let sep = "─".repeat(inner.width as usize);
    f.render_widget(Paragraph::new(Span::styled(&sep, Style::default().fg(Color::DarkGray))), chunks[2]);

    // 3. Tabs Row
    render_profile_tabs(f, chunks[3], app.profile_tab, app);
    let tabs_end_x = app.tab_stats_rect.x + app.tab_stats_rect.width;
    let right_area_w = (chunks[3].x + chunks[3].width).saturating_sub(tabs_end_x);
    if right_area_w > 4 {
        let r_rect = Rect {
            x: tabs_end_x,
            y: chunks[3].y + 1,
            width: right_area_w,
            height: 1,
        };
        if is_skins {
            let mut spans = Vec::new();
            if p.has_kuronami {
                let w = if p.kuronami_weapon.is_empty() { "ВАНДАЛ/ФАНТОМ" } else { &p.kuronami_weapon };
                spans.push(Span::styled(
                    format!(" [ КУРОНАМИ: {} ] ", w),
                    Style::default().fg(Color::LightCyan).bg(Color::Rgb(15, 45, 65)).add_modifier(Modifier::BOLD),
                ));
                spans.push(Span::raw(" "));
            }
            if p.has_nocturnum {
                let w = if p.nocturnum_weapon.is_empty() { "ФАНТОМ" } else { &p.nocturnum_weapon };
                spans.push(Span::styled(
                    format!(" [ ОСТРИЁ ТЬМЫ: {} ] ", w),
                    Style::default().fg(Color::LightMagenta).bg(Color::Rgb(55, 10, 45)).add_modifier(Modifier::BOLD),
                ));
                spans.push(Span::raw(" "));
            }
            if p.has_primordium {
                let w = if p.primordium_weapon.is_empty() { "ВАНДАЛ/ФАНТОМ" } else { &p.primordium_weapon };
                spans.push(Span::styled(
                    format!(" [ ПЕРВОНАЧАЛО: {} ] ", w),
                    Style::default().fg(Color::LightRed).bg(Color::Rgb(65, 20, 10)).add_modifier(Modifier::BOLD),
                ));
                spans.push(Span::raw(" "));
            }
            if p.has_neo_frontier {
                let w = if p.neo_frontier_weapon.is_empty() { "ШЕРИФ/МАРШАЛ" } else { &p.neo_frontier_weapon };
                spans.push(Span::styled(
                    format!(" [ НОВЫЙ ФРОНТИР: {} ] ", w),
                    Style::default().fg(Color::LightYellow).bg(Color::Rgb(50, 35, 10)).add_modifier(Modifier::BOLD),
                ));
                spans.push(Span::raw(" "));
            }
            let denom = total_weapons.max(19).min(19);
            let loaded = loadout.as_ref().map(|l| l.loaded).unwrap_or(false);
            let cnt_col = if loaded && custom_count <= 2 { Color::LightRed } else { Color::LightYellow };
            spans.push(Span::styled(
                format!(" Особых скинов: {} из {} ", custom_count, denom),
                Style::default().fg(cnt_col).add_modifier(Modifier::BOLD),
            ));
            f.render_widget(Paragraph::new(Line::from(spans)).alignment(Alignment::Right), r_rect);
        } else {
            f.render_widget(
                Paragraph::new(Span::styled(
                    " [ БОЕВАЯ СТАТИСТИКА ] ",
                    Style::default().fg(Color::LightGreen).add_modifier(Modifier::BOLD),
                ))
                .alignment(Alignment::Right),
                r_rect,
            );
        }
    }

    f.render_widget(Paragraph::new(Span::styled(&sep, Style::default().fg(Color::DarkGray))), chunks[4]);

    // 4. Body
    if is_skins {
        render_skins_body(f, chunks[5], app, loadout.as_ref());
    } else {
        render_stats_body(f, chunks[5], &p);
    }

    f.render_widget(Paragraph::new(Span::styled(&sep, Style::default().fg(Color::DarkGray))), chunks[6]);

    // 5. Bottom buttons
    let b_back = "Назад";
    let b_tracker = "Открыть Tracker.gg";
    let b_pick = if app.agent_fixed { "Сменить агента" } else { "Выбрать агента" };
    let b_restart = "🔄 Перезапуск";

    let w1 = button_width(b_back);
    let w2 = button_width(b_tracker);
    let w3 = button_width(b_pick);
    let w4 = button_width(b_restart);
    let total_w = w1 + 3 + w2 + 3 + w3 + 3 + w4;
    let mut cx = chunks[7].x + (chunks[7].width.saturating_sub(total_w)) / 2;

    app.back_button_box = Rect { x: cx, y: chunks[7].y, width: w1, height: 3 };
    render_button(f, app.back_button_box, b_back, Color::LightCyan, "back", app);
    cx += w1 + 3;

    app.open_tracker_box = Rect { x: cx, y: chunks[7].y, width: w2, height: 3 };
    render_button(f, app.open_tracker_box, b_tracker, Color::LightGreen, "open_tracker", app);
    cx += w2 + 3;

    app.pick_agent_btn_box = Rect { x: cx, y: chunks[7].y, width: w3, height: 3 };
    render_button(f, app.pick_agent_btn_box, b_pick, Color::LightGreen, "pick_agent_open", app);
    cx += w3 + 3;

    app.restart_btn_box = Rect { x: cx, y: chunks[7].y, width: w4, height: 3 };
    render_button(f, app.restart_btn_box, b_restart, Color::LightRed, "restart_open", app);

    // 6. Optional skin detail modal
    if is_skins && !app.selected_skin_weapon_uuid.is_empty() {
        if let Some(ref l) = loadout {
            if let Some(wsi) = l.weapons.values().find(|w| w.weapon_uuid == app.selected_skin_weapon_uuid) {
                render_skin_detail_modal(f, size, wsi, app);
            }
        }
    }
}

fn render_profile_header(
    f: &mut Frame,
    area: Rect,
    p: &PlayerInfo,
    custom_count: i32,
    loadout_loaded: bool,
    is_skins: bool,
    is_local_pen: bool,
    penalties_status: &str,
) {
    let full_name = if p.tag_line.is_empty() {
        p.game_name.clone()
    } else {
        format!("{}#{}", p.game_name, p.tag_line)
    };
    let no_skins = (loadout_loaded && custom_count == 0)
        || (p.skins_loaded && p.custom_skin_count == 0);
    let name_col = if no_skins { Color::LightRed } else { Color::White };

    let cur_rank = format_rank(p.rank_tier, p.rank_rr, p.rank_peak_tier, p.rank_peak_rr);
    let cur_rank_col = get_rank_color(if p.rank_tier > 2 { p.rank_tier } else { p.rank_peak_tier });

    let (badge_text, badge_col) = if is_skins {
        (" [ КОЛЛЕКЦИЯ СКИНОВ В ИГРЕ ] ", Color::LightCyan)
    } else if p.stats.is_private {
        (" [ ПРОФИЛЬ ЗАКРЫТ НА TRACKER.GG ] ", Color::LightYellow)
    } else if p.stats.source == "Riot Games" {
        (" [ ДАННЫЕ: RIOT COMPETITIVE & MATCH HISTORY ] ", Color::LightGreen)
    } else {
        (" [ ДАННЫЕ: VALORANT TRACKER ] ", Color::LightCyan)
    };

    let badge_w = (utf8_len(badge_text) + 2).min(area.width as usize) as u16;
    let badge_x = (area.x + area.width).saturating_sub(badge_w);
    let badge_rect = Rect {
        x: badge_x,
        y: area.y,
        width: badge_w,
        height: 3.min(area.height),
    };
    let badge_block = Block::default().borders(Borders::ALL).border_style(Style::default().fg(badge_col));
    f.render_widget(
        Paragraph::new(Span::styled(badge_text, Style::default().fg(badge_col).add_modifier(Modifier::BOLD)))
            .block(badge_block),
        badge_rect,
    );

    let mut left_spans = vec![
        Span::styled(" Игрок: ", Style::default().fg(Color::Gray).add_modifier(Modifier::BOLD)),
        Span::styled(full_name, Style::default().fg(name_col).add_modifier(Modifier::BOLD)),
    ];
    if no_skins {
        left_spans.push(Span::styled(" [СМУРФ]", Style::default().fg(Color::LightRed).add_modifier(Modifier::BOLD)));
    }
    if p.is_muted {
        let m_txt = if is_skins { " [В МУТЕ]" } else { " [ В МУТЕ ]" };
        left_spans.push(Span::styled(m_txt, Style::default().fg(Color::LightRed).add_modifier(Modifier::BOLD)));
    }
    left_spans.push(Span::styled(
        format!("  [ {} ]", cur_rank),
        Style::default().fg(cur_rank_col).add_modifier(Modifier::BOLD),
    ));

    let left_rect = Rect {
        x: area.x,
        y: area.y + 1,
        width: badge_x.saturating_sub(area.x),
        height: 1,
    };
    f.render_widget(Paragraph::new(Line::from(left_spans)), left_rect);

    if is_local_pen && area.height >= 4 {
        f.render_widget(
            Paragraph::new(Span::styled(
                format!(" {}", penalties_status),
                Style::default().fg(Color::LightRed).add_modifier(Modifier::BOLD),
            )),
            Rect {
                x: area.x,
                y: area.y + 2,
                width: badge_x.saturating_sub(area.x),
                height: 1,
            },
        );
    }
}

fn render_skins_body(
    f: &mut Frame,
    area: Rect,
    app: &mut App,
    loadout: Option<&PlayerWeaponLoadout>,
) {
    let is_empty = loadout.map(|l| !l.loaded && l.weapons.is_empty()).unwrap_or(true);
    if is_empty {
        let b = Block::default().borders(Borders::ALL);
        let lines = vec![
            Line::raw(""),
            Line::from(Span::styled(
                " Загрузка скинов игрока... ",
                Style::default().fg(Color::LightCyan).add_modifier(Modifier::BOLD),
            )).alignment(Alignment::Center),
            Line::from(Span::styled(
                " (Данные обновляются автоматически без перезапуска) ",
                Style::default().fg(Color::Gray),
            )).alignment(Alignment::Center),
            Line::raw(""),
        ];
        f.render_widget(Paragraph::new(lines).block(b), area);
        return;
    }

    let l = loadout.unwrap();
    let mut sidearms = Vec::new();
    let mut smgs = Vec::new();
    let mut shotguns = Vec::new();
    let mut rifles = Vec::new();
    let mut snipers = Vec::new();
    let mut heavies = Vec::new();
    let mut melee = Vec::new();

    for w in l.weapons.values() {
        match w.category_order {
            1 => sidearms.push(w.clone()),
            2 => smgs.push(w.clone()),
            3 => shotguns.push(w.clone()),
            4 => rifles.push(w.clone()),
            5 => snipers.push(w.clone()),
            6 => heavies.push(w.clone()),
            7 => melee.push(w.clone()),
            _ => rifles.push(w.clone()),
        }
    }

    sidearms.sort_by_key(|w| w.weapon_order);
    smgs.sort_by_key(|w| w.weapon_order);
    shotguns.sort_by_key(|w| w.weapon_order);
    rifles.sort_by_key(|w| w.weapon_order);
    snipers.sort_by_key(|w| w.weapon_order);
    heavies.sort_by_key(|w| w.weapon_order);
    melee.sort_by_key(|w| w.weapon_order);

    let cols = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage(49),
            Constraint::Length(1),
            Constraint::Percentage(50),
        ])
        .split(area);

    // Left column
    let mut left_lines = Vec::new();
    let mut left_y = cols[0].y + 1;
    let left_w = cols[0].width.saturating_sub(2);
    render_cat_section("ПИСТОЛЕТЫ", Color::Cyan, &sidearms, &mut left_lines, cols[0].x + 1, &mut left_y, left_w, app);
    left_lines.push(Line::raw(""));
    left_y += 1;
    render_cat_section("ПИСТОЛЕТЫ-ПУЛЕМЁТЫ", Color::LightMagenta, &smgs, &mut left_lines, cols[0].x + 1, &mut left_y, left_w, app);
    left_lines.push(Line::raw(""));
    left_y += 1;
    render_cat_section("ДРОБОВИКИ", Color::LightRed, &shotguns, &mut left_lines, cols[0].x + 1, &mut left_y, left_w, app);
    f.render_widget(Paragraph::new(left_lines).block(Block::default().borders(Borders::ALL)), cols[0]);

    // Vertical separator
    let v_sep: Vec<Line> = (0..cols[1].height).map(|_| Line::raw("│")).collect();
    f.render_widget(Paragraph::new(v_sep).style(Style::default().fg(Color::DarkGray)), cols[1]);

    // Right column
    let mut right_lines = Vec::new();
    let mut right_y = cols[2].y + 1;
    let right_w = cols[2].width.saturating_sub(2);
    render_cat_section("ВИНТОВКИ", Color::LightGreen, &rifles, &mut right_lines, cols[2].x + 1, &mut right_y, right_w, app);
    right_lines.push(Line::raw(""));
    right_y += 1;
    render_cat_section("СНАЙПЕРСКИЕ ВИНТОВКИ", Color::LightBlue, &snipers, &mut right_lines, cols[2].x + 1, &mut right_y, right_w, app);
    right_lines.push(Line::raw(""));
    right_y += 1;
    render_cat_section("ПУЛЕМЕТЫ", Color::Yellow, &heavies, &mut right_lines, cols[2].x + 1, &mut right_y, right_w, app);
    right_lines.push(Line::raw(""));
    right_y += 1;
    render_cat_section("ХОЛОДНОЕ ОРУЖИЕ", Color::Rgb(255, 215, 0), &melee, &mut right_lines, cols[2].x + 1, &mut right_y, right_w, app);
    f.render_widget(Paragraph::new(right_lines).block(Block::default().borders(Borders::ALL)), cols[2]);
}

fn render_cat_section(
    title: &str,
    title_col: Color,
    weapons: &[WeaponSkinInfo],
    lines: &mut Vec<Line<'static>>,
    start_x: u16,
    curr_y: &mut u16,
    col_w: u16,
    app: &mut App,
) {
    let hdr_prefix = format!("── {} ", title);
    let rem = (col_w as usize).saturating_sub(utf8_len(&hdr_prefix));
    lines.push(Line::from(vec![
        Span::styled(hdr_prefix, Style::default().fg(title_col).add_modifier(Modifier::BOLD)),
        Span::styled("─".repeat(rem), Style::default().fg(Color::Rgb(55, 65, 75))),
    ]));
    *curr_y += 1;

    for w in weapons {
        let row_rect = Rect {
            x: start_x,
            y: *curr_y,
            width: col_w,
            height: 1,
        };
        app.skin_row_boxes.push((row_rect, w.weapon_uuid.clone()));

        let is_selected = app.selected_skin_weapon_uuid == w.weapon_uuid;
        let is_hovered = app.selected_skin_weapon_uuid.is_empty() && rect_contains(row_rect, app.mouse_x, app.mouse_y);

        let name_col = if w.is_custom { Color::LightCyan } else { Color::Gray };
        let is_kuro = is_kuronami_name(&w.skin_name, &w.full_name);
        let is_noct = is_nocturnum_name(&w.skin_name, &w.full_name);
        let is_prim = is_primordium_name(&w.skin_name, &w.full_name);
        let is_neo = is_neo_frontier_name(&w.skin_name, &w.full_name);

        let mut skin_col = if w.is_custom { Color::LightYellow } else { Color::DarkGray };
        if is_kuro { skin_col = Color::LightCyan; }
        else if is_noct { skin_col = Color::LightMagenta; }
        else if is_prim { skin_col = Color::LightRed; }
        else if is_neo { skin_col = Color::LightYellow; }

        let highlight_star = w.is_custom || is_kuro || is_noct || is_prim || is_neo;
        let star_span = if highlight_star {
            Span::styled("* ", Style::default().fg(skin_col).add_modifier(Modifier::BOLD))
        } else {
            Span::styled(". ", Style::default().fg(Color::DarkGray))
        };

        let mut disp_skin = if w.skin_name.is_empty() || !w.is_custom {
            format!("Стандартный {}", w.weapon_name)
        } else {
            w.skin_name.clone()
        };
        let w_prefix = format!("{} ", w.weapon_name);
        if disp_skin.starts_with(&w_prefix) {
            disp_skin = disp_skin[w_prefix.len()..].to_string();
        }
        disp_skin = disp_skin.replace('\n', " ");
        if utf8_len(&disp_skin) > 28 {
            disp_skin = format!("{}..", utf8_substr(&disp_skin, 26));
        }

        let mut skin_style = Style::default().fg(skin_col);
        if highlight_star {
            skin_style = skin_style.add_modifier(Modifier::BOLD);
        }
        if is_kuro { skin_style = skin_style.bg(Color::Rgb(15, 45, 65)); }
        else if is_noct { skin_style = skin_style.bg(Color::Rgb(55, 10, 45)); }
        else if is_prim { skin_style = skin_style.bg(Color::Rgb(65, 20, 10)); }

        let w_padded = format!(" {:<9}", utf8_substr(&w.weapon_name, 9));
        let mut row_spans = vec![
            Span::styled(w_padded, Style::default().fg(name_col).add_modifier(Modifier::BOLD)),
            star_span,
            Span::styled(disp_skin, skin_style),
        ];

        if w.is_custom && !w.chroma_name.is_empty() {
            let c_col = get_chroma_color(&w.chroma_name);
            row_spans.push(Span::raw(" "));
            row_spans.push(Span::styled(
                format!("[{}]", w.chroma_name),
                Style::default().fg(c_col).bg(Color::Rgb(22, 28, 38)).add_modifier(Modifier::BOLD),
            ));
        }

        let mut line = Line::from(row_spans);
        if is_selected {
            line = line.style(Style::default().bg(Color::Rgb(35, 55, 80)).add_modifier(Modifier::BOLD));
        } else if is_hovered && w.is_custom {
            line = line.style(Style::default().bg(Color::Rgb(25, 38, 55)));
        }

        lines.push(line);
        *curr_y += 1;
    }
}

fn render_stats_body(f: &mut Frame, area: Rect, p: &PlayerInfo) {
    let cols = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage(33),
            Constraint::Length(1),
            Constraint::Percentage(33),
            Constraint::Length(1),
            Constraint::Percentage(33),
        ])
        .split(area);

    let fav_agent = if p.stats.fav_agent.is_empty() { "Нет данных" } else { &p.stats.fav_agent };
    let kd_str = if p.is_loading || !p.stats.is_loaded {
        "Загрузка...".to_string()
    } else if p.stats.is_private {
        "Профиль закрыт".to_string()
    } else if p.stats.kd_ratio >= 0.0 {
        format!("{:.2}", p.stats.kd_ratio)
    } else {
        "N/A".to_string()
    };
    let kd_col = if p.stats.is_private {
        Color::LightYellow
    } else if p.stats.kd_ratio >= 1.0 {
        Color::LightGreen
    } else if p.stats.kd_ratio >= 0.0 {
        Color::LightRed
    } else {
        Color::Gray
    };

    let win_str = if p.stats.is_private {
        "Профиль закрыт".to_string()
    } else if p.stats.matches_played > 0 {
        let pct = (p.stats.matches_won as f32 / p.stats.matches_played as f32) * 100.0;
        let losses = (p.stats.matches_played - p.stats.matches_won).max(0);
        format!("{:.1}% ({}W / {}L)", pct, p.stats.matches_won, losses)
    } else if p.rank_wins >= 0 {
        format!("{}W / {}L", p.rank_wins, p.rank_losses.max(0))
    } else {
        "N/A".to_string()
    };

    let acs_str = if p.stats.is_private {
        "Профиль закрыт".to_string()
    } else if p.stats.acs > 0 {
        p.stats.acs.to_string()
    } else {
        "N/A".to_string()
    };

    let matches_str = if p.stats.is_private {
        "Профиль закрыт".to_string()
    } else if p.stats.matches_played > 0 {
        p.stats.matches_played.to_string()
    } else {
        "N/A".to_string()
    };

    // Col 1: Combat Stats
    let sep1 = "─".repeat(cols[0].width as usize);
    let col1_lines = vec![
        Line::from(Span::styled(" БОЕВАЯ СТАТИСТИКА", Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD))),
        Line::from(Span::styled(&sep1, Style::default().fg(Color::DarkGray))),
        Line::from(vec![Span::styled(" Любимый Агент: ", Style::default().fg(Color::Gray)), Span::styled(fav_agent, Style::default().fg(Color::LightYellow).add_modifier(Modifier::BOLD))]),
        Line::from(vec![Span::styled(" K/D Ratio:     ", Style::default().fg(Color::Gray)), Span::styled(kd_str, Style::default().fg(kd_col).add_modifier(Modifier::BOLD))]),
        Line::from(vec![Span::styled(" Winrate:       ", Style::default().fg(Color::Gray)), Span::styled(win_str, Style::default().fg(Color::LightGreen).add_modifier(Modifier::BOLD))]),
        Line::from(vec![Span::styled(" ACS (Счёт):    ", Style::default().fg(Color::Gray)), Span::styled(acs_str, Style::default().fg(Color::LightMagenta).add_modifier(Modifier::BOLD))]),
        Line::from(vec![Span::styled(" Всего матчей:  ", Style::default().fg(Color::Gray)), Span::styled(matches_str, Style::default().add_modifier(Modifier::BOLD))]),
    ];
    f.render_widget(Paragraph::new(col1_lines), cols[0]);

    render_vsep(f, cols[1]);

    // Col 2: Accuracy
    let sep2 = "─".repeat(cols[2].width as usize);
    let mut col2_lines = vec![
        Line::from(Span::styled(" ТОЧНОСТЬ СТРЕЛЬБЫ", Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD))),
        Line::from(Span::styled(&sep2, Style::default().fg(Color::DarkGray))),
    ];
    if p.stats.is_private {
        col2_lines.push(Line::raw(""));
        col2_lines.push(Line::from(Span::styled("  Профиль закрыт игроком  ", Style::default().fg(Color::LightYellow).add_modifier(Modifier::BOLD))).alignment(Alignment::Center));
        col2_lines.push(Line::from(Span::styled("  на сайте Tracker.gg     ", Style::default().fg(Color::Gray))).alignment(Alignment::Center));
    } else {
        let total_shots = p.stats.headshots + p.stats.bodyshots + p.stats.legshots;
        let mut hs_pct = p.stats.hs_percent;
        let mut bs_pct = 0.0f32;
        let mut ls_pct = 0.0f32;
        if total_shots > 0 {
            if hs_pct == 0.0 && p.stats.headshots > 0 {
                hs_pct = p.stats.headshots as f32 / total_shots as f32 * 100.0;
            }
            bs_pct = p.stats.bodyshots as f32 / total_shots as f32 * 100.0;
            ls_pct = p.stats.legshots as f32 / total_shots as f32 * 100.0;
        }
        col2_lines.push(Line::from(vec![
            Span::styled("  В голову (HS):  ", Style::default().fg(Color::Gray)),
            Span::styled(if hs_pct > 0.0 { format!("{:.1}%", hs_pct) } else { "N/A".to_string() }, Style::default().fg(Color::LightRed).add_modifier(Modifier::BOLD)),
            Span::styled(if p.stats.headshots > 0 { format!(" ({})", p.stats.headshots) } else { String::new() }, Style::default().fg(Color::DarkGray)),
        ]));
        col2_lines.push(Line::from(vec![
            Span::styled("  В тело (BS):    ", Style::default().fg(Color::Gray)),
            Span::styled(if bs_pct > 0.0 { format!("{:.1}%", bs_pct) } else { "N/A".to_string() }, Style::default().fg(Color::LightYellow).add_modifier(Modifier::BOLD)),
            Span::styled(if p.stats.bodyshots > 0 { format!(" ({})", p.stats.bodyshots) } else { String::new() }, Style::default().fg(Color::DarkGray)),
        ]));
        col2_lines.push(Line::from(vec![
            Span::styled("  В ноги (LS):    ", Style::default().fg(Color::Gray)),
            Span::styled(if ls_pct > 0.0 { format!("{:.1}%", ls_pct) } else { "N/A".to_string() }, Style::default().fg(Color::LightBlue).add_modifier(Modifier::BOLD)),
            Span::styled(if p.stats.legshots > 0 { format!(" ({})", p.stats.legshots) } else { String::new() }, Style::default().fg(Color::DarkGray)),
        ]));
    }
    f.render_widget(Paragraph::new(col2_lines), cols[2]);

    render_vsep(f, cols[3]);

    // Col 3: Ranks
    let sep3 = "─".repeat(cols[4].width as usize);
    let cur_rank = format_rank(p.rank_tier, p.rank_rr, p.rank_peak_tier, p.rank_peak_rr);
    let pk_rank = format_rank(p.rank_peak_tier, p.rank_peak_rr, 0, 0);
    let cur_col = get_rank_color(if p.rank_tier > 2 { p.rank_tier } else { p.rank_peak_tier });
    let pk_col = get_rank_color(p.rank_peak_tier);

    let col3_lines = vec![
        Line::from(Span::styled(" РАНГИ", Style::default().fg(Color::Green).add_modifier(Modifier::BOLD))),
        Line::from(Span::styled(&sep3, Style::default().fg(Color::DarkGray))),
        Line::from(vec![Span::styled(" Текущий:     ", Style::default().fg(Color::Gray)), Span::styled(cur_rank, Style::default().fg(cur_col).add_modifier(Modifier::BOLD))]),
        Line::from(vec![Span::styled(" Пиковый:     ", Style::default().fg(Color::Gray)), Span::styled(pk_rank, Style::default().fg(pk_col).add_modifier(Modifier::BOLD))]),
    ];
    f.render_widget(Paragraph::new(col3_lines), cols[4]);
}

fn render_vsep(f: &mut Frame, area: Rect) {
    let lines: Vec<Line> = (0..area.height).map(|_| Line::raw("│")).collect();
    f.render_widget(Paragraph::new(lines).style(Style::default().fg(Color::DarkGray)), area);
}

fn render_skin_detail_modal(f: &mut Frame, area: Rect, w: &WeaponSkinInfo, app: &mut App) {
    let popup_w = 64.min(area.width.saturating_sub(4)).max(55.min(area.width));
    let popup_h = 13.min(area.height);
    let px = (area.width.saturating_sub(popup_w)) / 2;
    let py = (area.height.saturating_sub(popup_h)) / 2;
    let modal_rect = Rect { x: px, y: py, width: popup_w, height: popup_h };

    app.skin_modal_box = modal_rect;
    f.render_widget(Clear, modal_rect);

    let block = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Double)
        .border_style(Style::default().fg(Color::Cyan))
        .style(Style::default().bg(Color::Black));
    f.render_widget(block, modal_rect);

    let inner = Rect {
        x: modal_rect.x + 1,
        y: modal_rect.y + 1,
        width: modal_rect.width.saturating_sub(2),
        height: modal_rect.height.saturating_sub(2),
    };

    let s_name = if w.skin_name.is_empty() || !w.is_custom {
        format!("Стандартный {}", w.weapon_name)
    } else {
        w.skin_name.clone()
    };
    let c_name = if w.chroma_name.is_empty() {
        "Стандартная (без расцветок)"
    } else {
        &w.chroma_name
    };

    let sep = "─".repeat(inner.width as usize);
    let title = " 🔍 ПОЛНОЕ НАЗВАНИЕ СКИНА ";
    let hint = "[ ESC / Клик — закрыть ] ";
    let spacer = (inner.width as usize).saturating_sub(utf8_len(title) + utf8_len(hint));

    let lines = vec![
        Line::from(vec![
            Span::styled(title, Style::default().fg(Color::LightYellow).add_modifier(Modifier::BOLD)),
            Span::raw(" ".repeat(spacer)),
            Span::styled(hint, Style::default().fg(Color::Gray)),
        ]),
        Line::from(Span::styled(&sep, Style::default().fg(Color::DarkGray))),
        Line::raw(""),
        Line::from(vec![
            Span::styled("  ▸ Скин:      ", Style::default().fg(Color::Gray).add_modifier(Modifier::BOLD)),
            Span::styled(s_name, Style::default().fg(Color::LightCyan).add_modifier(Modifier::BOLD)),
        ]),
        Line::raw(""),
        Line::from(vec![
            Span::styled("  ▸ Расцветка: ", Style::default().fg(Color::Gray).add_modifier(Modifier::BOLD)),
            Span::styled(c_name, Style::default().fg(Color::LightGreen).add_modifier(Modifier::BOLD)),
        ]),
        Line::raw(""),
        Line::from(Span::styled(&sep, Style::default().fg(Color::DarkGray))),
    ];

    f.render_widget(
        Paragraph::new(lines).style(Style::default().bg(Color::Black)),
        Rect {
            x: inner.x,
            y: inner.y,
            width: inner.width,
            height: inner.height.saturating_sub(3),
        },
    );

    let close_lbl = "✕ ЗАКРЫТЬ";
    let cw = button_width(close_lbl);
    let cx = inner.x + (inner.width.saturating_sub(cw)) / 2;
    let cy = inner.y + inner.height.saturating_sub(3);
    app.skin_modal_close_box = Rect { x: cx, y: cy, width: cw, height: 3 };
    render_button(f, app.skin_modal_close_box, close_lbl, Color::LightCyan, "skin_modal_close", app);
}
