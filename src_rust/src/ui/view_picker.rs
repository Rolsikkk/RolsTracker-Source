use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Clear, List, ListItem, Paragraph},
    Frame,
};

use super::app::App;
use crate::agents::ALL_AGENTS;

pub fn render_picker(f: &mut Frame, app: &App) {
    let area = centered_rect(60, 70, f.area());
    f.render_widget(Clear, area);

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .margin(1)
        .constraints([
            Constraint::Length(3), // Title / fixed info
            Constraint::Min(10),   // List of agents
            Constraint::Length(3), // Controls info
        ])
        .split(area);

    let fixed_text = if !app.fixed_agent_name.is_empty() {
        format!("Текущий выбор: {} (Зафиксирован)", app.fixed_agent_name)
    } else {
        "Агент не выбран (нажмите Enter для выбора)".to_string()
    };

    let title_block = Paragraph::new(vec![
        Line::from(Span::styled("⚡ МГНОВЕННЫЙ АВТО-ПИК АГЕНТОВ", Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD))),
        Line::from(Span::styled(fixed_text, Style::default().fg(Color::Cyan))),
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

    let items: Vec<ListItem> = available_agents
        .iter()
        .enumerate()
        .map(|(idx, a)| {
            let is_selected = idx == app.selected_agent_idx;
            let cursor = if is_selected { "▶ " } else { "  " };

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

            let style = if is_selected {
                Style::default().bg(Color::Rgb(40, 40, 60))
            } else {
                Style::default()
            };

            ListItem::new(line).style(style)
        })
        .collect();

    let list_block = Block::default()
        .borders(Borders::ALL)
        .title(" Доступные агенты ")
        .style(Style::default().fg(Color::Cyan));
    let list_widget = List::new(items).block(list_block);
    f.render_widget(list_widget, chunks[1]);

    let controls_text = Line::from(vec![
        Span::styled("[Enter] ", Style::default().fg(Color::Green).add_modifier(Modifier::BOLD)),
        Span::raw("Выбрать  "),
        Span::styled("[C] ", Style::default().fg(Color::Red).add_modifier(Modifier::BOLD)),
        Span::raw("Сбросить  "),
        Span::styled("[Esc] ", Style::default().fg(Color::DarkGray).add_modifier(Modifier::BOLD)),
        Span::raw("Закрыть"),
    ]);

    let controls_block = Block::default()
        .borders(Borders::ALL)
        .style(Style::default().fg(Color::DarkGray));
    f.render_widget(Paragraph::new(controls_text).block(controls_block), chunks[2]);

    let modal_block = Block::default()
        .borders(Borders::ALL)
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
