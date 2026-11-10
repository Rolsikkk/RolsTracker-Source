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
        3 => (format!("Железо 1 ({} RR)", rr), Color::Rgb(128, 128, 128)),
        4 => (format!("Железо 2 ({} RR)", rr), Color::Rgb(128, 128, 128)),
        5 => (format!("Железо 3 ({} RR)", rr), Color::Rgb(128, 128, 128)),
        6 => (format!("Бронза 1 ({} RR)", rr), Color::Rgb(165, 113, 78)),
        7 => (format!("Бронза 2 ({} RR)", rr), Color::Rgb(165, 113, 78)),
        8 => (format!("Бронза 3 ({} RR)", rr), Color::Rgb(165, 113, 78)),
        9 => (format!("Серебро 1 ({} RR)", rr), Color::Rgb(200, 200, 200)),
        10 => (format!("Серебро 2 ({} RR)", rr), Color::Rgb(200, 200, 200)),
        11 => (format!("Серебро 3 ({} RR)", rr), Color::Rgb(200, 200, 200)),
        12 => (format!("Золото 1 ({} RR)", rr), Color::Rgb(230, 200, 60)),
        13 => (format!("Золото 2 ({} RR)", rr), Color::Rgb(230, 200, 60)),
        14 => (format!("Золото 3 ({} RR)", rr), Color::Rgb(230, 200, 60)),
        15 => (format!("Платина 1 ({} RR)", rr), Color::Rgb(50, 180, 220)),
        16 => (format!("Платина 2 ({} RR)", rr), Color::Rgb(50, 180, 220)),
        17 => (format!("Платина 3 ({} RR)", rr), Color::Rgb(50, 180, 220)),
        18 => (format!("Алмаз 1 ({} RR)", rr), Color::Rgb(210, 100, 230)),
        19 => (format!("Алмаз 2 ({} RR)", rr), Color::Rgb(210, 100, 230)),
        20 => (format!("Алмаз 3 ({} RR)", rr), Color::Rgb(210, 100, 230)),
        21 => (format!("Расцвет 1 ({} RR)", rr), Color::Rgb(80, 220, 130)),
        22 => (format!("Расцвет 2 ({} RR)", rr), Color::Rgb(80, 220, 130)),
        23 => (format!("Расцвет 3 ({} RR)", rr), Color::Rgb(80, 220, 130)),
        24 => (format!("Бессмертный 1 ({} RR)", rr), Color::Rgb(230, 50, 70)),
        25 => (format!("Бессмертный 2 ({} RR)", rr), Color::Rgb(230, 50, 70)),
        26 => (format!("Бессмертный 3 ({} RR)", rr), Color::Rgb(230, 50, 70)),
        27 => (format!("Радиант ({} RR)", rr), Color::Rgb(255, 255, 140)),
        _ => ("Калибровка".to_string(), Color::DarkGray),
    }
}

pub fn render_main(f: &mut Frame, app: &App) {
    if app.match_state.phase == "none" || app.match_state.players.is_empty() {
        render_waiting_screen(f, app);
    } else {
        render_match_screen(f, app);
    }
}

// 1. AESTHETIC WAITING SCREEN (Matching C++ FTXUI)
fn render_waiting_screen(f: &mut Frame, app: &App) {
    let spinner_frames = ["  -  ", " \\   ", "  |  ", "  /  "];
    let spinner = spinner_frames[(app.frame_count / 3) % spinner_frames.len()];

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(2), // Top margin
            Constraint::Length(1), // Title
            Constraint::Length(1), // Separator
            Constraint::Length(3), // Spinner
            Constraint::Length(2), // Status text
            Constraint::Length(3), // Fixed agent badge / Auto-pick
            Constraint::Min(2),    // Spacer
            Constraint::Length(3), // Action buttons
            Constraint::Length(1), // Bottom margin
        ])
        .split(f.area());

    // Title
    let title_line = Line::from(vec![
        Span::styled(" ROLSTRACKER ", Style::default().fg(Color::White).add_modifier(Modifier::BOLD)),
        Span::styled("(v3.6.1) ", Style::default().fg(Color::DarkGray)),
        Span::styled("• [Rust Edition]", Style::default().fg(Color::Cyan)),
    ]);
    f.render_widget(Paragraph::new(title_line).alignment(Alignment::Center), chunks[1]);

    // Separator line
    let sep = Paragraph::new("─────────────────────────────────────────────────────────────────────────────")
        .style(Style::default().fg(Color::Rgb(50, 50, 60)))
        .alignment(Alignment::Center);
    f.render_widget(sep, chunks[2]);

    // Spinner
    let spinner_p = Paragraph::new(spinner)
        .style(Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD))
        .alignment(Alignment::Center);
    f.render_widget(spinner_p, chunks[3]);

    // Waiting status message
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
    f.render_widget(Paragraph::new(status_line).alignment(Alignment::Center), chunks[4]);

    // Auto-pick agent badge
    let auto_pick_line = if !app.fixed_agent_name.is_empty() {
        Line::from(vec![
            Span::raw("Выбран: "),
            Span::styled(
                format!(" {} ", app.fixed_agent_name),
                Style::default().bg(Color::Rgb(20, 60, 30)).fg(Color::LightGreen).add_modifier(Modifier::BOLD),
            ),
            Span::styled(" (авто-пик 4-6с)", Style::default().fg(Color::LightGreen)),
        ])
    } else {
        Line::from(Span::styled(
            "Нажмите [P] чтобы выбрать агента для авто-пика",
            Style::default().fg(Color::DarkGray),
        ))
    };
    f.render_widget(Paragraph::new(auto_pick_line).alignment(Alignment::Center), chunks[5]);

    // Action buttons bar
    let buttons_line = Line::from(vec![
        Span::styled(" [P] ", Style::default().bg(Color::Rgb(20, 80, 40)).fg(Color::White).add_modifier(Modifier::BOLD)),
        Span::raw(" ВЫБРАТЬ АГЕНТА   "),
        Span::styled(" [S] ", Style::default().bg(Color::Rgb(30, 60, 100)).fg(Color::White).add_modifier(Modifier::BOLD)),
        Span::raw(" МОЯ СТАТИСТИКА   "),
        Span::styled(" [Q] ", Style::default().bg(Color::Rgb(100, 30, 30)).fg(Color::White).add_modifier(Modifier::BOLD)),
        Span::raw(" ВЫХОД "),
    ]);
    f.render_widget(Paragraph::new(buttons_line).alignment(Alignment::Center), chunks[7]);
}

// 2. LIVE MATCH SCREEN (Matching C++ FTXUI Layout)
fn render_match_screen(f: &mut Frame, app: &App) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .margin(1)
        .constraints([
            Constraint::Length(2), // Header bar
            Constraint::Length(2), // Map / Pre-Game banner (if pregame)
            Constraint::Min(10),   // Team tables
            Constraint::Length(2), // Footer shortcuts
        ])
        .split(f.area());

    // Top Header
    let display_map_name = app.agent_db.get_map_name(&app.match_state.map_id);
    let phase_str = if app.match_state.phase == "coregame" {
        (" В ИГРЕ (Core Game) ", Color::Green)
    } else {
        (" ВЫБОР АГЕНТА (Agent Select) ", Color::Yellow)
    };

    let header_line = Line::from(vec![
        Span::styled(" ROLSTRACKER ", Style::default().fg(Color::White).add_modifier(Modifier::BOLD)),
        Span::styled("(v3.6.1) ", Style::default().fg(Color::DarkGray)),
        Span::raw("│ Режим: "),
        Span::styled(phase_str.0, Style::default().fg(phase_str.1).add_modifier(Modifier::BOLD)),
        Span::raw(" │ Карта: "),
        Span::styled(format!(" {} ", display_map_name), Style::default().fg(Color::Rgb(255, 230, 100)).add_modifier(Modifier::BOLD)),
        Span::raw(" │ Сервер: "),
        Span::styled(" EU ", Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD)),
    ]);
    f.render_widget(Paragraph::new(header_line), chunks[0]);

    // Map banner for pregame
    if app.match_state.phase == "pregame" && !display_map_name.is_empty() {
        let banner = Line::from(vec![
            Span::styled(" ВЫБРАНА КАРТА: ", Style::default().bg(Color::Yellow).fg(Color::Black).add_modifier(Modifier::BOLD)),
            Span::styled(format!(" {} ", display_map_name), Style::default().bg(Color::Rgb(50, 50, 75)).fg(Color::White).add_modifier(Modifier::BOLD)),
            Span::styled(" [ВЫБОР АГЕНТОВ] ", Style::default().fg(Color::LightGreen).add_modifier(Modifier::BOLD)),
        ]);
        f.render_widget(Paragraph::new(banner).alignment(Alignment::Center), chunks[1]);
    }

    // Split teams
    let mut team_red = Vec::new();
    let mut team_blue = Vec::new();

    for (idx, p) in app.match_state.players.iter().enumerate() {
        if p.team_id == "Red" || p.team_id == "Defender" {
            team_red.push((idx, p));
        } else {
            team_blue.push((idx, p));
        }
    }

    let teams_area = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Percentage(50), Constraint::Percentage(50)])
        .split(chunks[2]);

    render_c_style_team_table(f, teams_area[0], " [Команда 1 / ВРАГИ (RED)]", &team_red, app, Color::LightRed);
    render_c_style_team_table(f, teams_area[1], " [Команда 2 / ВАШИ (BLUE)]", &team_blue, app, Color::LightBlue);

    // Footer
    let footer_line = if app.dodge_confirm {
        Line::from(vec![
            Span::styled(" ВЫ ДЕЙСТВИТЕЛЬНО ХОТИТЕ ВЫЙТИ ИЗ МАТЧА? ", Style::default().bg(Color::Red).fg(Color::White).add_modifier(Modifier::BOLD)),
            Span::raw("   "),
            Span::styled(" [Y] Да, Додж ", Style::default().bg(Color::Red).fg(Color::White).add_modifier(Modifier::BOLD)),
            Span::raw("   "),
            Span::styled(" [N] Отмена ", Style::default().bg(Color::DarkGray).fg(Color::White)),
        ])
    } else {
        Line::from(vec![
            Span::styled(" [P] ", Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD)),
            Span::raw("Авто-пик    "),
            Span::styled(" [S] ", Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD)),
            Span::raw("Скины игрока    "),
            Span::styled(" [D] ", Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD)),
            Span::raw("Додж матча    "),
            Span::styled(" [↑ / ↓] ", Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD)),
            Span::raw("Выбор игрока    "),
            Span::styled(" [Q] ", Style::default().fg(Color::Red).add_modifier(Modifier::BOLD)),
            Span::raw("Выход"),
        ])
    };
    f.render_widget(Paragraph::new(footer_line), chunks[3]);
}

fn render_c_style_team_table(
    f: &mut Frame,
    area: Rect,
    title: &str,
    players: &[(usize, &PlayerInfo)],
    app: &App,
    title_color: Color,
) {
    let header_cells = [" # ", " Игрок ", " Агент ", " Ранг ", " K/D "]
        .iter()
        .map(|h| Cell::from(*h).style(Style::default().fg(Color::White).add_modifier(Modifier::BOLD)));
    let header = Row::new(header_cells).height(1).bottom_margin(0);

    let rows: Vec<Row> = players.iter().map(|(global_idx, p)| {
        let is_selected = *global_idx == app.selected_player_idx;

        // 1. Party badge
        let party_span = if !p.detected_party_label.is_empty() {
            Span::styled(format!(" {} ", p.detected_party_label), Style::default().fg(Color::Rgb(100, 220, 255)).add_modifier(Modifier::BOLD))
        } else {
            Span::styled(" - ", Style::default().fg(Color::DarkGray))
        };

        // 2. Player name with collection badges
        let mut name_parts = Vec::new();
        if is_selected {
            name_parts.push(Span::styled("▶ ", Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD)));
        }

        let base_name = if !p.game_name.is_empty() {
            let full = format!("{}#{}", p.game_name, p.tag_line);
            if full.chars().count() > 15 {
                let s: String = full.chars().take(13).collect();
                format!("{}..", s)
            } else {
                full
            }
        } else if p.incognito {
            "Стример (Скрыт)".to_string()
        } else {
            "Игрок".to_string()
        };

        name_parts.push(Span::styled(
            format!(" {} ", base_name),
            Style::default().fg(if is_selected { Color::Yellow } else { Color::White }).add_modifier(if is_selected { Modifier::BOLD } else { Modifier::empty() }),
        ));

        // Badges matching C++
        if p.has_neo_frontier {
            name_parts.push(Span::styled(
                " [ФРОНТИР]",
                Style::default().bg(Color::Rgb(50, 35, 10)).fg(Color::Yellow).add_modifier(Modifier::BOLD),
            ));
        }
        if p.has_kuronami {
            name_parts.push(Span::styled(
                " [КУРОНАМИ]",
                Style::default().bg(Color::Rgb(10, 30, 45)).fg(Color::Cyan).add_modifier(Modifier::BOLD),
            ));
        }
        if p.has_nocturnum {
            name_parts.push(Span::styled(
                " [НОКТЮРНУМ]",
                Style::default().bg(Color::Rgb(45, 10, 35)).fg(Color::LightMagenta).add_modifier(Modifier::BOLD),
            ));
        }
        if p.has_primordium {
            name_parts.push(Span::styled(
                " [ПРИМОРДИУМ]",
                Style::default().bg(Color::Rgb(55, 15, 10)).fg(Color::LightRed).add_modifier(Modifier::BOLD),
            ));
        }
        if p.is_booster && p.skins_loaded {
            name_parts.push(Span::styled(
                " [БУСТЕР ⚡]",
                Style::default().bg(Color::Rgb(50, 40, 10)).fg(Color::Yellow).add_modifier(Modifier::BOLD),
            ));
        }

        // 3. Agent name
        let mut agent = app.agent_db.get_agent_name(&p.character_id);
        if agent.chars().count() > 9 {
            let s: String = agent.chars().take(7).collect();
            agent = format!("{}..", s);
        }

        // 4. Rank
        let (rank_name, rank_col) = format_rank(p.rank_tier, p.rank_rr);
        let rank_display = if rank_name.chars().count() > 16 {
            let s: String = rank_name.chars().take(14).collect();
            format!("{}..", s)
        } else {
            rank_name
        };

        // 5. K/D
        let kd_span = if p.stats.is_private {
            Span::styled(" Закрыт ", Style::default().fg(Color::Yellow))
        } else if p.stats.is_loaded {
            let col = if p.stats.kd >= 1.0 { Color::LightGreen } else { Color::LightRed };
            Span::styled(format!(" {:.2} ", p.stats.kd), Style::default().fg(col).add_modifier(Modifier::BOLD))
        } else {
            Span::styled(" ... ", Style::default().fg(Color::DarkGray))
        };

        let row_style = if is_selected {
            Style::default().bg(Color::Rgb(25, 25, 35))
        } else {
            Style::default()
        };

        Row::new(vec![
            Cell::from(party_span),
            Cell::from(Line::from(name_parts)),
            Cell::from(Span::styled(format!(" {} ", agent), Style::default().fg(Color::White))),
            Cell::from(Span::styled(format!(" {} ", rank_display), Style::default().fg(rank_col))),
            Cell::from(kd_span),
        ]).style(row_style)
    }).collect();

    let widths = [
        Constraint::Length(12), // # (Party)
        Constraint::Min(32),    // Игрок + бейджи
        Constraint::Length(14), // Агент
        Constraint::Length(22), // Ранг
        Constraint::Length(10), // K/D
    ];

    let block = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .title(Span::styled(title, Style::default().fg(title_color).add_modifier(Modifier::BOLD)));

    let table = Table::new(rows, widths).header(header).block(block);
    f.render_widget(table, area);
}
