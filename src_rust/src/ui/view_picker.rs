use std::collections::HashSet;
use ratatui::{
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, BorderType, Borders, Clear, Paragraph},
    Frame,
};

use crate::agents::{AgentMeta, ALL_AGENTS};
use super::app::App;
use super::widgets::{button_width, rect_contains, render_button, utf8_len};

pub fn render_picker(f: &mut Frame, app: &mut App) {
    let size = f.area();
    let container_width = size.width.clamp(85, 118).min(size.width);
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
        .border_type(BorderType::Plain);
    f.render_widget(outer_block, full_area);

    let inner = Rect {
        x: full_area.x + 1,
        y: full_area.y + 1,
        width: full_area.width.saturating_sub(2),
        height: full_area.height.saturating_sub(2),
    };

    app.agent_boxes.clear();
    app.agent_picker_back_box = Rect::default();
    app.agent_picker_clear_box = Rect::default();
    app.restart_btn_box = Rect::default();

    let has_status = !app.pick_status_msg.is_empty();
    let status_h = if has_status { 3 } else { 0 };

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(1),        // Top banner
            Constraint::Length(1),        // Sep
            Constraint::Length(1),        // Subtitle
            Constraint::Length(status_h), // Status msg
            Constraint::Length(1),        // Sep
            Constraint::Min(10),          // 4 Role Columns
            Constraint::Length(1),        // Sep
            Constraint::Length(3),        // Bottom buttons
        ])
        .split(inner);

    // 1. Top Banner
    let mut left_spans = vec![Span::styled(
        " ВЫБОР АГЕНТА ДЛЯ АВТО-ПИКА ",
        Style::default().fg(Color::LightYellow).add_modifier(Modifier::BOLD),
    )];

    let mut right_spans = Vec::new();
    if !app.owned_agents.is_empty() {
        right_spans.push(Span::styled(
            " ДОСТУПНО: ",
            Style::default().fg(Color::Black).bg(Color::Cyan).add_modifier(Modifier::BOLD),
        ));
        right_spans.push(Span::styled(
            format!(" {} агентов ", app.owned_agents.len()),
            Style::default().fg(Color::White).bg(Color::Rgb(20, 50, 70)).add_modifier(Modifier::BOLD),
        ));
        right_spans.push(Span::raw("  "));
    }

    if app.agent_fixed && !app.fixed_agent_name.is_empty() {
        right_spans.push(Span::styled(
            " ВЫБРАН: ",
            Style::default().fg(Color::Black).bg(Color::Green).add_modifier(Modifier::BOLD),
        ));
        right_spans.push(Span::styled(
            format!(" {} (авто-пик 4-6с) ", app.fixed_agent_name),
            Style::default().fg(Color::White).bg(Color::Rgb(30, 80, 40)).add_modifier(Modifier::BOLD),
        ));
    } else {
        let mut map_name = app.agent_db.get_map_name(&app.match_state.map_id);
        if map_name.is_empty() {
            map_name = "Неизвестно".to_string();
        }
        right_spans.push(Span::styled(
            " КАРТА: ",
            Style::default().fg(Color::Black).bg(Color::Yellow).add_modifier(Modifier::BOLD),
        ));
        right_spans.push(Span::styled(
            format!(" {} ", map_name),
            Style::default().fg(Color::White).bg(Color::Rgb(50, 50, 75)).add_modifier(Modifier::BOLD),
        ));
    }

    let l_len: usize = left_spans.iter().map(|s| utf8_len(&s.content)).sum();
    let r_len: usize = right_spans.iter().map(|s| utf8_len(&s.content)).sum();
    let spacer = (chunks[0].width as usize).saturating_sub(l_len + r_len);
    left_spans.push(Span::raw(" ".repeat(spacer)));
    left_spans.extend(right_spans);
    f.render_widget(Paragraph::new(Line::from(left_spans)), chunks[0]);

    let sep = "─".repeat(inner.width as usize);
    f.render_widget(Paragraph::new(Span::styled(&sep, Style::default().fg(Color::DarkGray))), chunks[1]);

    // 3. Subtitle
    f.render_widget(
        Paragraph::new(Span::styled(
            "Выберите агента. При нахождении матча он будет автоматически пикнут через 4-6 сек (случайная задержка).",
            Style::default().fg(Color::Gray),
        ))
        .alignment(Alignment::Center),
        chunks[2],
    );

    // 4. Status Banner
    if has_status {
        let s_col = if app.pick_status_msg.contains("[OK]") || app.pick_status_msg.contains("УСПЕШНО") {
            Color::LightGreen
        } else if app.pick_status_msg.contains("[ОШИБКА]") || app.pick_status_msg.contains("ERROR") {
            Color::LightRed
        } else {
            Color::LightYellow
        };
        let txt = format!("  {}  ", app.pick_status_msg);
        let bw = (utf8_len(&txt) + 2).min(chunks[3].width as usize) as u16;
        let bx = chunks[3].x + (chunks[3].width.saturating_sub(bw)) / 2;
        let b_rect = Rect { x: bx, y: chunks[3].y, width: bw, height: 3 };
        let b = Block::default().borders(Borders::ALL).border_type(BorderType::Plain);
        f.render_widget(
            Paragraph::new(Span::styled(txt, Style::default().fg(s_col).add_modifier(Modifier::BOLD))).block(b),
            b_rect,
        );
    }

    f.render_widget(Paragraph::new(Span::styled(&sep, Style::default().fg(Color::DarkGray))), chunks[4]);

    // 5. 4 Role Columns with separator lines
    let ally_picked: HashSet<String> = app
        .match_state
        .players
        .iter()
        .filter(|p| !p.character_id.is_empty())
        .map(|p| p.character_id.to_lowercase())
        .collect();

    let mut duelists = Vec::new();
    let mut initiators = Vec::new();
    let mut controllers = Vec::new();
    let mut sentinels = Vec::new();

    for ag in ALL_AGENTS {
        let aid = ag.uuid.to_lowercase();
        if !app.owned_agents.is_empty() && !app.owned_agents.contains(&aid) {
            continue;
        }
        match ag.role {
            "Дуэлянт" => duelists.push(ag),
            "Инициатор" => initiators.push(ag),
            "Специалист" => controllers.push(ag),
            _ => sentinels.push(ag),
        }
    }

    let cols = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage(24),
            Constraint::Length(1),
            Constraint::Percentage(25),
            Constraint::Length(1),
            Constraint::Percentage(25),
            Constraint::Length(1),
            Constraint::Percentage(25),
        ])
        .split(chunks[5]);

    render_role_column(f, cols[0], "ДУЭЛЯНТЫ", Color::LightRed, &duelists, &ally_picked, app);
    render_vsep(f, cols[1]);
    render_role_column(f, cols[2], "ИНИЦИАТОРЫ", Color::LightYellow, &initiators, &ally_picked, app);
    render_vsep(f, cols[3]);
    render_role_column(f, cols[4], "СПЕЦИАЛИСТЫ", Color::LightMagenta, &controllers, &ally_picked, app);
    render_vsep(f, cols[5]);
    render_role_column(f, cols[6], "СТРАЖИ", Color::LightCyan, &sentinels, &ally_picked, app);

    f.render_widget(Paragraph::new(Span::styled(&sep, Style::default().fg(Color::DarkGray))), chunks[6]);

    // 7. Bottom buttons
    let back_lbl = "Назад в меню";
    let restart_lbl = "🔄 Перезапуск";
    let clear_lbl = "Сбросить выбор (отключить авто-пик)";
    let show_clear = app.agent_fixed && !app.fixed_agent_uuid.is_empty();

    let b_w = button_width(back_lbl);
    let r_w = button_width(restart_lbl);
    let c_w = button_width(clear_lbl);
    let total_w = b_w + 3 + r_w + if show_clear { 3 + c_w } else { 0 };
    let mut cx = chunks[7].x + (chunks[7].width.saturating_sub(total_w)) / 2;

    app.agent_picker_back_box = Rect { x: cx, y: chunks[7].y, width: b_w, height: 3 };
    render_button(f, app.agent_picker_back_box, back_lbl, Color::Gray, "agent_picker_back", app);
    cx += b_w + 3;

    app.restart_btn_box = Rect { x: cx, y: chunks[7].y, width: r_w, height: 3 };
    render_button(f, app.restart_btn_box, restart_lbl, Color::LightRed, "restart_open", app);
    cx += r_w;

    if show_clear {
        cx += 3;
        app.agent_picker_clear_box = Rect { x: cx, y: chunks[7].y, width: c_w, height: 3 };
        render_button(f, app.agent_picker_clear_box, clear_lbl, Color::LightRed, "agent_picker_clear", app);
    }
}

fn render_vsep(f: &mut Frame, area: Rect) {
    let lines: Vec<Line> = (0..area.height).map(|_| Line::raw("│")).collect();
    f.render_widget(Paragraph::new(lines).style(Style::default().fg(Color::DarkGray)), area);
}

fn render_role_column(
    f: &mut Frame,
    area: Rect,
    title: &str,
    title_col: Color,
    agents: &[&AgentMeta],
    ally_picked: &HashSet<String>,
    app: &mut App,
) {
    if area.height < 3 {
        return;
    }

    f.render_widget(
        Paragraph::new(Span::styled(
            format!(" {} ", title),
            Style::default().fg(title_col).add_modifier(Modifier::BOLD),
        ))
        .alignment(Alignment::Center),
        Rect { x: area.x, y: area.y, width: area.width, height: 1 },
    );

    let sep = "─".repeat(area.width as usize);
    f.render_widget(
        Paragraph::new(Span::styled(sep, Style::default().fg(Color::DarkGray))),
        Rect { x: area.x, y: area.y + 1, width: area.width, height: 1 },
    );

    let list_y = area.y + 2;
    let avail_h = area.height.saturating_sub(2);

    if agents.is_empty() {
        f.render_widget(
            Paragraph::new(Span::styled(" (Нет доступных) ", Style::default().fg(Color::DarkGray)))
                .alignment(Alignment::Center),
            Rect { x: area.x, y: list_y, width: area.width, height: 1 },
        );
        return;
    }

    let use_tall_buttons = avail_h as usize >= agents.len() * 3;
    let step: u16 = if use_tall_buttons { 3 } else { 1 };

    for (i, ag) in agents.iter().enumerate() {
        let cy = list_y + (i as u16) * step;
        if cy + step > area.y + area.height {
            break;
        }
        let aid = ag.uuid.to_lowercase();
        let is_picked = ally_picked.contains(&aid);

        if is_picked {
            let label = format!(" {} (Занят) ", ag.name);
            let bw = (utf8_len(&label) + 2).min(area.width as usize) as u16;
            let bx = area.x + (area.width.saturating_sub(bw)) / 2;
            let rect = Rect { x: bx, y: cy, width: bw, height: step };
            if use_tall_buttons {
                let b = Block::default().borders(Borders::ALL).border_style(Style::default().fg(Color::DarkGray));
                f.render_widget(
                    Paragraph::new(Span::styled(label, Style::default().fg(Color::DarkGray))).block(b),
                    rect,
                );
            } else {
                f.render_widget(
                    Paragraph::new(Span::styled(label, Style::default().fg(Color::DarkGray)))
                        .alignment(Alignment::Center),
                    rect,
                );
            }
        } else {
            let is_fixed = app.fixed_agent_uuid.eq_ignore_ascii_case(&aid);
            let (label, col) = if is_fixed {
                (format!("★ {} (ВЫБРАН) ★", ag.name), Color::LightGreen)
            } else {
                (ag.name.to_string(), title_col)
            };
            let bw = button_width(&label).min(area.width);
            let bx = area.x + (area.width.saturating_sub(bw)) / 2;
            let rect = Rect { x: bx, y: cy, width: bw, height: step };
            app.agent_boxes.push((rect, aid.clone()));
            let _ = rect_contains(rect, app.mouse_x, app.mouse_y);
            render_button(f, rect, &label, col, &format!("agent_{}", aid), app);
        }
    }
}
