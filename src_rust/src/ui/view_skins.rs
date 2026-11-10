use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, BorderType, Borders, Cell, Clear, Paragraph, Row, Table},
    Frame,
};

use super::app::App;
use crate::skins::DEFAULT_WEAPONS;

pub fn render_skins(f: &mut Frame, app: &mut App) {
    let area = centered_rect(80, 85, f.area());
    f.render_widget(Clear, area);

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .margin(1)
        .constraints([
            Constraint::Length(4), // Header / Player Info
            Constraint::Min(10),   // Weapons Table
            Constraint::Length(2), // Close Button
        ])
        .split(area);

    let selected_player = app.match_state.players.get(app.selected_player_idx);
    let player_name = selected_player
        .map(|p| {
            if !p.game_name.is_empty() {
                format!("{}#{}", p.game_name, p.tag_line)
            } else {
                "Игрок".to_string()
            }
        })
        .unwrap_or_else(|| "Не выбран".to_string());

    let (custom_count, is_booster) = selected_player
        .map(|p| (p.custom_skin_count, p.is_booster))
        .unwrap_or((0, false));

    let header_lines = vec![
        Line::from(vec![
            Span::styled("🎨 ЭКИПИРОВАННЫЙ АРСЕНАЛ ОРУЖИЯ (СКИcluster)", Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD)),
        ]),
        Line::from(vec![
            Span::raw("Игрок: "),
            Span::styled(&player_name, Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD)),
            Span::raw("  |  Кастомных скинов: "),
            Span::styled(format!("{}/19", custom_count), Style::default().fg(Color::White).add_modifier(Modifier::BOLD)),
            Span::raw("  |  Статус: "),
            if is_booster {
                Span::styled(" [БУСТЕР ⚡] (Менее 3 кастомных скинов)", Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD))
            } else {
                Span::styled(" [Обычный профиль] ", Style::default().fg(Color::Green))
            },
        ]),
    ];
    f.render_widget(Paragraph::new(header_lines), chunks[0]);

    // Table of 19 weapons
    let puuid = selected_player.map(|p| p.puuid.as_str()).unwrap_or("");
    let loadout = app.player_loadouts.get(puuid);

    let header_cells = ["Категория", "Оружие", "Скин", "Расцветка (Хрома)", "Статус"]
        .iter()
        .map(|h| Cell::from(*h).style(Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD)));
    let header = Row::new(header_cells).height(1).bottom_margin(1);

    let rows: Vec<Row> = DEFAULT_WEAPONS.iter().map(|dw| {
        let (skin_name, chroma_name, is_custom) = if let Some(l) = loadout {
            if let Some(w) = l.weapons.get(dw.uuid) {
                (w.skin_name.clone(), w.chroma_name.clone(), w.is_custom)
            } else {
                ("Стандарт".to_string(), String::new(), false)
            }
        } else {
            ("Стандарт".to_string(), String::new(), false)
        };

        let skin_col = if is_custom { Color::LightGreen } else { Color::DarkGray };
        let status_span = if is_custom {
            Span::styled("★ Кастом", Style::default().fg(Color::Yellow))
        } else {
            Span::styled("Стандарт", Style::default().fg(Color::DarkGray))
        };

        Row::new(vec![
            Cell::from(Span::styled(dw.category, Style::default().fg(Color::Cyan))),
            Cell::from(Span::styled(dw.name, Style::default().fg(Color::White).add_modifier(Modifier::BOLD))),
            Cell::from(Span::styled(skin_name, Style::default().fg(skin_col))),
            Cell::from(Span::styled(chroma_name, Style::default().fg(Color::LightCyan))),
            Cell::from(status_span),
        ])
    }).collect();

    let widths = [
        Constraint::Length(22),
        Constraint::Length(14),
        Constraint::Min(24),
        Constraint::Length(20),
        Constraint::Length(12),
    ];

    let table = Table::new(rows, widths)
        .header(header)
        .block(Block::default().borders(Borders::ALL).border_type(BorderType::Rounded).title(" 19 видов оружия "));
    f.render_widget(table, chunks[1]);

    // Close button
    app.modal_close_btn_rect = Rect {
        x: chunks[2].x + 1,
        y: chunks[2].y,
        width: 18,
        height: 1,
    };
    let close_hover = app.mouse_y == chunks[2].y && app.mouse_x >= chunks[2].x && app.mouse_x < chunks[2].x + 20;

    let footer_text = Line::from(vec![
        Span::styled(
            " [ Закрыть (Esc) ] ",
            if close_hover {
                Style::default().bg(Color::DarkGray).fg(Color::White).add_modifier(Modifier::BOLD)
            } else {
                Style::default().fg(Color::DarkGray)
            },
        ),
    ]);
    f.render_widget(Paragraph::new(footer_text), chunks[2]);

    let border_block = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Double)
        .style(Style::default().fg(Color::Cyan));
    f.render_widget(border_block, area);
}

fn centered_rect(percent_x: u16, percent_y: u16, r: Rect) -> Rect {
    let popup_layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Percentage((100 - percent_y) / 2),
            Constraint::Percentage(percent_y),
            Constraint::Percentage((100 - percent_y) / 2),
        ])
        .split(r);

    Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage((100 - percent_x) / 2),
            Constraint::Percentage(percent_x),
            Constraint::Percentage((100 - percent_x) / 2),
        ])
        .split(popup_layout[1])[1]
}
