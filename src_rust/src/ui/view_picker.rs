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
    let size = f.area();
    let container_width = size.width.min(116).max(80);
    let x_offset = (size.width.saturating_sub(container_width)) / 2;
    let full_area = Rect {
        x: x_offset,
        y: 0,
        width: container_width,
        height: size.height,
    };

    f.render_widget(Clear, full_area);

    let outer_block = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(Color::DarkGray));
    f.render_widget(outer_block, full_area);

    let inner_area = Rect {
        x: full_area.x + 1,
        y: full_area.y + 1,
        width: full_area.width.saturating_sub(2),
        height: full_area.height.saturating_sub(2),
    };

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(1), // Top Banner
            Constraint::Length(1), // Separator
            Constraint::Length(1), // Subtitle
            Constraint::Length(1), // Separator
            Constraint::Min(16),   // 4 Columns by Role
            Constraint::Length(1), // Separator
            Constraint::Length(1), // Bottom Buttons Row
        ])
        .split(inner_area);

    // 1. Top Banner
    let mut banner_spans = vec![
        Span::styled(" ВЫБОР АГЕНТА ДЛЯ АВТО-ПИКА ", Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD)),
    ];

    let mut right_spans = Vec::new();
    let owned_count = if app.owned_agents.is_empty() {
        ALL_AGENTS.len()
    } else {
        app.owned_agents.len()
    };

    right_spans.push(Span::styled(" ДОСТУПНО: ", Style::default().bg(Color::Cyan).fg(Color::Black).add_modifier(Modifier::BOLD)));
    right_spans.push(Span::styled(format!(" {} агентов ", owned_count), Style::default().bg(Color::Rgb(20, 50, 70)).fg(Color::White).add_modifier(Modifier::BOLD)));
    right_spans.push(Span::raw("  "));

    if !app.fixed_agent_name.is_empty() {
        right_spans.push(Span::styled(" ВЫБРАН: ", Style::default().bg(Color::Green).fg(Color::Black).add_modifier(Modifier::BOLD)));
        right_spans.push(Span::styled(format!(" {} (авто-пик 4-6с) ", app.fixed_agent_name), Style::default().bg(Color::Rgb(30, 80, 40)).fg(Color::White).add_modifier(Modifier::BOLD)));
    } else {
        let map_name = if !app.match_state.map_id.is_empty() { &app.match_state.map_id } else { "Ожидание" };
        right_spans.push(Span::styled(" КАРТА: ", Style::default().bg(Color::Yellow).fg(Color::Black).add_modifier(Modifier::BOLD)));
        right_spans.push(Span::styled(format!(" {} ", map_name), Style::default().bg(Color::Rgb(50, 50, 75)).fg(Color::White).add_modifier(Modifier::BOLD)));
    }

    let left_len: usize = banner_spans.iter().map(|s| s.content.chars().count()).sum();
    let right_len: usize = right_spans.iter().map(|s| s.content.chars().count()).sum();
    let spacer = (chunks[0].width as usize).saturating_sub(left_len + right_len);

    banner_spans.push(Span::raw(" ".repeat(spacer)));
    banner_spans.extend(right_spans);
    f.render_widget(Paragraph::new(Line::from(banner_spans)), chunks[0]);

    // 2. Separator
    let sep_text = "─".repeat(chunks[1].width as usize);
    f.render_widget(Paragraph::new(Span::styled(&sep_text, Style::default().fg(Color::DarkGray))), chunks[1]);

    // 3. Subtitle
    let sub = Line::from(Span::styled(
        "Выберите агента. При нахождении матча он будет автоматически пикнут через 4-6 сек (случайная задержка).",
        Style::default().fg(Color::Gray),
    ));
    f.render_widget(Paragraph::new(sub).alignment(ratatui::layout::Alignment::Center), chunks[2]);

    // 4. Separator
    f.render_widget(Paragraph::new(Span::styled(&sep_text, Style::default().fg(Color::DarkGray))), chunks[3]);

    // 5. 4 Role Columns
    let role_cols = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage(25),
            Constraint::Percentage(25),
            Constraint::Percentage(25),
            Constraint::Percentage(25),
        ])
        .split(chunks[4]);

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

    // 6. Separator
    f.render_widget(Paragraph::new(Span::styled(&sep_text, Style::default().fg(Color::DarkGray))), chunks[5]);

    // 7. Bottom Buttons Row
    render_picker_bottom_buttons(f, chunks[6], app);
}

fn render_role_column(
    f: &mut Frame,
    area: Rect,
    role_title: &str,
    title_color: Color,
    agents: &[(usize, &AgentMeta)],
    app: &mut App,
) {
    let col_block = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(Color::DarkGray));
    f.render_widget(col_block, area);

    let inner = Rect {
        x: area.x + 1,
        y: area.y + 1,
        width: area.width.saturating_sub(2),
        height: area.height.saturating_sub(2),
    };

    let mut lines = Vec::new();
    lines.push(Line::from(Span::styled(
        format!("── {} ──", role_title),
        Style::default().fg(title_color).add_modifier(Modifier::BOLD),
    )));
    lines.push(Line::raw(""));

    let start_y = inner.y + 2;
    for (i, (agent_idx, a)) in agents.iter().enumerate() {
        let is_selected = app.fixed_agent_uuid.eq_ignore_ascii_case(a.uuid);
        let btn_y = start_y + (i as u16);

        let btn_rect = Rect {
            x: inner.x,
            y: btn_y,
            width: inner.width,
            height: 1,
        };
        app.agent_item_rects.push((btn_rect, *agent_idx));

        let is_hovered = app.mouse_y == btn_y && app.mouse_x >= inner.x && app.mouse_x < inner.x + inner.width;

        let label = if is_selected {
            format!("★ {} (ВЫБРАН) ★", a.name)
        } else {
            a.name.to_string()
        };

        let style = if is_selected {
            Style::default().fg(Color::LightGreen).add_modifier(Modifier::BOLD)
        } else if is_hovered {
            Style::default().bg(Color::DarkGray).fg(Color::White).add_modifier(Modifier::BOLD)
        } else {
            Style::default().fg(Color::White)
        };

        lines.push(Line::from(Span::styled(label, style)));
    }

    f.render_widget(Paragraph::new(lines).alignment(ratatui::layout::Alignment::Center), inner);
}

fn render_picker_bottom_buttons(f: &mut Frame, area: Rect, app: &mut App) {
    let btn_back = "[ Назад в меню ]";
    let btn_restart = "[ 🔄 Перезапуск ]";
    let btn_clear = "[ Сбросить выбор (отключить авто-пик) ]";

    let gap = "     ";
    let total_len = btn_back.chars().count() + gap.chars().count() + btn_restart.chars().count() + gap.chars().count() + btn_clear.chars().count();
    let pad = (area.width as usize).saturating_sub(total_len) / 2;

    let mut x_cur = area.x + pad as u16;
    app.modal_close_btn_rect = Rect { x: x_cur, y: area.y, width: btn_back.chars().count() as u16, height: 1 };
    x_cur += btn_back.chars().count() as u16 + gap.chars().count() as u16;

    app.restart_btn_rect = Rect { x: x_cur, y: area.y, width: btn_restart.chars().count() as u16, height: 1 };
    x_cur += btn_restart.chars().count() as u16 + gap.chars().count() as u16;

    let clear_rect = Rect { x: x_cur, y: area.y, width: btn_clear.chars().count() as u16, height: 1 };

    let back_hover = app.mouse_y == area.y && app.mouse_x >= app.modal_close_btn_rect.x && app.mouse_x < app.modal_close_btn_rect.x + app.modal_close_btn_rect.width;
    let restart_hover = app.mouse_y == area.y && app.mouse_x >= app.restart_btn_rect.x && app.mouse_x < app.restart_btn_rect.x + app.restart_btn_rect.width;
    let clear_hover = app.mouse_y == area.y && app.mouse_x >= clear_rect.x && app.mouse_x < clear_rect.x + clear_rect.width;

    let line = Line::from(vec![
        Span::raw(" ".repeat(pad)),
        Span::styled(
            btn_back,
            if back_hover { Style::default().bg(Color::Gray).fg(Color::Black).add_modifier(Modifier::BOLD) } else { Style::default().fg(Color::Gray).add_modifier(Modifier::BOLD) },
        ),
        Span::raw(gap),
        Span::styled(
            btn_restart,
            if restart_hover { Style::default().bg(Color::Red).fg(Color::Black).add_modifier(Modifier::BOLD) } else { Style::default().fg(Color::LightRed).add_modifier(Modifier::BOLD) },
        ),
        Span::raw(gap),
        Span::styled(
            btn_clear,
            if clear_hover { Style::default().bg(Color::Red).fg(Color::Black).add_modifier(Modifier::BOLD) } else { Style::default().fg(Color::LightRed).add_modifier(Modifier::BOLD) },
        ),
    ]);

    f.render_widget(Paragraph::new(line), area);
}
