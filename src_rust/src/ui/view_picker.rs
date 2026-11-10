use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, BorderType, Borders, Clear, List, ListItem, Paragraph},
    Frame,
};

use super::app::App;
use crate::agents::ALL_AGENTS;

pub fn render_picker(f: &mut Frame, app: &mut App) {
    let area = centered_rect(58, 65, f.area());
    f.render_widget(Clear, area);

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .margin(1)
        .constraints([
            Constraint::Length(2), // Title
            Constraint::Min(8),    // List of agents
            Constraint::Length(2), // Close button
        ])
        .split(area);

    let title_block = Paragraph::new(vec![
        Line::from(Span::styled("⚡ ВЫБОР АГЕНТА ДЛЯ АВТО-ПИКА", Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD))),
    ]).block(Block::default().borders(Borders::NONE));
    f.render_widget(title_block, chunks[0]);

    // Filter agents by owned
    let available_agents: Vec<_> = ALL_AGENTS
        .iter()
        .filter(|a| {
            if app.owned_agents.is_empty() {
                true
            } else {
                app.owned_agents.contains(&a.uuid.to_lowercase())
            }
        })
        .collect();

    app.agent_item_rects.clear();
    let list_y = chunks[1].y + 1;

    let items: Vec<ListItem> = available_agents
        .iter()
        .enumerate()
        .map(|(idx, a)| {
            let is_selected = idx == app.selected_agent_idx;
            let cursor = if is_selected { "▶ " } else { "  " };

            // Save hitbox for mouse click
            let item_y = list_y + idx as u16;
            app.agent_item_rects.push((
                Rect {
                    x: chunks[1].x,
                    y: item_y,
                    width: chunks[1].width,
                    height: 1,
                },
                idx,
            ));

            let is_hovered = app.mouse_y == item_y && app.mouse_x >= chunks[1].x && app.mouse_x < chunks[1].x + chunks[1].width;

            let role_col = match a.role {
                "Дуэлянт" => Color::LightRed,
                "Зачинщик" => Color::LightYellow,
                "Специалист" => Color::LightCyan,
                _ => Color::LightGreen,
            };

            let line = Line::from(vec![
                Span::styled(cursor, Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD)),
                Span::styled(format!("{:<14}", a.name), Style::default().fg(Color::White).add_modifier(if is_selected { Modifier::BOLD } else { Modifier::empty() })),
                Span::styled(format!("[{}]", a.role), Style::default().fg(role_col)),
            ]);

            let style = if is_selected || is_hovered {
                Style::default().bg(Color::Rgb(35, 45, 65)).add_modifier(Modifier::BOLD)
            } else {
                Style::default()
            };

            ListItem::new(line).style(style)
        })
        .collect();

    let list_block = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .title(" Доступные агенты ")
        .style(Style::default().fg(Color::Cyan));
    let list_widget = List::new(items).block(list_block);
    f.render_widget(list_widget, chunks[1]);

    // Close button
    app.modal_close_btn_rect = Rect {
        x: chunks[2].x + 1,
        y: chunks[2].y,
        width: 18,
        height: 1,
    };
    let close_hover = app.mouse_y == chunks[2].y && app.mouse_x >= chunks[2].x && app.mouse_x < chunks[2].x + 20;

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

    let modal_block = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Double)
        .style(Style::default().fg(Color::Yellow));
    f.render_widget(modal_block, area);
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
