use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, BorderType, Borders, Clear, Paragraph},
    Frame,
};

use super::app::App;
use crate::riot::models::WeaponSkinInfo;
use crate::skins::DEFAULT_WEAPONS;

pub fn render_skins(f: &mut Frame, app: &mut App) {
    let area = centered_rect(88, 88, f.area());
    f.render_widget(Clear, area);

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .margin(1)
        .constraints([
            Constraint::Length(3), // Header / Player Info
            Constraint::Min(12),   // Two-column weapon layout
            Constraint::Length(2), // Bottom close button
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
            Span::styled("🎨 ЭКИПИРОВАННЫЙ АРСЕНАЛ ОРУЖИЯ (КОЛЛЕКЦИЯ)", Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD)),
        ]),
        Line::from(vec![
            Span::raw("Игрок: "),
            Span::styled(&player_name, Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD)),
            Span::raw("  │  Кастомных скинов: "),
            Span::styled(format!("{}/19", custom_count), Style::default().fg(Color::White).add_modifier(Modifier::BOLD)),
            Span::raw("  │  Статус: "),
            if is_booster {
                Span::styled(" [БУСТЕР ⚡] (Менее 3 кастомных скинов) ", Style::default().bg(Color::Rgb(50, 40, 10)).fg(Color::Yellow).add_modifier(Modifier::BOLD))
            } else {
                Span::styled(" [Обычный профиль] ", Style::default().fg(Color::Green))
            },
        ]),
    ];
    f.render_widget(Paragraph::new(header_lines), chunks[0]);

    // Weapons divided into Left (Sidearms, SMGs, Shotguns) and Right (Rifles, Snipers, Heavies, Melee)
    let puuid = selected_player.map(|p| p.puuid.as_str()).unwrap_or("");
    let loadout = app.player_loadouts.get(puuid);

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
        .split(chunks[1]);

    // Left Column: Пистолеты, SMG, Дробовики
    let mut left_lines = Vec::new();
    render_category_block("ПИСТОЛЕТЫ", Color::Cyan, &sidearms, &mut left_lines);
    left_lines.push(Line::raw(""));
    render_category_block("ПИСТОЛЕТЫ-ПУЛЕМЁТЫ", Color::LightMagenta, &smgs, &mut left_lines);
    left_lines.push(Line::raw(""));
    render_category_block("ДРОБОВИКИ", Color::LightRed, &shotguns, &mut left_lines);

    let left_block = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .style(Style::default().fg(Color::DarkGray));
    f.render_widget(Paragraph::new(left_lines).block(left_block), cols[0]);

    // Right Column: Винтовки, Снайперки, Пулеметы, Нож
    let mut right_lines = Vec::new();
    render_category_block("ВИНТОВКИ", Color::LightGreen, &rifles, &mut right_lines);
    right_lines.push(Line::raw(""));
    render_category_block("СНАЙПЕРСКИЕ ВИНТОВКИ", Color::LightBlue, &snipers, &mut right_lines);
    right_lines.push(Line::raw(""));
    render_category_block("ПУЛЕМЕТЫ", Color::Yellow, &heavies, &mut right_lines);
    right_lines.push(Line::raw(""));
    render_category_block("ХОЛОДНОЕ ОРУЖИЕ", Color::Rgb(255, 215, 0), &melee, &mut right_lines);

    let right_block = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .style(Style::default().fg(Color::DarkGray));
    f.render_widget(Paragraph::new(right_lines).block(right_block), cols[1]);

    // Close button hitbox
    app.modal_close_btn_rect = Rect {
        x: chunks[2].x + 1,
        y: chunks[2].y,
        width: 22,
        height: 1,
    };
    let close_hover = app.mouse_y == chunks[2].y && app.mouse_x >= chunks[2].x && app.mouse_x < chunks[2].x + 24;

    let close_text = Line::from(vec![
        Span::styled(
            " [ Закрыть (Esc) ] ",
            if close_hover {
                Style::default().bg(Color::DarkGray).fg(Color::White).add_modifier(Modifier::BOLD)
            } else {
                Style::default().fg(Color::DarkGray)
            },
        ),
    ]);
    f.render_widget(Paragraph::new(close_text), chunks[2]);

    let border_block = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Double)
        .style(Style::default().fg(Color::Cyan));
    f.render_widget(border_block, area);
}

fn render_category_block(
    cat_title: &str,
    cat_color: Color,
    weapons: &[WeaponSkinInfo],
    lines: &mut Vec<Line>,
) {
    lines.push(Line::from(vec![
        Span::styled(format!("── {} ──", cat_title), Style::default().fg(cat_color).add_modifier(Modifier::BOLD)),
    ]));

    for w in weapons {
        let star = if w.is_custom { "★ " } else { "  " };
        let star_style = if w.is_custom {
            Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD)
        } else {
            Style::default().fg(Color::DarkGray)
        };

        let mut row_spans = vec![
            Span::styled(star, star_style),
            Span::styled(format!("{:<9}", w.weapon_name), Style::default().fg(Color::White).add_modifier(Modifier::BOLD)),
            Span::raw(" "),
            Span::styled(
                w.skin_name.clone(),
                if w.is_custom {
                    Style::default().fg(Color::LightGreen)
                } else {
                    Style::default().fg(Color::DarkGray)
                },
            ),
        ];

        if !w.chroma_name.is_empty() && w.chroma_name != w.skin_name && w.chroma_name != "Базовая" {
            row_spans.push(Span::raw(" "));
            row_spans.push(Span::styled(
                format!("[{}]", w.chroma_name),
                Style::default().bg(Color::Rgb(25, 30, 45)).fg(Color::LightCyan),
            ));
        }

        lines.push(Line::from(row_spans));
    }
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
