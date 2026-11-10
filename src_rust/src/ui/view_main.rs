use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Cell, Paragraph, Row, Table},
    Frame,
};

use super::app::App;
use crate::riot::models::PlayerInfo;

pub fn format_rank(tier: i32, rr: i32) -> (String, Color) {
    match tier {
        0 => ("Без ранга".to_string(), Color::DarkGray),
        3 => (format!("Железо 1 ({} RR)", rr), Color::DarkGray),
        4 => (format!("Железо 2 ({} RR)", rr), Color::DarkGray),
        5 => (format!("Железо 3 ({} RR)", rr), Color::DarkGray),
        6 => (format!("Бронза 1 ({} RR)", rr), Color::Rgb(165, 113, 78)),
        7 => (format!("Бронза 2 ({} RR)", rr), Color::Rgb(165, 113, 78)),
        8 => (format!("Бронза 3 ({} RR)", rr), Color::Rgb(165, 113, 78)),
        9 => (format!("Серебро 1 ({} RR)", rr), Color::Gray),
        10 => (format!("Серебро 2 ({} RR)", rr), Color::Gray),
        11 => (format!("Серебро 3 ({} RR)", rr), Color::Gray),
        12 => (format!("Золото 1 ({} RR)", rr), Color::Yellow),
        13 => (format!("Золото 2 ({} RR)", rr), Color::Yellow),
        14 => (format!("Золото 3 ({} RR)", rr), Color::Yellow),
        15 => (format!("Платина 1 ({} RR)", rr), Color::Cyan),
        16 => (format!("Платина 2 ({} RR)", rr), Color::Cyan),
        17 => (format!("Платина 3 ({} RR)", rr), Color::Cyan),
        18 => (format!("Алмаз 1 ({} RR)", rr), Color::Magenta),
        19 => (format!("Алмаз 2 ({} RR)", rr), Color::Magenta),
        20 => (format!("Алмаз 3 ({} RR)", rr), Color::Magenta),
        21 => (format!("Расцвет 1 ({} RR)", rr), Color::Green),
        22 => (format!("Расцвет 2 ({} RR)", rr), Color::Green),
        23 => (format!("Расцвет 3 ({} RR)", rr), Color::Green),
        24 => (format!("Бессмертный 1 ({} RR)", rr), Color::Red),
        25 => (format!("Бессмертный 2 ({} RR)", rr), Color::Red),
        26 => (format!("Бессмертный 3 ({} RR)", rr), Color::Red),
        27 => (format!("Радиант ({} RR)", rr), Color::LightYellow),
        _ => ("В калибровке".to_string(), Color::DarkGray),
    }
}

pub fn render_main(f: &mut Frame, app: &App) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .margin(1)
        .constraints([
            Constraint::Length(3), // Header
            Constraint::Min(10),   // Players Tables
            Constraint::Length(3), // Footer / Shortcuts
        ])
        .split(f.area());

    // 1. Header
    let phase_str = match app.match_state.phase.as_str() {
        "coregame" => (" В МАТЧЕ ", Color::Green),
        "pregame" => (" ВЫБОР АГЕНТОВ ", Color::Yellow),
        _ => (" ГЛАВНОЕ МЕНЮ ", Color::DarkGray),
    };

    let map_name = app.agent_db.get_map_name(&app.match_state.map_id);

    let header_line = Line::from(vec![
        Span::styled("🎯 ROLSTRACKER v3.6.1 ", Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD)),
        Span::raw("[Rust Edition]  |  Статус: "),
        Span::styled(phase_str.0, Style::default().bg(phase_str.1).fg(Color::Black).add_modifier(Modifier::BOLD)),
        Span::raw("  |  Карта: "),
        Span::styled(format!(" {} ", map_name), Style::default().fg(Color::LightMagenta).add_modifier(Modifier::BOLD)),
        Span::raw("  |  "),
        Span::styled(&app.status_message, Style::default().fg(Color::DarkGray)),
    ]);

    let header_block = Block::default()
        .borders(Borders::ALL)
        .style(Style::default().fg(Color::Cyan));
    let header_widget = Paragraph::new(header_line).block(header_block);
    f.render_widget(header_widget, chunks[0]);

    // 2. Teams layout
    let teams_chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Percentage(50), Constraint::Percentage(50)])
        .split(chunks[1]);

    let mut team_blue = Vec::new();
    let mut team_red = Vec::new();

    for (idx, p) in app.match_state.players.iter().enumerate() {
        if p.team_id == "Red" || p.team_id == "Defender" {
            team_red.push((idx, p));
        } else {
            team_blue.push((idx, p));
        }
    }

    render_team_table(f, teams_chunks[0], "СОЮЗНИКИ (BLUE TEAM)", &team_blue, app, Color::Blue);
    render_team_table(f, teams_chunks[1], "ВРАГИ (RED TEAM)", &team_red, app, Color::Red);

    // 3. Footer
    let footer_text = if app.dodge_confirm {
        Line::from(vec![
            Span::styled("ВЫ ДЕЙСТВИТЕЛЬНО ХОТИТЕ ВЫЙТИ ИЗ МАТЧА? ", Style::default().fg(Color::Red).add_modifier(Modifier::BOLD)),
            Span::styled("[Y] Да, Додж   ", Style::default().bg(Color::Red).fg(Color::White).add_modifier(Modifier::BOLD)),
            Span::styled("[N] Отмена", Style::default().bg(Color::DarkGray).fg(Color::White)),
        ])
    } else {
        Line::from(vec![
            Span::styled(" [P] ", Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD)),
            Span::raw("Авто-пик  "),
            Span::styled(" [S] ", Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD)),
            Span::raw("Скины игрока  "),
            Span::styled(" [D] ", Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD)),
            Span::raw("Додж матча  "),
            Span::styled(" [↑/↓] ", Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD)),
            Span::raw("Выбор игрока  "),
            Span::styled(" [Q] ", Style::default().fg(Color::Red).add_modifier(Modifier::BOLD)),
            Span::raw("Выход"),
        ])
    };

    let footer_block = Block::default()
        .borders(Borders::ALL)
        .style(Style::default().fg(Color::DarkGray));
    let footer_widget = Paragraph::new(footer_text).block(footer_block);
    f.render_widget(footer_widget, chunks[2]);
}

fn render_team_table(
    f: &mut Frame,
    area: Rect,
    title: &str,
    players: &[(usize, &PlayerInfo)],
    app: &App,
    team_color: Color,
) {
    let header_cells = ["", "Агент", "Игрок", "Пати", "Ранг", "K/D", "HS%", "Win%", "Инфо"]
        .iter()
        .map(|h| Cell::from(*h).style(Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD)));
    let header = Row::new(header_cells).height(1).bottom_margin(1);

    let rows = players.iter().map(|(global_idx, p)| {
        let is_selected = *global_idx == app.selected_player_idx;
        let selector = if is_selected { "▶" } else { " " };

        let agent_name = app.agent_db.get_agent_name(&p.character_id);
        let player_name = if !p.game_name.is_empty() {
            format!("{}#{}", p.game_name, p.tag_line)
        } else if p.incognito {
            "Стример (Скрыт)".to_string()
        } else {
            "Игрок".to_string()
        };

        let party_badge = if !p.detected_party_label.is_empty() {
            p.detected_party_label.clone()
        } else {
            "Соло".to_string()
        };

        let (rank_name, rank_col) = format_rank(p.rank_tier, p.rank_rr);

        let kd_text = if p.stats.is_private {
            Span::styled("Закрыт", Style::default().fg(Color::DarkGray))
        } else if p.stats.is_loaded {
            let col = if p.stats.kd >= 1.0 { Color::Green } else { Color::Red };
            Span::styled(format!("{:.2}", p.stats.kd), Style::default().fg(col).add_modifier(Modifier::BOLD))
        } else {
            Span::raw("-")
        };

        let hs_text = if p.stats.is_loaded && !p.stats.is_private {
            format!("{:.1}%", p.stats.hs_percent)
        } else {
            "-".to_string()
        };

        let win_text = if p.stats.is_loaded && !p.stats.is_private {
            format!("{:.0}%", p.stats.win_rate)
        } else {
            "-".to_string()
        };

        let mut badges = Vec::new();
        if p.is_booster && p.skins_loaded {
            badges.push(Span::styled("[БУСТЕР ⚡] ", Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD)));
        }
        if p.has_neo_frontier {
            badges.push(Span::styled(format!("[NEO FRONTIER 🤠 {}] ", p.neo_frontier_weapon), Style::default().fg(Color::Cyan)));
        }
        if p.has_kuronami {
            badges.push(Span::styled(format!("[КУРОНАМИ ⚔ {}] ", p.kuronami_weapon), Style::default().fg(Color::LightBlue)));
        }
        if p.has_nocturnum {
            badges.push(Span::styled(format!("[НОКТУРНУМ 🗡 {}] ", p.nocturnum_weapon), Style::default().fg(Color::LightMagenta)));
        }
        if p.has_primordium {
            badges.push(Span::styled(format!("[ПЕРВОНАЧАЛО 🔥 {}] ", p.primordium_weapon), Style::default().fg(Color::LightRed)));
        }

        let row_style = if is_selected {
            Style::default().bg(Color::Rgb(30, 30, 45)).add_modifier(Modifier::BOLD)
        } else {
            Style::default()
        };

        Row::new(vec![
            Cell::from(Span::styled(selector, Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD))),
            Cell::from(Span::styled(agent_name, Style::default().fg(Color::White))),
            Cell::from(Span::styled(player_name, Style::default().fg(if is_selected { Color::Yellow } else { Color::White }))),
            Cell::from(Span::styled(party_badge, Style::default().fg(Color::LightCyan))),
            Cell::from(Span::styled(rank_name, Style::default().fg(rank_col))),
            Cell::from(kd_text),
            Cell::from(hs_text),
            Cell::from(win_text),
            Cell::from(Line::from(badges)),
        ]).style(row_style)
    });

    let widths = [
        Constraint::Length(2),
        Constraint::Length(14),
        Constraint::Length(22),
        Constraint::Length(12),
        Constraint::Length(20),
        Constraint::Length(8),
        Constraint::Length(8),
        Constraint::Length(8),
        Constraint::Min(20),
    ];

    let table = Table::new(rows, widths)
        .header(header)
        .block(Block::default().borders(Borders::ALL).title(title).style(Style::default().fg(team_color)));

    f.render_widget(table, area);
}
