use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, BorderType, Borders, Clear, Paragraph},
    Frame,
};

use super::app::App;
use crate::agents::{AgentMeta, ALL_AGENTS};

pub fn render_picker(f: &mut Frame, app: &mut App) {
    let area = centered_rect(90, 80, f.area());
    f.render_widget(Clear, area);

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .margin(1)
        .constraints([
            Constraint::Length(2), // Title
            Constraint::Min(12),   // 4 Columns by Role
            Constraint::Length(2), // Bottom bar
        ])
        .split(area);

    let title_line = Line::from(vec![
        Span::styled("⚡ МГНОВЕННЫЙ АВТО-ПИК АГЕНТОВ", Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD)),
        Span::raw(" │ "),
        if !app.fixed_agent_name.is_empty() {
            Span::styled(format!("Выбран: {} (авто-пик активен)", app.fixed_agent_name), Style::default().fg(Color::LightGreen).add_modifier(Modifier::BOLD))
        } else {
            Span::styled("Кликните на агента для выбора", Style::default().fg(Color::Gray))
        },
    ]);
    f.render_widget(Paragraph::new(title_line), chunks[0]);

    // 4 Columns: Дуэлянты, Зачинщики, Специалисты, Стражи
    let role_cols = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage(25),
            Constraint::Percentage(25),
            Constraint::Percentage(25),
            Constraint::Percentage(25),
        ])
        .split(chunks[1]);

    let mut duelists = Vec::new();
    let mut initiators = Vec::new();
    let mut controllers = Vec::new();
    let mut sentinels = Vec::new();

    for (idx, a) in ALL_AGENTS.iter().enumerate() {
        match a.role {
            "Дуэлянт" => duelists.push((idx, a)),
            "Зачинщик" => initiators.push((idx, a)),
            "Специалист" => controllers.push((idx, a)),
            _ => sentinels.push((idx, a)),
        }
    }

    app.agent_item_rects.clear();

    render_role_column(f, role_cols[0], "ДУЭЛЯНТЫ", Color::LightRed, &duelists, app);
    render_role_column(f, role_cols[1], "ИНИЦИАТОРЫ", Color::Yellow, &initiators, app);
    render_role_column(f, role_cols[2], "СПЕЦИАЛИСТЫ", Color::LightMagenta, &controllers, app);
    render_role_column(f, role_cols[3], "СТРАЖИ", Color::Cyan, &sentinels, app);

    // Bottom action bar
    app.modal_close_btn_rect = Rect {
        x: chunks[2].x + 1,
        y: chunks[2].y,
        width: 22,
        height: 1,
    };
    let close_hover = app.mouse_y == chunks[2].y && app.mouse_x >= chunks[2].x && app.mouse_x < chunks[2].x + 24;

    let bottom_line = Line::from(vec![
        Span::styled(
            " [ Закрыть (Esc) ] ",
            if close_hover {
                Style::default().bg(Color::DarkGray).fg(Color::White).add_modifier(Modifier::BOLD)
            } else {
                Style::default().fg(Color::DarkGray)
            },
        ),
        Span::raw("   "),
        Span::styled(" [C] Сбросить выбор ", Style::default().fg(Color::Red)),
    ]);
    f.render_widget(Paragraph::new(bottom_line), chunks[2]);

    let modal_block = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Double)
        .style(Style::default().fg(Color::Yellow));
    f.render_widget(modal_block, area);
}

fn render_role_column(
    f: &mut Frame,
    area: Rect,
    role_title: &str,
    role_color: Color,
    agents: &[(usize, &'static AgentMeta)],
    app: &mut App,
) {
    let block = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .title(Span::styled(format!(" {} ", role_title), Style::default().fg(role_color).add_modifier(Modifier::BOLD)));

    let inner = Rect {
        x: area.x + 1,
        y: area.y + 1,
        width: area.width.saturating_sub(2),
        height: area.height.saturating_sub(2),
    };

    let mut lines = Vec::new();

    for (r_idx, (global_idx, a)) in agents.iter().enumerate() {
        let is_owned = if app.owned_agents.is_empty() {
            true
        } else {
            app.owned_agents.contains(&a.uuid.to_lowercase())
        };

        let is_fixed = app.fixed_agent_uuid.eq_ignore_ascii_case(a.uuid);

        let row_y = inner.y + (r_idx as u16 * 2);
        let btn_rect = Rect {
            x: inner.x,
            y: row_y,
            width: inner.width,
            height: 1,
        };

        if is_owned {
            app.agent_item_rects.push((btn_rect, *global_idx));
        }

        let is_hovered = is_owned && app.mouse_y == row_y && app.mouse_x >= inner.x && app.mouse_x < inner.x + inner.width;

        let label = if is_fixed {
            format!("★ {} (ВЫБРАН) ★", a.name)
        } else if !is_owned {
            format!("{} (Закрыт)", a.name)
        } else {
            a.name.to_string()
        };

        let style = if is_fixed {
            Style::default().bg(Color::Rgb(20, 70, 30)).fg(Color::LightGreen).add_modifier(Modifier::BOLD)
        } else if is_hovered {
            Style::default().bg(Color::Rgb(40, 50, 70)).fg(Color::White).add_modifier(Modifier::BOLD)
        } else if !is_owned {
            Style::default().fg(Color::DarkGray)
        } else {
            Style::default().fg(Color::White)
        };

        lines.push(Line::from(Span::styled(format!(" {:<16}", label), style)));
        lines.push(Line::raw(""));
    }

    f.render_widget(Paragraph::new(lines).block(block), area);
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
