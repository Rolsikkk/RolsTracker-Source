use std::collections::HashMap;
use ratatui::{
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, BorderType, Borders, Cell, Paragraph, Row, Table},
    Frame,
};

use crate::config::CURRENT_VERSION;
use crate::riot::models::PlayerInfo;
use super::app::App;
use super::widgets::{
    build_update_line, button_width, circle_spinner, format_rank, get_rank_color, rect_contains,
    render_button, utf8_len, utf8_substr,
};

const PARTY_COLORS: [Color; 6] = [
    Color::Green,
    Color::Cyan,
    Color::Yellow,
    Color::Magenta,
    Color::LightRed,
    Color::LightBlue,
];

#[derive(Clone)]
struct PartyColorInfo {
    group_index: usize,
    member_count: usize,
}

pub fn render_main(f: &mut Frame, app: &mut App) {
    let area = f.area();
    app.player_boxes.clear();
    app.my_stats_box = Rect::default();
    app.pick_agent_btn_box = Rect::default();
    app.restart_btn_box = Rect::default();
    app.dodge_button_box = Rect::default();
    app.dodge_confirm_box = Rect::default();
    app.dodge_cancel_box = Rect::default();
    app.update_badge_box = Rect::default();
    app.hidden_log_btn_box = Rect::default();

    // 1. Riot Client not running
    if !app.client_connected {
        let spin = circle_spinner(app.frame_count);
        let upd = build_update_line(&app.update_status);

        let chunks = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Percentage(35),
                Constraint::Length(1),
                Constraint::Percentage(15),
                Constraint::Length(1),
                Constraint::Length(1),
                Constraint::Min(0),
            ])
            .split(area);

        f.render_widget(
            Paragraph::new(Span::styled(spin, Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD)))
                .alignment(Alignment::Center),
            chunks[1],
        );
        f.render_widget(
            Paragraph::new(Span::styled(
                " Riot Client не запущен! Ожидание запуска игры... ",
                Style::default().fg(Color::LightRed),
            ))
            .alignment(Alignment::Center),
            chunks[3],
        );
        if let Some((txt, col)) = upd {
            f.render_widget(
                Paragraph::new(Span::styled(txt, Style::default().fg(col))).alignment(Alignment::Center),
                chunks[4],
            );
        }
        return;
    }

    // 2. Waiting in lobby (phase == "none")
    if app.match_state.phase == "none" {
        render_waiting_lobby(f, area, app);
        return;
    }

    // 3. Active match (pregame / coregame)
    let outer_block = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Plain)
        .border_style(Style::default().fg(Color::White));
    f.render_widget(outer_block, area);

    let inner = Rect {
        x: area.x + 1,
        y: area.y + 1,
        width: area.width.saturating_sub(2),
        height: area.height.saturating_sub(2),
    };

    let has_update = app.update_info.available;
    let top_h = if has_update { 3 } else { 1 };
    let is_pregame = app.match_state.phase == "pregame";
    let display_map = app.agent_db.get_map_name(&app.match_state.map_id);
    let has_pregame_banner = is_pregame && !display_map.is_empty();
    let has_penalties = !app.penalties_status.is_empty();
    let has_autopick_banner = is_pregame && !app.auto_pick_status_text.is_empty();

    let mut constraints = vec![
        Constraint::Length(top_h), // Top bar
        Constraint::Length(1),     // Sep
    ];
    if has_pregame_banner {
        constraints.push(Constraint::Length(1)); // Map banner
        constraints.push(Constraint::Length(1)); // Sep
    }
    constraints.push(Constraint::Min(8)); // Teams
    if has_penalties {
        constraints.push(Constraint::Length(1)); // Sep
        constraints.push(Constraint::Length(1)); // Penalties
    }
    if has_autopick_banner {
        constraints.push(Constraint::Length(1)); // Sep
        constraints.push(Constraint::Length(3)); // Auto-pick box
    }
    constraints.push(Constraint::Length(1)); // Bottom sep
    constraints.push(Constraint::Length(3)); // Bottom bar

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints(constraints)
        .split(inner);

    let mut idx = 0usize;

    // Top bar
    render_top_bar(f, chunks[idx], app, &display_map);
    idx += 1;

    let sep_str = "─".repeat(inner.width as usize);
    f.render_widget(
        Paragraph::new(Span::styled(&sep_str, Style::default().fg(Color::DarkGray))),
        chunks[idx],
    );
    idx += 1;

    if has_pregame_banner {
        let banner = Line::from(vec![
            Span::styled(
                " ВЫБРАНА КАРТА: ",
                Style::default().fg(Color::Black).bg(Color::Yellow).add_modifier(Modifier::BOLD),
            ),
            Span::styled(
                format!(" {} ", display_map),
                Style::default()
                    .fg(Color::White)
                    .bg(Color::Rgb(50, 50, 75))
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled(
                " [ВЫБОР АГЕНТОВ] ",
                Style::default().fg(Color::LightGreen).add_modifier(Modifier::BOLD),
            ),
        ]);
        f.render_widget(Paragraph::new(banner).alignment(Alignment::Center), chunks[idx]);
        idx += 1;
        f.render_widget(
            Paragraph::new(Span::styled(&sep_str, Style::default().fg(Color::DarkGray))),
            chunks[idx],
        );
        idx += 1;
    }

    // Teams area
    let teams_area = chunks[idx];
    idx += 1;
    render_teams_section(f, teams_area, app);

    if has_penalties {
        f.render_widget(
            Paragraph::new(Span::styled(&sep_str, Style::default().fg(Color::DarkGray))),
            chunks[idx],
        );
        idx += 1;
        f.render_widget(
            Paragraph::new(Span::styled(
                format!(" ⛔ {} ", app.penalties_status),
                Style::default().fg(Color::LightRed).add_modifier(Modifier::BOLD),
            ))
            .alignment(Alignment::Center),
            chunks[idx],
        );
        idx += 1;
    }

    if has_autopick_banner {
        f.render_widget(
            Paragraph::new(Span::styled(&sep_str, Style::default().fg(Color::DarkGray))),
            chunks[idx],
        );
        idx += 1;
        let txt = format!(" {} ", app.auto_pick_status_text);
        let box_w = (utf8_len(&txt) + 2).min(chunks[idx].width as usize) as u16;
        let bx = chunks[idx].x + (chunks[idx].width.saturating_sub(box_w)) / 2;
        let box_rect = Rect {
            x: bx,
            y: chunks[idx].y,
            width: box_w,
            height: 3,
        };
        let b = Block::default().borders(Borders::ALL).border_type(BorderType::Plain);
        f.render_widget(
            Paragraph::new(Span::styled(
                txt,
                Style::default().fg(Color::LightCyan).add_modifier(Modifier::BOLD),
            ))
            .block(b),
            box_rect,
        );
        idx += 1;
    }

    // Bottom sep
    f.render_widget(
        Paragraph::new(Span::styled(&sep_str, Style::default().fg(Color::DarkGray))),
        chunks[idx],
    );
    idx += 1;

    // Bottom bar
    render_active_bottom_bar(f, chunks[idx], app);
}

fn render_waiting_lobby(f: &mut Frame, area: Rect, app: &mut App) {
    let upd_banner_h = if app.update_info.available { 4 } else { 0 };
    let pen_h = if app.penalties_status.is_empty() { 0 } else { 2 };

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Percentage(22), // Top filler
            Constraint::Length(1),      // Spinner
            Constraint::Percentage(15), // Middle filler
            Constraint::Length(1),      // Update status
            Constraint::Length(upd_banner_h),
            Constraint::Length(1),      // Ожидание начала матча...
            Constraint::Length(1),      // Blank
            Constraint::Length(3),      // Моя статистика button
            Constraint::Length(pen_h),  // Penalties
            Constraint::Min(0),         // Bottom filler
            Constraint::Length(3),      // Bottom bar
        ])
        .split(area);

    let spin = circle_spinner(app.frame_count);
    f.render_widget(
        Paragraph::new(Span::styled(spin, Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD)))
            .alignment(Alignment::Center),
        chunks[1],
    );

    if let Some((txt, col)) = build_update_line(&app.update_status) {
        f.render_widget(
            Paragraph::new(Span::styled(txt, Style::default().fg(col))).alignment(Alignment::Center),
            chunks[3],
        );
    }

    if app.update_info.available {
        let label = format!(
            "🚀 Доступно обновление {} (посмотреть изменения)",
            app.update_info.latest_version
        );
        let bw = button_width(&label).min(area.width);
        let bx = area.x + (area.width.saturating_sub(bw)) / 2;
        app.update_badge_box = Rect {
            x: bx,
            y: chunks[4].y,
            width: bw,
            height: 3,
        };
        render_button(f, app.update_badge_box, &label, Color::LightGreen, "update_badge", app);
    }

    f.render_widget(
        Paragraph::new(Span::styled(" Ожидание начала матча... ", Style::default().fg(Color::DarkGray)))
            .alignment(Alignment::Center),
        chunks[5],
    );

    let stats_label = "Моя статистика";
    let sbw = button_width(stats_label);
    let sbx = area.x + (area.width.saturating_sub(sbw)) / 2;
    app.my_stats_box = Rect {
        x: sbx,
        y: chunks[7].y,
        width: sbw,
        height: 3,
    };
    render_button(f, app.my_stats_box, stats_label, Color::LightCyan, "my_stats", app);

    if !app.penalties_status.is_empty() {
        let p_rect = Rect {
            x: chunks[8].x,
            y: chunks[8].y + 1,
            width: chunks[8].width,
            height: 1,
        };
        f.render_widget(
            Paragraph::new(Span::styled(
                format!(" ⛔ {} ", app.penalties_status),
                Style::default().fg(Color::LightRed).add_modifier(Modifier::BOLD),
            ))
            .alignment(Alignment::Center),
            p_rect,
        );
    }

    // Bottom bar (waiting lobby)
    let bar = chunks[10];
    app.hidden_log_btn_box = Rect {
        x: bar.x,
        y: bar.y,
        width: 3,
        height: 3,
    };
    f.render_widget(
        Paragraph::new("   ").style(Style::default().fg(Color::Black).bg(Color::Black)),
        Rect { x: bar.x, y: bar.y + 1, width: 3, height: 1 },
    );

    let r_label = "🔄 ПЕРЕЗАПУСК";
    let r_w = button_width(r_label);
    app.restart_btn_box = Rect {
        x: bar.x + 3,
        y: bar.y,
        width: r_w,
        height: 3,
    };
    render_button(f, app.restart_btn_box, r_label, Color::LightRed, "restart_open", app);

    let p_label = if app.agent_fixed { "СМЕНИТЬ АГЕНТА" } else { "ВЫБРАТЬ АГЕНТА" };
    let p_w = button_width(p_label);
    app.pick_agent_btn_box = Rect {
        x: app.restart_btn_box.x + r_w + 3,
        y: bar.y,
        width: p_w,
        height: 3,
    };
    render_button(f, app.pick_agent_btn_box, p_label, Color::LightGreen, "pick_agent_open", app);

    if app.agent_fixed && !app.fixed_agent_name.is_empty() {
        let fx_x = app.pick_agent_btn_box.x + p_w + 3;
        let fx_txt = format!("Выбран: {} (авто-пик 4-6с)", app.fixed_agent_name);
        if fx_x < bar.x + bar.width {
            f.render_widget(
                Paragraph::new(Span::styled(
                    fx_txt,
                    Style::default().fg(Color::LightGreen).add_modifier(Modifier::BOLD),
                )),
                Rect {
                    x: fx_x,
                    y: bar.y + 1,
                    width: (bar.x + bar.width).saturating_sub(fx_x),
                    height: 1,
                },
            );
        }
    }
}

fn render_top_bar(f: &mut Frame, area: Rect, app: &mut App, display_map: &str) {
    let phase_str = if app.match_state.phase == "coregame" {
        "В ИГРЕ (Core Game)"
    } else {
        "ВЫБОР АГЕНТА (Agent Select)"
    };
    let map_str = if display_map.is_empty() { "N/A" } else { display_map };
    let reg_str = if app.server_region.is_empty() { "N/A" } else { &app.server_region };

    let line = Line::from(vec![
        Span::styled(" ROLSTRACKER ", Style::default().fg(Color::White).add_modifier(Modifier::BOLD)),
        Span::styled(format!("({}) ", CURRENT_VERSION), Style::default().fg(Color::DarkGray)),
        Span::raw("│  Режим: "),
        Span::styled(phase_str, Style::default().fg(Color::Green).add_modifier(Modifier::BOLD)),
        Span::raw(" | Карта: "),
        Span::styled(map_str, Style::default().fg(Color::LightYellow).add_modifier(Modifier::BOLD)),
        Span::raw(" | Сервер: "),
        Span::styled(reg_str, Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD)),
    ]);

    if app.update_info.available {
        let u_label = format!("🚀 Доступно обновление {}", app.update_info.latest_version);
        let uw = button_width(&u_label);
        let ux = (area.x + area.width).saturating_sub(uw);
        app.update_badge_box = Rect {
            x: ux,
            y: area.y,
            width: uw,
            height: 3,
        };
        f.render_widget(
            Paragraph::new(line),
            Rect {
                x: area.x,
                y: area.y + 1,
                width: ux.saturating_sub(area.x),
                height: 1,
            },
        );
        render_button(f, app.update_badge_box, &u_label, Color::LightGreen, "update_badge", app);
    } else {
        f.render_widget(Paragraph::new(line), area);
    }
}

fn render_teams_section(f: &mut Frame, area: Rect, app: &mut App) {
    let mut party_counts: HashMap<String, usize> = HashMap::new();
    for p in &app.match_state.players {
        if !p.party_id.is_empty() && p.party_id != "00000000-0000-0000-0000-000000000000" {
            *party_counts.entry(p.party_id.clone()).or_insert(0) += 1;
        }
    }

    let mut party_group_map: HashMap<String, PartyColorInfo> = HashMap::new();
    let mut next_group_idx = 1usize;
    for p in &app.match_state.players {
        if !p.party_id.is_empty() && p.party_id != "00000000-0000-0000-0000-000000000000" {
            let cnt = party_counts.get(&p.party_id).copied().unwrap_or(0);
            if cnt > 1 && !party_group_map.contains_key(&p.party_id) {
                party_group_map.insert(
                    p.party_id.clone(),
                    PartyColorInfo {
                        group_index: next_group_idx,
                        member_count: cnt,
                    },
                );
                next_group_idx += 1;
            }
        }
    }

    let mut team1 = Vec::new();
    let mut team2 = Vec::new();
    for p in &app.match_state.players {
        if p.team_id == "Red" || p.team_id == "Defender" {
            team1.push(p.clone());
        } else if p.team_id == "Blue" || p.team_id == "Attacker" {
            team2.push(p.clone());
        } else {
            team1.push(p.clone());
        }
    }

    let side_by_side = area.width >= 178 && area.height < 50;

    if !team1.is_empty() && !team2.is_empty() {
        if side_by_side {
            let cols = Layout::default()
                .direction(Direction::Horizontal)
                .constraints([
                    Constraint::Percentage(49),
                    Constraint::Length(1),
                    Constraint::Percentage(50),
                ])
                .split(area);
            render_team_table(f, cols[0], " [Команда 1 / ВРАГИ (RED)]", Color::LightRed, &team1, &party_group_map, app);
            let v_sep: Vec<Line> = (0..cols[1].height).map(|_| Line::raw("│")).collect();
            f.render_widget(Paragraph::new(v_sep).style(Style::default().fg(Color::DarkGray)), cols[1]);
            render_team_table(f, cols[2], " [Команда 2 / ВАШИ (BLUE)]", Color::LightBlue, &team2, &party_group_map, app);
        } else {
            let t1_h = (team1.len() as u16 + 4).min(area.height / 2);
            let t2_h = (team2.len() as u16 + 4).min(area.height.saturating_sub(t1_h + 1));
            let rows = Layout::default()
                .direction(Direction::Vertical)
                .constraints([
                    Constraint::Length(t1_h),
                    Constraint::Length(1),
                    Constraint::Length(t2_h),
                    Constraint::Min(0),
                ])
                .split(area);

            render_team_table(f, rows[0], " [Команда 1 / ВРАГИ (RED)]", Color::LightRed, &team1, &party_group_map, app);
            let sep = "─".repeat(area.width as usize);
            f.render_widget(Paragraph::new(Span::styled(sep, Style::default().fg(Color::DarkGray))), rows[1]);
            render_team_table(f, rows[2], " [Команда 2 / ВАШИ (BLUE)]", Color::LightBlue, &team2, &party_group_map, app);
        }
    } else {
        let active = if team1.is_empty() { team2 } else { team1 };
        let title = if app.match_state.phase == "pregame" {
            " [ВАША КОМАНДА / ALLIES]"
        } else {
            " [ИГРОКИ]"
        };
        render_team_table(f, area, title, Color::LightCyan, &active, &party_group_map, app);
    }
}

fn render_team_table(
    f: &mut Frame,
    area: Rect,
    title: &str,
    title_color: Color,
    team: &[PlayerInfo],
    party_group_map: &HashMap<String, PartyColorInfo>,
    app: &mut App,
) {
    if area.height < 4 || area.width < 30 {
        return;
    }

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(1), Constraint::Min(3)])
        .split(area);

    f.render_widget(
        Paragraph::new(Span::styled(title, Style::default().fg(title_color).add_modifier(Modifier::BOLD)))
            .alignment(Alignment::Center),
        chunks[0],
    );

    // Compute table width & center horizontally
    let c0_w: u16 = 10; // " #1 5-СТАК "
    let c2_w: u16 = 12; // " Агент "
    let c3_w: u16 = 21; // " Ascendant 3 (99 RR) "
    let c4_w: u16 = 9;  // " Закрыт "
    let fixed_w = c0_w + 1 + c2_w + c3_w + c4_w + 2; // +1 for '│', +2 for outer border
    let c1_w: u16 = area.width.saturating_sub(fixed_w).clamp(24, 48);
    let table_w = (fixed_w + c1_w).min(area.width);
    let left_x = area.x + (area.width.saturating_sub(table_w)) / 2;
    let table_h = (team.len() as u16 + 4).min(chunks[1].height);

    let table_rect = Rect {
        x: left_x,
        y: chunks[1].y,
        width: table_w,
        height: table_h,
    };

    let mut rows: Vec<Row> = Vec::new();
    // Header double bottom border row (1:1 with FTXUI Table::SelectRow(0).BorderBottom(DOUBLE))
    let sep_row = Row::new(vec![
        Cell::from("═".repeat(c0_w as usize)),
        Cell::from("│"),
        Cell::from("═".repeat(c1_w as usize)),
        Cell::from("═".repeat(c2_w as usize)),
        Cell::from("═".repeat(c3_w as usize)),
        Cell::from("═".repeat(c4_w as usize)),
    ])
    .height(1);
    rows.push(sep_row);

    let name_col_start_x = table_rect.x + 1 + c0_w + 1;

    for (i, p) in team.iter().enumerate() {
        let row_y = table_rect.y + 3 + i as u16;
        let name_rect = Rect {
            x: name_col_start_x,
            y: row_y,
            width: c1_w,
            height: 1,
        };
        if row_y < table_rect.y + table_rect.height.saturating_sub(1) {
            app.player_boxes.push((name_rect, p.puuid.clone()));
        }
        let name_hovered = rect_contains(name_rect, app.mouse_x, app.mouse_y);

        // Party col
        let party_cell = if !p.party_id.is_empty() {
            if let Some(p_info) = party_group_map.get(&p.party_id) {
                let p_col = PARTY_COLORS[(p_info.group_index - 1) % PARTY_COLORS.len()];
                let p_label = if p.detected_party_size >= 2 {
                    p.detected_party_label.clone()
                } else {
                    match p_info.member_count {
                        2 => "ДУО".to_string(),
                        3 => "ТРИО".to_string(),
                        4 => "4-СТАК".to_string(),
                        n if n >= 5 => "5-СТАК".to_string(),
                        _ => String::new(),
                    }
                };
                let full_str = if p_label.is_empty() {
                    format!(" #{} ", p_info.group_index)
                } else {
                    format!(" #{} {} ", p_info.group_index, p_label)
                };
                Cell::from(Line::from(Span::styled(
                    full_str,
                    Style::default().fg(p_col).add_modifier(Modifier::BOLD),
                )).alignment(Alignment::Center))
            } else {
                Cell::from(Line::from(Span::styled("-", Style::default().fg(Color::DarkGray))).alignment(Alignment::Center))
            }
        } else {
            Cell::from(Line::from(Span::styled("-", Style::default().fg(Color::DarkGray))).alignment(Alignment::Center))
        };

        // Name & Badges
        let mut full_name = if p.tag_line.is_empty() {
            p.game_name.clone()
        } else {
            format!("{}#{}", p.game_name, p.tag_line)
        };
        if full_name.is_empty() {
            full_name = "Player#VAL".to_string();
        }
        if utf8_len(&full_name) > 15 {
            full_name = format!("{}..", utf8_substr(&full_name, 13));
        }

        let has_no_skins = p.skins_loaded && p.custom_skin_count == 0;
        let col_count = (p.has_kuronami as u8)
            + (p.has_nocturnum as u8)
            + (p.has_primordium as u8)
            + (p.has_neo_frontier as u8);

        let mut name_parts: Vec<Span> = Vec::new();
        if !p.is_connected || !p.connection_status.is_empty() {
            let st = if p.connection_status.is_empty() { "[AFK]" } else { &p.connection_status };
            name_parts.push(Span::styled(
                format!(" {} ", full_name),
                Style::default().fg(Color::LightRed).add_modifier(Modifier::BOLD),
            ));
            name_parts.push(Span::styled(
                st.to_string(),
                Style::default().fg(Color::Red).add_modifier(Modifier::BOLD | Modifier::REVERSED),
            ));
        } else if has_no_skins {
            name_parts.push(Span::styled(
                format!(" {} ", full_name),
                Style::default().fg(Color::LightRed).add_modifier(Modifier::BOLD),
            ));
            name_parts.push(Span::styled(
                "[СМУРФ] ",
                Style::default().fg(Color::LightRed).add_modifier(Modifier::BOLD),
            ));
        } else if col_count >= 2 {
            name_parts.push(Span::styled(
                format!(" {} ", full_name),
                Style::default().fg(Color::LightYellow).bg(Color::Rgb(40, 20, 50)).add_modifier(Modifier::BOLD),
            ));
        } else if p.has_kuronami {
            name_parts.push(Span::styled(
                format!(" {} ", full_name),
                Style::default().fg(Color::LightCyan).bg(Color::Rgb(15, 45, 65)).add_modifier(Modifier::BOLD),
            ));
        } else if p.has_nocturnum {
            name_parts.push(Span::styled(
                format!(" {} ", full_name),
                Style::default().fg(Color::LightMagenta).bg(Color::Rgb(55, 10, 45)).add_modifier(Modifier::BOLD),
            ));
        } else if p.has_primordium {
            name_parts.push(Span::styled(
                format!(" {} ", full_name),
                Style::default().fg(Color::LightRed).bg(Color::Rgb(65, 20, 10)).add_modifier(Modifier::BOLD),
            ));
        } else if p.has_neo_frontier {
            name_parts.push(Span::styled(
                format!(" {} ", full_name),
                Style::default().fg(Color::LightYellow).bg(Color::Rgb(50, 35, 10)).add_modifier(Modifier::BOLD),
            ));
        } else if p.is_muted {
            name_parts.push(Span::styled(
                format!(" {} ", full_name),
                Style::default().fg(Color::DarkGray),
            ));
        } else {
            name_parts.push(Span::raw(format!(" {} ", full_name)));
        }

        if p.is_muted {
            name_parts.push(Span::styled(
                "[MUTE] ",
                Style::default().fg(Color::LightRed).add_modifier(Modifier::BOLD),
            ));
        }
        if p.has_kuronami {
            name_parts.push(Span::styled(
                " [КУРОНАМИ]",
                Style::default().fg(Color::LightCyan).bg(Color::Rgb(10, 30, 45)).add_modifier(Modifier::BOLD),
            ));
        }
        if p.has_nocturnum {
            name_parts.push(Span::styled(
                " [НОКТЮРНУМ]",
                Style::default().fg(Color::LightMagenta).bg(Color::Rgb(45, 10, 35)).add_modifier(Modifier::BOLD),
            ));
        }
        if p.has_primordium {
            name_parts.push(Span::styled(
                " [ПРИМОРДИУМ]",
                Style::default().fg(Color::LightRed).bg(Color::Rgb(55, 15, 10)).add_modifier(Modifier::BOLD),
            ));
        }
        if p.has_neo_frontier {
            name_parts.push(Span::styled(
                " [ФРОНТИР]",
                Style::default().fg(Color::LightYellow).bg(Color::Rgb(50, 35, 10)).add_modifier(Modifier::BOLD),
            ));
        }

        if name_hovered {
            for sp in &mut name_parts {
                sp.style = sp.style.add_modifier(Modifier::REVERSED);
            }
        }

        // Agent
        let mut agent = if p.character_id.is_empty() {
            "Пикает...".to_string()
        } else {
            app.agent_db.get_agent_name(&p.character_id)
        };
        if utf8_len(&agent) > 9 {
            agent = format!("{}..", utf8_substr(&agent, 7));
        }

        // Rank
        let mut rank_str = format_rank(p.rank_tier, p.rank_rr, p.rank_peak_tier, p.rank_peak_rr);
        if utf8_len(&rank_str) > 16 {
            rank_str = format!("{}..", utf8_substr(&rank_str, 14));
        }
        let r_col = get_rank_color(if p.rank_tier > 2 { p.rank_tier } else { p.rank_peak_tier });

        // K/D
        let (kd_str, kd_col) = if p.is_loading || !p.stats.is_loaded {
            ("...".to_string(), Color::White)
        } else if p.stats.is_private {
            ("Закрыт".to_string(), Color::LightYellow)
        } else if p.stats.kd_ratio >= 0.0 {
            (
                format!("{:.2}", p.stats.kd_ratio),
                if p.stats.kd_ratio >= 1.0 { Color::LightGreen } else { Color::LightRed },
            )
        } else {
            ("N/A".to_string(), Color::Gray)
        };

        rows.push(Row::new(vec![
            party_cell,
            Cell::from("│"),
            Cell::from(Line::from(name_parts)),
            Cell::from(Line::from(format!(" {} ", agent)).alignment(Alignment::Center)),
            Cell::from(Line::from(Span::styled(format!(" {} ", rank_str), Style::default().fg(r_col))).alignment(Alignment::Center)),
            Cell::from(Line::from(Span::styled(format!(" {} ", kd_str), Style::default().fg(kd_col))).alignment(Alignment::Center)),
        ]));
    }

    let header = Row::new(vec![
        Cell::from(Line::from(" # ").alignment(Alignment::Center)),
        Cell::from("│"),
        Cell::from(" Игрок "),
        Cell::from(Line::from(" Агент ").alignment(Alignment::Center)),
        Cell::from(Line::from(" Ранг ").alignment(Alignment::Center)),
        Cell::from(Line::from(" K/D ").alignment(Alignment::Center)),
    ])
    .style(Style::default().add_modifier(Modifier::BOLD));

    let widths = [
        Constraint::Length(c0_w),
        Constraint::Length(1),
        Constraint::Length(c1_w),
        Constraint::Length(c2_w),
        Constraint::Length(c3_w),
        Constraint::Length(c4_w),
    ];

    let table = Table::new(rows, widths)
        .header(header)
        .column_spacing(0)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_type(BorderType::Plain),
        );

    f.render_widget(table, table_rect);
}

fn render_active_bottom_bar(f: &mut Frame, area: Rect, app: &mut App) {
    app.hidden_log_btn_box = Rect {
        x: area.x,
        y: area.y,
        width: 3,
        height: 3,
    };
    f.render_widget(
        Paragraph::new("   ").style(Style::default().fg(Color::Black).bg(Color::Black)),
        Rect { x: area.x, y: area.y + 1, width: 3, height: 1 },
    );

    let mut cur_x = area.x + 3;

    let r_label = "🔄 ПЕРЕЗАПУСК";
    let r_w = button_width(r_label);
    app.restart_btn_box = Rect { x: cur_x, y: area.y, width: r_w, height: 3 };
    render_button(f, app.restart_btn_box, r_label, Color::LightRed, "restart_open", app);
    cur_x += r_w + 3;

    let p_label = if app.agent_fixed { "СМЕНИТЬ АГЕНТА" } else { "ВЫБРАТЬ АГЕНТА" };
    let p_w = button_width(p_label);
    app.pick_agent_btn_box = Rect { x: cur_x, y: area.y, width: p_w, height: 3 };
    render_button(f, app.pick_agent_btn_box, p_label, Color::LightGreen, "pick_agent_open", app);
    cur_x += p_w;

    if app.agent_fixed && !app.fixed_agent_name.is_empty() {
        cur_x += 3;
        let fx_txt = format!("Выбран: {} (авто-пик 4-6с)", app.fixed_agent_name);
        let fx_w = utf8_len(&fx_txt) as u16;
        if cur_x < area.x + area.width {
            f.render_widget(
                Paragraph::new(Span::styled(
                    fx_txt,
                    Style::default().fg(Color::LightGreen).add_modifier(Modifier::BOLD),
                )),
                Rect {
                    x: cur_x,
                    y: area.y + 1,
                    width: fx_w.min((area.x + area.width).saturating_sub(cur_x)),
                    height: 1,
                },
            );
        }
        cur_x += fx_w;
    }

    if app.match_state.phase == "pregame" {
        cur_x += 3;
        if !app.dodge_confirm {
            let d_label = "УКЛОНИТЬСЯ";
            let d_w = button_width(d_label);
            app.dodge_button_box = Rect { x: cur_x, y: area.y, width: d_w, height: 3 };
            render_button(f, app.dodge_button_box, d_label, Color::LightRed, "dodge", app);
            cur_x += d_w;
        } else {
            let ask = " Выйти? ";
            let ask_w = utf8_len(ask) as u16;
            f.render_widget(
                Paragraph::new(Span::styled(
                    ask,
                    Style::default().fg(Color::LightRed).add_modifier(Modifier::BOLD),
                )),
                Rect { x: cur_x, y: area.y + 1, width: ask_w, height: 1 },
            );
            cur_x += ask_w;

            let yes_w = button_width("ДА");
            app.dodge_confirm_box = Rect { x: cur_x, y: area.y, width: yes_w, height: 3 };
            render_button(f, app.dodge_confirm_box, "ДА", Color::LightRed, "dodge_confirm", app);
            cur_x += yes_w + 1;

            let no_w = button_width("ОТМЕНА");
            app.dodge_cancel_box = Rect { x: cur_x, y: area.y, width: no_w, height: 3 };
            render_button(f, app.dodge_cancel_box, "ОТМЕНА", Color::Gray, "dodge_cancel", app);
            cur_x += no_w;
        }
    }

    let ms_label = "Мои скины и статистика";
    let ms_w = button_width(ms_label);
    let rem = (area.x + area.width).saturating_sub(cur_x);
    if rem >= ms_w {
        let ms_x = cur_x + (rem - ms_w) / 2;
        app.my_stats_box = Rect { x: ms_x, y: area.y, width: ms_w, height: 3 };
        render_button(f, app.my_stats_box, ms_label, Color::LightYellow, "my_stats", app);
    }
}
