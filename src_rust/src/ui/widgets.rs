use ratatui::{
    layout::Rect,
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, BorderType, Borders, Paragraph},
    Frame,
};

use super::app::{App, ProfileTab};

pub fn utf8_len(s: &str) -> usize {
    s.chars().count()
}

pub fn utf8_substr(s: &str, max_chars: usize) -> String {
    s.chars().take(max_chars).collect()
}

pub fn get_rank_color(tier: i32) -> Color {
    if tier >= 27 {
        Color::Rgb(255, 215, 0)
    } else if tier >= 24 {
        Color::Rgb(220, 20, 60)
    } else if tier >= 21 {
        Color::Rgb(34, 139, 34)
    } else if tier >= 18 {
        Color::Rgb(147, 112, 219)
    } else if tier >= 15 {
        Color::Rgb(0, 191, 255)
    } else if tier >= 12 {
        Color::Yellow
    } else if tier >= 9 {
        Color::Rgb(192, 192, 192)
    } else if tier >= 6 {
        Color::Rgb(156, 108, 77)
    } else if tier >= 3 {
        Color::DarkGray
    } else {
        Color::DarkGray
    }
}

pub fn get_rank_rgb(tier: i32) -> (u8, u8, u8) {
    if tier >= 27 {
        (255, 215, 0)
    } else if tier >= 24 {
        (220, 20, 60)
    } else if tier >= 21 {
        (34, 180, 75)
    } else if tier >= 18 {
        (150, 90, 225)
    } else if tier >= 15 {
        (0, 191, 255)
    } else if tier >= 12 {
        (240, 190, 20)
    } else if tier >= 9 {
        (192, 192, 192)
    } else if tier >= 6 {
        (165, 110, 70)
    } else if tier >= 3 {
        (100, 100, 110)
    } else {
        (120, 120, 120)
    }
}

pub fn rank_tier_name(tier: i32) -> String {
    if tier >= 27 {
        "Radiant".to_string()
    } else if (24..=26).contains(&tier) {
        format!("Immortal {}", tier - 23)
    } else if (21..=23).contains(&tier) {
        format!("Ascendant {}", tier - 20)
    } else if (18..=20).contains(&tier) {
        format!("Diamond {}", tier - 17)
    } else if (15..=17).contains(&tier) {
        format!("Platinum {}", tier - 14)
    } else if (12..=14).contains(&tier) {
        format!("Gold {}", tier - 11)
    } else if (9..=11).contains(&tier) {
        format!("Silver {}", tier - 8)
    } else if (6..=8).contains(&tier) {
        format!("Bronze {}", tier - 5)
    } else if (3..=5).contains(&tier) {
        format!("Iron {}", tier - 2)
    } else {
        "Unrated".to_string()
    }
}

pub fn format_rank(tier: i32, rr: i32, peak_tier: i32, _peak_rr: i32) -> String {
    if tier <= 2 {
        if peak_tier > 2 {
            return format!("Unrated (Пик: {})", rank_tier_name(peak_tier));
        }
        return "Unrated".to_string();
    }
    let mut name = rank_tier_name(tier);
    if rr >= 0 {
        name.push_str(&format!(" ({} RR)", rr));
    }
    name
}

pub fn circle_spinner(frame: usize) -> &'static str {
    const FRAMES: [&str; 4] = ["   -   ", "  \\   ", "   |   ", "   /   "];
    FRAMES[(frame / 2) % FRAMES.len()]
}

pub fn build_update_line(update_status: &str) -> Option<(String, Color)> {
    if update_status == "checking" {
        Some((" Проверка обновлений... ".to_string(), Color::DarkGray))
    } else if let Some(ver) = update_status.strip_prefix("downloading") {
        Some((
            format!(" Скачивание обновления {}... ", ver.trim()),
            Color::LightYellow,
        ))
    } else if update_status == "restarting" {
        Some((" Перезапуск... ".to_string(), Color::LightGreen))
    } else {
        None
    }
}

pub fn rect_contains(r: Rect, x: u16, y: u16) -> bool {
    r.width > 0 && r.height > 0 && x >= r.x && x < r.x + r.width && y >= r.y && y < r.y + r.height
}

pub fn button_width(text: &str) -> u16 {
    // " [ " (3) + text + " ] " (3) + 2 border chars = text_len + 8
    (utf8_len(text) + 8) as u16
}

pub fn render_button(
    f: &mut Frame,
    area: Rect,
    text: &str,
    base_color: Color,
    btn_id: &str,
    app: &App,
) {
    if area.width < 4 || area.height < 1 {
        return;
    }

    let is_skin_modal = matches!(app.mode, super::app::ViewMode::PlayerStats)
        && !app.selected_skin_weapon_uuid.is_empty();
    let is_modal_active = is_skin_modal
        || app.show_open_log_modal
        || app.show_first_run_modal
        || app.show_restart_modal;

    let mut hovered = rect_contains(area, app.mouse_x, app.mouse_y);
    if is_modal_active
        && !matches!(
            btn_id,
            "skin_modal_close"
                | "open_log_yes"
                | "open_log_no"
                | "first_run_opt1"
                | "first_run_opt2"
                | "restart_yes"
                | "restart_no"
                | "restart_reset_cache"
        )
    {
        hovered = false;
    }

    let pressed = hovered && app.mouse_pressed;
    let just_clicked = app.active_button == btn_id
        && app.last_button_click_time.elapsed().as_millis() < 220;

    if area.height >= 3 {
        if pressed || just_clicked {
            let inner_text = format!(" ▶ {} ◀ ", text);
            let block = Block::default()
                .borders(Borders::ALL)
                .border_type(BorderType::Thick)
                .border_style(Style::default().fg(base_color))
                .style(Style::default().bg(base_color).fg(Color::White));
            let p = Paragraph::new(Span::styled(
                inner_text,
                Style::default()
                    .fg(Color::White)
                    .bg(base_color)
                    .add_modifier(Modifier::BOLD),
            ))
            .block(block);
            f.render_widget(p, area);
        } else if hovered {
            let inner_text = format!(" ► {} ◄ ", text);
            let block = Block::default()
                .borders(Borders::ALL)
                .border_type(BorderType::Plain)
                .border_style(Style::default().fg(base_color));
            let p = Paragraph::new(Span::styled(
                inner_text,
                Style::default()
                    .fg(base_color)
                    .add_modifier(Modifier::BOLD | Modifier::REVERSED),
            ))
            .block(block);
            f.render_widget(p, area);
        } else {
            let inner_text = format!(" [ {} ] ", text);
            let block = Block::default()
                .borders(Borders::ALL)
                .border_type(BorderType::Plain)
                .border_style(Style::default().fg(base_color));
            let p = Paragraph::new(Span::styled(
                inner_text,
                Style::default()
                    .fg(base_color)
                    .add_modifier(Modifier::BOLD),
            ))
            .block(block);
            f.render_widget(p, area);
        }
    } else {
        let (label, style) = if pressed || just_clicked {
            (
                format!(" ▶ {} ◀ ", text),
                Style::default()
                    .fg(Color::White)
                    .bg(base_color)
                    .add_modifier(Modifier::BOLD),
            )
        } else if hovered {
            (
                format!(" ► {} ◄ ", text),
                Style::default()
                    .fg(base_color)
                    .add_modifier(Modifier::BOLD | Modifier::REVERSED),
            )
        } else {
            (
                format!(" [ {} ] ", text),
                Style::default()
                    .fg(base_color)
                    .add_modifier(Modifier::BOLD),
            )
        };
        f.render_widget(Paragraph::new(Span::styled(label, style)), area);
    }
}

pub fn render_profile_tabs(
    f: &mut Frame,
    area: Rect,
    current_tab: ProfileTab,
    app: &mut App,
) {
    let t1_label = " [ * СКИНЫ ОРУЖИЯ (1/S) ] ";
    let t2_label = " [   СТАТИСТИКА БОЯ (2/T) ] ";
    let t1_w = (utf8_len(t1_label) + 2) as u16;
    let t2_w = (utf8_len(t2_label) + 2) as u16;

    let r1 = Rect {
        x: area.x,
        y: area.y,
        width: t1_w.min(area.width),
        height: area.height.min(3),
    };
    let r2_x = area.x + t1_w + 1;
    let r2 = Rect {
        x: r2_x,
        y: area.y,
        width: t2_w.min((area.x + area.width).saturating_sub(r2_x)),
        height: area.height.min(3),
    };

    app.tab_skins_rect = r1;
    app.tab_stats_rect = r2;

    let is_skins = current_tab == ProfileTab::Skins;
    let active_bg = Color::Rgb(15, 45, 60);

    let b1 = Block::default()
        .borders(Borders::ALL)
        .border_type(if is_skins { BorderType::Thick } else { BorderType::Plain })
        .border_style(Style::default().fg(if is_skins { Color::LightCyan } else { Color::Gray }));
    let s1 = if is_skins {
        Style::default()
            .fg(Color::LightCyan)
            .bg(active_bg)
            .add_modifier(Modifier::BOLD)
    } else {
        Style::default().fg(Color::Gray)
    };
    f.render_widget(
        Paragraph::new(Line::from(Span::styled(t1_label, s1))).block(b1),
        r1,
    );

    let b2 = Block::default()
        .borders(Borders::ALL)
        .border_type(if !is_skins { BorderType::Thick } else { BorderType::Plain })
        .border_style(Style::default().fg(if !is_skins { Color::LightCyan } else { Color::Gray }));
    let s2 = if !is_skins {
        Style::default()
            .fg(Color::LightCyan)
            .bg(active_bg)
            .add_modifier(Modifier::BOLD)
    } else {
        Style::default().fg(Color::Gray)
    };
    f.render_widget(
        Paragraph::new(Line::from(Span::styled(t2_label, s2))).block(b2),
        r2,
    );
}
