use ratatui::{
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, BorderType, Borders, Cell, Paragraph, Row, Table},
    Frame,
};

use super::app::App;
use crate::riot::models::PlayerInfo;

pub fn format_rank(tier: i32, rr: i32) -> (String, Color) {
    match tier {
        0 => ("Без ранга".to_string(), Color::DarkGray),
        3 => (format!("Iron 1 ({} RR)", rr), Color::Rgb(140, 140, 140)),
        4 => (format!("Iron 2 ({} RR)", rr), Color::Rgb(140, 140, 140)),
        5 => (format!("Iron 3 ({} RR)", rr), Color::Rgb(140, 140, 140)),
        6 => (format!("Bronze 1 ({} RR)", rr), Color::Rgb(165, 113, 78)),
        7 => (format!("Bronze 2 ({} RR)", rr), Color::Rgb(165, 113, 78)),
        8 => (format!("Bronze 3 ({} RR)", rr), Color::Rgb(165, 113, 78)),
        9 => (format!("Silver 1 ({} RR)", rr), Color::Rgb(200, 200, 200)),
        10 => (format!("Silver 2 ({} RR)", rr), Color::Rgb(200, 200, 200)),
        11 => (format!("Silver 3 ({} RR)", rr), Color::Rgb(200, 200, 200)),
        12 => (format!("Gold 1 ({} RR)", rr), Color::Rgb(230, 200, 60)),
        13 => (format!("Gold 2 ({} RR)", rr), Color::Rgb(230, 200, 60)),
        14 => (format!("Gold 3 ({} RR)", rr), Color::Rgb(230, 200, 60)),
        15 => (format!("Platinum 1 ({} RR)", rr), Color::Rgb(50, 180, 220)),
        16 => (format!("Platinum 2 ({} RR)", rr), Color::Rgb(50, 180, 220)),
        17 => (format!("Platinum 3 ({} RR)", rr), Color::Rgb(50, 180, 220)),
        18 => (format!("Diamond 1 ({} RR)", rr), Color::Rgb(210, 100, 230)),
        19 => (format!("Diamond 2 ({} RR)", rr), Color::Rgb(210, 100, 230)),
        20 => (format!("Diamond 3 ({} RR)", rr), Color::Rgb(210, 100, 230)),
        21 => (format!("Ascendant 1 ({} RR)", rr), Color::Rgb(80, 220, 130)),
        22 => (format!("Ascendant 2 ({} RR)", rr), Color::Rgb(80, 220, 130)),
        23 => (format!("Ascendant 3 ({} RR)", rr), Color::Rgb(80, 220, 130)),
        24 => (format!("Immortal 1 ({} RR)", rr), Color::Rgb(230, 50, 70)),
        25 => (format!("Immortal 2 ({} RR)", rr), Color::Rgb(230, 50, 70)),
        26 => (format!("Immortal 3 ({} RR)", rr), Color::Rgb(230, 50, 70)),
        27 => (format!("Radiant ({} RR)", rr), Color::Rgb(255, 255, 140)),
        _ => ("Unrated".to_string(), Color::DarkGray),
    }
}

pub fn render_main(f: &mut Frame, app: &mut App) {
    let screen_area = f.area();

    // Outer border wrapping the entire application screen (exactly like C++ FTXUI)
    let outer_block = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .style(Style::default().fg(Color::DarkGray));
    f.render_widget(outer_block, screen_area);

    let inner_area = Rect {
        x: screen_area.x + 1,
        y: screen_area.y + 1,
        width: screen_area.width.saturating_sub(2),
        height: screen_area.height.saturating_sub(2),
    };

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(1), // Top Header
            Constraint::Length(1), // Horizontal Line
            Constraint::Min(8),    // Center Content (Table / Waiting)
            Constraint::Length(1), // Bottom Separator
            Constraint::Length(3), // Bottom Button Bar
        ])
        .split(inner_area);

    // 1. TOP HEADER (Matching C++ format)
    let display_map_name = app.agent_db.get_map_name(&app.match_state.map_id);
    let phase_str = if app.match_state.phase == "coregame" {
        ("В ИГРЕ (Core Game)", Color::Green)
    } else if app.match_state.phase == "pregame" {
        ("ВЫБОР АГЕНТА (Agent Select)", Color::Yellow)
    } else {
        ("ГЛАВНОЕ МЕНЮ", Color::DarkGray)
    };

    let header_line = Line::from(vec![
        Span::styled(" ROLSTRACKER ", Style::default().fg(Color::White).add_modifier(Modifier::BOLD)),
        Span::styled("(v3.6.1) ", Style::default().fg(Color::DarkGray)),
        Span::raw("│  Режим: "),
        Span::styled(phase_str.0, Style::default().fg(phase_str.1).add_modifier(Modifier::BOLD)),
        Span::raw(" │ Карта: "),
        Span::styled(
            if display_map_name.is_empty() { "Ожидание...".to_string() } else { display_map_name.clone() },
            Style::default().fg(Color::Rgb(255, 230, 100)).add_modifier(Modifier::BOLD),
        ),
        Span::raw(" │ Сервер: "),
        Span::styled("eu ", Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD)),
    ]);
    f.render_widget(Paragraph::new(header_line), chunks[0]);

    // Horizontal Separator
    let sep_line = "─".repeat(chunks[1].width as usize);
    f.render_widget(Paragraph::new(sep_line).style(Style::default().fg(Color::Rgb(60, 60, 70))), chunks[1]);

    // 2. CENTER CONTENT
    if app.match_state.phase == "none" || app.match_state.players.is_empty() {
        render_waiting_view(f, chunks[2], app);
    } else {
        render_tables_view(f, chunks[2], app);
    }

    // Bottom Separator
    let sep_bottom = "─".repeat(chunks[3].width as usize);
    f.render_widget(Paragraph::new(sep_bottom).style(Style::default().fg(Color::Rgb(60, 60, 70))), chunks[3]);

    // 3. BOTTOM BUTTON BAR (Interactive Buttons matching C++ Photo 2)
    render_bottom_bar(f, chunks[4], app);
}

fn render_waiting_view(f: &mut Frame, area: Rect, app: &App) {
    let spinner_frames = ["  -  ", " \\   ", "  |  ", "  /  "];
    let spinner = spinner_frames[(app.frame_count / 3) % spinner_frames.len()];

    let wait_chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Percentage(35),
            Constraint::Length(3),
            Constraint::Length(2),
            Constraint::Percentage(45),
        ])
        .split(area);

    let spinner_p = Paragraph::new(spinner)
        .style(Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD))
        .alignment(Alignment::Center);
    f.render_widget(spinner_p, wait_chunks[1]);

    let status_line = if !app.client_connected {
        Line::from(Span::styled(
            " Riot Client не запущен! Ожидание запуска игры... ",
            Style::default().fg(Color::LightRed).add_modifier(Modifier::BOLD),
        ))
    } else {
        Line::from(Span::styled(
            " Ожидание начала матча... ",
            Style::default().fg(Color::Gray),
        ))
    };
    f.render_widget(Paragraph::new(status_line).alignment(Alignment::Center), wait_chunks[2]);
}

fn render_tables_view(f: &mut Frame, area: Rect, app: &mut App) {
    let mut team_red = Vec::new();
    let mut team_blue = Vec::new();

    for (idx, p) in app.match_state.players.iter().enumerate() {
        if p.team_id == "Red" || p.team_id == "Defender" {
            team_red.push((idx, p.clone()));
        } else {
            team_blue.push((idx, p.clone()));
        }
    }

    // Reset player row hitboxes for mouse clicks
    app.player_row_rects.clear();

    if team_red.is_empty() || team_blue.is_empty() {
        // Single Team (e.g. Shooting Range / Deathmatch - photo 2)
        let active_team = if team_red.is_empty() { team_blue } else { team_red };
        let title = if app.match_state.phase == "pregame" { " [ВАША КОМАНДА / ALLIES]" } else { " [ИГРОКИ]" };

        let v_chunks = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Length(1), // Title
                Constraint::Min(5),    // Table
                Constraint::Min(1),    // Spacer
            ])
            .split(area);

        // Centered title
        let title_p = Paragraph::new(Span::styled(title, Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD)))
            .alignment(Alignment::Center);
        f.render_widget(title_p, v_chunks[0]);

        render_grid_table(f, v_chunks[1], &active_team, app);
    } else {
        // Two Teams
        let t_chunks = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Length(1),
                Constraint::Percentage(48),
                Constraint::Length(1),
                Constraint::Percentage(48),
            ])
            .split(area);

        let t1_p = Paragraph::new(Span::styled(" [Команда 1 / ВРАГИ (RED)]", Style::default().fg(Color::Red).add_modifier(Modifier::BOLD)))
            .alignment(Alignment::Center);
        f.render_widget(t1_p, t_chunks[0]);
        render_grid_table(f, t_chunks[1], &team_red, app);

        let t2_p = Paragraph::new(Span::styled(" [Команда 2 / ВАШИ (BLUE)]", Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD)))
            .alignment(Alignment::Center);
        f.render_widget(t2_p, t_chunks[2]);
        render_grid_table(f, t_chunks[3], &team_blue, app);
    }
}

fn render_grid_table(f: &mut Frame, area: Rect, players: &[(usize, PlayerInfo)], app: &mut App) {
    // Horizontally center the table
    let table_width = 82.min(area.width.saturating_sub(4));
    let left_margin = (area.width.saturating_sub(table_width)) / 2;

    let centered_area = Rect {
        x: area.x + left_margin,
        y: area.y,
        width: table_width,
        height: (players.len() as u16 + 4).min(area.height),
    };

    let header_cells = [" # ", " Игрок ", " Агент ", " Ранг ", " K/D "]
        .iter()
        .map(|h| Cell::from(*h).style(Style::default().fg(Color::White).add_modifier(Modifier::BOLD)));
    let header = Row::new(header_cells).height(1).bottom_margin(0);

    let rows: Vec<Row> = players.iter().enumerate().map(|(r_idx, (global_idx, p))| {
        let is_selected = *global_idx == app.selected_player_idx;

        // Save hitbox for mouse click on player row
        let row_y = centered_area.y + 2 + r_idx as u16;
        app.player_row_rects.push((
            Rect {
                x: centered_area.x,
                y: row_y,
                width: centered_area.width,
                height: 1,
            },
            *global_idx,
        ));

        // Hover detection via mouse
        let is_hovered = app.mouse_y == row_y && app.mouse_x >= centered_area.x && app.mouse_x < centered_area.x + centered_area.width;

        // 1. Party
        let party_span = if !p.detected_party_label.is_empty() {
            Span::styled(format!(" {} ", p.detected_party_label), Style::default().fg(Color::Rgb(100, 220, 255)).add_modifier(Modifier::BOLD))
        } else {
            Span::styled(" - ", Style::default().fg(Color::DarkGray))
        };

        // 2. Name with Badges
        let mut name_parts = Vec::new();
        let base_name = if !p.game_name.is_empty() {
            format!("{}#{}", p.game_name, p.tag_line)
        } else if p.incognito {
            "Стример (Скрыт)".to_string()
        } else {
            "Игрок".to_string()
        };

        name_parts.push(Span::styled(
            format!(" {} ", base_name),
            Style::default().fg(if is_selected || is_hovered { Color::Yellow } else { Color::White }),
        ));

        if p.has_neo_frontier {
            name_parts.push(Span::styled("[ФРОНТИР] ", Style::default().bg(Color::Rgb(50, 35, 10)).fg(Color::Yellow).add_modifier(Modifier::BOLD)));
        }
        if p.has_kuronami {
            name_parts.push(Span::styled("[КУРОНАМИ] ", Style::default().bg(Color::Rgb(10, 30, 45)).fg(Color::Cyan).add_modifier(Modifier::BOLD)));
        }
        if p.has_nocturnum {
            name_parts.push(Span::styled("[НОКТЮРНУМ] ", Style::default().bg(Color::Rgb(45, 10, 35)).fg(Color::LightMagenta).add_modifier(Modifier::BOLD)));
        }
        if p.is_booster && p.skins_loaded {
            name_parts.push(Span::styled("[БУСТЕР ⚡] ", Style::default().bg(Color::Rgb(50, 40, 10)).fg(Color::Yellow).add_modifier(Modifier::BOLD)));
        }

        // 3. Agent
        let agent = app.agent_db.get_agent_name(&p.character_id);

        // 4. Rank
        let (rank_name, rank_col) = format_rank(p.rank_tier, p.rank_rr);

        // 5. K/D
        let kd_span = if p.stats.is_private {
            Span::styled(" Закрыт ", Style::default().fg(Color::Yellow))
        } else if p.stats.is_loaded {
            let col = if p.stats.kd >= 1.0 { Color::LightGreen } else { Color::LightRed };
            Span::styled(format!(" {:.2} ", p.stats.kd), Style::default().fg(col).add_modifier(Modifier::BOLD))
        } else {
            Span::styled(" ... ", Style::default().fg(Color::DarkGray))
        };

        let style = if is_selected || is_hovered {
            Style::default().bg(Color::Rgb(30, 30, 45))
        } else {
            Style::default()
        };

        Row::new(vec![
            Cell::from(party_span),
            Cell::from(Line::from(name_parts)),
            Cell::from(Span::styled(format!(" {} ", agent), Style::default().fg(Color::White))),
            Cell::from(Span::styled(format!(" {} ", rank_name), Style::default().fg(rank_col))),
            Cell::from(kd_span),
        ]).style(style)
    }).collect();

    let widths = [
        Constraint::Length(6),  // #
        Constraint::Length(26), // Игрок
        Constraint::Length(14), // Агент
        Constraint::Length(22), // Ранг
        Constraint::Length(8),  // K/D
    ];

    let table = Table::new(rows, widths)
        .header(header)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_type(BorderType::Plain)
                .style(Style::default().fg(Color::White)),
        );

    f.render_widget(table, centered_area);
}

fn render_bottom_bar(f: &mut Frame, area: Rect, app: &mut App) {
    let btn_restart = "[ 🔄 ПЕРЕЗАПУСК ]";
    let btn_picker = if app.fixed_agent_name.is_empty() { "[ ВЫБРАТЬ АГЕНТА ]" } else { "[ СМЕНИТЬ АГЕНТА ]" };
    let btn_stats = "[ Мои скины и статистика ]";

    let y = area.y + 1;

    // 1. [ ПЕРЕЗАПУСК ] Button
    let r_x = area.x + 2;
    let r_width = btn_restart.chars().count() as u16;
    app.restart_btn_rect = Rect { x: r_x, y, width: r_width, height: 1 };
    let r_hover = is_hovered(app.mouse_x, app.mouse_y, app.restart_btn_rect);

    let r_style = if r_hover {
        Style::default().bg(Color::Red).fg(Color::White).add_modifier(Modifier::BOLD)
    } else {
        Style::default().fg(Color::LightRed).add_modifier(Modifier::BOLD)
    };
    f.render_widget(
        Paragraph::new(btn_restart).style(r_style),
        app.restart_btn_rect,
    );

    // 2. [ ВЫБРАТЬ АГЕНТА ] Button
    let p_x = r_x + r_width + 3;
    let p_width = btn_picker.chars().count() as u16;
    app.pick_btn_rect = Rect { x: p_x, y, width: p_width, height: 1 };
    let p_hover = is_hovered(app.mouse_x, app.mouse_y, app.pick_btn_rect);

    let p_style = if p_hover {
        Style::default().bg(Color::Green).fg(Color::Black).add_modifier(Modifier::BOLD)
    } else {
        Style::default().fg(Color::LightGreen).add_modifier(Modifier::BOLD)
    };
    f.render_widget(
        Paragraph::new(btn_picker).style(p_style),
        app.pick_btn_rect,
    );

    // Fixed agent label if set
    if !app.fixed_agent_name.is_empty() {
        let f_label = format!("Выбран: {} (авто-пик)", app.fixed_agent_name);
        let f_x = p_x + p_width + 2;
        let f_width = f_label.chars().count() as u16;
        f.render_widget(
            Paragraph::new(f_label).style(Style::default().fg(Color::LightGreen)),
            Rect { x: f_x, y, width: f_width, height: 1 },
        );
    }

    // 3. [ Мои скины и статистика ] Button (Right aligned)
    let s_width = btn_stats.chars().count() as u16;
    let s_x = (area.x + area.width).saturating_sub(s_width + 4);
    app.my_stats_btn_rect = Rect { x: s_x, y, width: s_width, height: 1 };
    let s_hover = is_hovered(app.mouse_x, app.mouse_y, app.my_stats_btn_rect);

    let s_style = if s_hover {
        Style::default().bg(Color::Yellow).fg(Color::Black).add_modifier(Modifier::BOLD)
    } else {
        Style::default().fg(Color::White)
    };
    f.render_widget(
        Paragraph::new(btn_stats).style(s_style),
        app.my_stats_btn_rect,
    );
}

fn is_hovered(mx: u16, my: u16, r: Rect) -> bool {
    mx >= r.x && mx < r.x + r.width && my >= r.y && my < r.y + r.height
}
