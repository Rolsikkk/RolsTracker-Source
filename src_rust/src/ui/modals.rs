use ratatui::{
    layout::{Alignment, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, BorderType, Borders, Clear, Gauge, Paragraph},
    Frame,
};

use crate::config::{get_log_file_path, CURRENT_VERSION};
use super::app::App;
use super::widgets::{
    button_width, circle_spinner, format_rank, get_rank_rgb, rank_tier_name, render_button,
};

pub fn render_first_run_modal(f: &mut Frame, area: Rect, app: &mut App) {
    let w = 78.min(area.width.saturating_sub(2)).max(60.min(area.width));
    let h = 22.min(area.height);
    let x = (area.width.saturating_sub(w)) / 2;
    let y = (area.height.saturating_sub(h)) / 2;
    let modal_rect = Rect { x, y, width: w, height: h };

    f.render_widget(Clear, modal_rect);
    let block = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Double)
        .border_style(Style::default().fg(Color::Green))
        .style(Style::default().bg(Color::Black));
    f.render_widget(block, modal_rect);

    let inner = Rect {
        x: modal_rect.x + 1,
        y: modal_rect.y + 1,
        width: modal_rect.width.saturating_sub(2),
        height: modal_rect.height.saturating_sub(2),
    };

    let sep = "─".repeat(inner.width as usize);

    f.render_widget(
        Paragraph::new(Span::styled(
            " 🚀 ДОБРО ПОЖАЛОВАТЬ В ROLSTRACKER ",
            Style::default().fg(Color::LightCyan).add_modifier(Modifier::BOLD),
        ))
        .alignment(Alignment::Center),
        Rect { x: inner.x, y: inner.y, width: inner.width, height: 1 },
    );
    f.render_widget(
        Paragraph::new(Span::styled(&sep, Style::default().fg(Color::DarkGray))),
        Rect { x: inner.x, y: inner.y + 1, width: inner.width, height: 1 },
    );
    f.render_widget(
        Paragraph::new(Span::styled(
            " Выберите способ запуска программы: ",
            Style::default().fg(Color::White).add_modifier(Modifier::BOLD),
        ))
        .alignment(Alignment::Center),
        Rect { x: inner.x, y: inner.y + 3, width: inner.width, height: 1 },
    );

    let opt1_lbl = "1. Установить в AppData + Ярлык на Рабочем столе";
    let w1 = button_width(opt1_lbl).min(inner.width);
    app.first_run_opt1_box = Rect {
        x: inner.x + (inner.width.saturating_sub(w1)) / 2,
        y: inner.y + 5,
        width: w1,
        height: 3,
    };
    render_button(f, app.first_run_opt1_box, opt1_lbl, Color::LightGreen, "first_run_opt1", app);

    let desc1 = vec![
        Line::from(Span::styled("    • Создастся отдельная папка в AppData", Style::default().fg(Color::Gray))),
        Line::from(Span::styled("    • На Рабочем столе создастся ярлык с белым логотипом", Style::default().fg(Color::Gray))),
        Line::from(Span::styled("    • Рабочие файлы будут спрятаны и не засорят рабочий стол", Style::default().fg(Color::Gray))),
    ];
    f.render_widget(
        Paragraph::new(desc1),
        Rect { x: inner.x, y: inner.y + 8, width: inner.width, height: 3 },
    );
    f.render_widget(
        Paragraph::new(Span::styled(&sep, Style::default().fg(Color::DarkGray))),
        Rect { x: inner.x, y: inner.y + 11, width: inner.width, height: 1 },
    );

    let opt2_lbl = "2. Сразу запустить (Портативный режим)";
    let w2 = button_width(opt2_lbl).min(inner.width);
    app.first_run_opt2_box = Rect {
        x: inner.x + (inner.width.saturating_sub(w2)) / 2,
        y: inner.y + 12,
        width: w2,
        height: 3,
    };
    render_button(f, app.first_run_opt2_box, opt2_lbl, Color::LightCyan, "first_run_opt2", app);

    let desc2 = vec![
        Line::from(Span::styled("    • Программа запустится прямо из текущей папки", Style::default().fg(Color::Gray))),
        Line::from(Span::styled("    • Рядом с exe будет создаваться только один лог (debug.log)", Style::default().fg(Color::Gray))),
    ];
    f.render_widget(
        Paragraph::new(desc2),
        Rect { x: inner.x, y: inner.y + 15, width: inner.width, height: 2 },
    );
    f.render_widget(
        Paragraph::new(Span::styled(&sep, Style::default().fg(Color::DarkGray))),
        Rect { x: inner.x, y: inner.y + 17, width: inner.width, height: 1 },
    );

    f.render_widget(
        Paragraph::new(Span::styled(
            " [ Кликните по нужному варианту для продолжения ] ",
            Style::default().fg(Color::DarkGray),
        ))
        .alignment(Alignment::Center),
        Rect { x: inner.x, y: inner.y + inner.height.saturating_sub(1), width: inner.width, height: 1 },
    );
}

pub fn render_open_log_modal(f: &mut Frame, area: Rect, app: &mut App) {
    let w = 68.min(area.width.saturating_sub(2)).max(54.min(area.width));
    let h = 14.min(area.height);
    let x = (area.width.saturating_sub(w)) / 2;
    let y = (area.height.saturating_sub(h)) / 2;
    let modal_rect = Rect { x, y, width: w, height: h };
    app.open_log_modal_box = modal_rect;

    f.render_widget(Clear, modal_rect);
    let block = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Double)
        .border_style(Style::default().fg(Color::Cyan))
        .style(Style::default().bg(Color::Black));
    f.render_widget(block, modal_rect);

    let inner = Rect {
        x: modal_rect.x + 1,
        y: modal_rect.y + 1,
        width: modal_rect.width.saturating_sub(2),
        height: modal_rect.height.saturating_sub(2),
    };
    let sep = "─".repeat(inner.width as usize);
    let log_path = get_log_file_path().to_string_lossy().to_string();

    let lines = vec![
        Line::from(Span::styled(
            " 📁 ЖУРНАЛ ЛОГОВ (DEBUG.LOG) ",
            Style::default().fg(Color::LightYellow).add_modifier(Modifier::BOLD),
        )).alignment(Alignment::Center),
        Line::from(Span::styled(&sep, Style::default().fg(Color::DarkGray))),
        Line::raw(""),
        Line::from(Span::styled(
            " Открыть папку с log файлом? ",
            Style::default().fg(Color::White).add_modifier(Modifier::BOLD),
        )).alignment(Alignment::Center),
        Line::raw(""),
        Line::from(Span::styled(" Расположение файла: ", Style::default().fg(Color::Gray))).alignment(Alignment::Center),
        Line::from(Span::styled(format!(" {} ", log_path), Style::default().fg(Color::LightCyan))).alignment(Alignment::Center),
        Line::raw(""),
        Line::from(Span::styled(&sep, Style::default().fg(Color::DarkGray))),
    ];

    f.render_widget(
        Paragraph::new(lines).style(Style::default().bg(Color::Black)),
        Rect { x: inner.x, y: inner.y, width: inner.width, height: inner.height.saturating_sub(3) },
    );

    let yes_w = button_width(" ДА ");
    let no_w = button_width(" НЕТ ");
    let total = yes_w + 8 + no_w;
    let bx = inner.x + (inner.width.saturating_sub(total)) / 2;
    let by = inner.y + inner.height.saturating_sub(3);

    app.open_log_yes_box = Rect { x: bx, y: by, width: yes_w, height: 3 };
    render_button(f, app.open_log_yes_box, " ДА ", Color::LightGreen, "open_log_yes", app);

    app.open_log_no_box = Rect { x: bx + yes_w + 8, y: by, width: no_w, height: 3 };
    render_button(f, app.open_log_no_box, " НЕТ ", Color::Gray, "open_log_no", app);
}

pub fn render_restart_modal(f: &mut Frame, area: Rect, app: &mut App) {
    let w = 68.min(area.width.saturating_sub(2)).max(58.min(area.width));
    let h = 15.min(area.height);
    let x = (area.width.saturating_sub(w)) / 2;
    let y = (area.height.saturating_sub(h)) / 2;
    let modal_rect = Rect { x, y, width: w, height: h };
    app.restart_modal_box = modal_rect;

    f.render_widget(Clear, modal_rect);
    let block = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Double)
        .border_style(Style::default().fg(Color::LightYellow))
        .style(Style::default().bg(Color::Black));
    f.render_widget(block, modal_rect);

    let inner = Rect {
        x: modal_rect.x + 1,
        y: modal_rect.y + 1,
        width: modal_rect.width.saturating_sub(2),
        height: modal_rect.height.saturating_sub(2),
    };
    let sep = "─".repeat(inner.width as usize);

    let lines = vec![
        Line::from(Span::styled(
            " 🔄 БЫСТРЫЙ ПЕРЕЗАПУСК ",
            Style::default().fg(Color::LightYellow).add_modifier(Modifier::BOLD),
        )).alignment(Alignment::Center),
        Line::from(Span::styled(&sep, Style::default().fg(Color::DarkGray))),
        Line::raw(""),
        Line::from(Span::styled(
            " Перезапустить программу RolsTracker сейчас? ",
            Style::default().fg(Color::White).add_modifier(Modifier::BOLD),
        )).alignment(Alignment::Center),
        Line::from(Span::styled(
            " (Используйте при появлении ошибок или сбоях API) ",
            Style::default().fg(Color::Gray),
        )).alignment(Alignment::Center),
        Line::raw(""),
        Line::from(Span::styled(&sep, Style::default().fg(Color::DarkGray))),
    ];

    f.render_widget(
        Paragraph::new(lines).style(Style::default().bg(Color::Black)),
        Rect { x: inner.x, y: inner.y, width: inner.width, height: 7 },
    );

    let y_lbl = " ДА, ПЕРЕЗАПУСТИТЬ ";
    let n_lbl = " ОТМЕНА ";
    let yw = button_width(y_lbl);
    let nw = button_width(n_lbl);
    let tot = yw + 4 + nw;
    let bx = inner.x + (inner.width.saturating_sub(tot)) / 2;

    app.restart_yes_box = Rect { x: bx, y: inner.y + 7, width: yw, height: 3 };
    render_button(f, app.restart_yes_box, y_lbl, Color::LightRed, "restart_yes", app);

    app.restart_no_box = Rect { x: bx + yw + 4, y: inner.y + 7, width: nw, height: 3 };
    render_button(f, app.restart_no_box, n_lbl, Color::Gray, "restart_no", app);

    let rc_lbl = " 🗑 СБРОСИТЬ ХЕШ / КЭШ И ПЕРЕЗАПУСТИТЬ ";
    let rc_w = button_width(rc_lbl).min(inner.width);
    app.restart_reset_cache_box = Rect {
        x: inner.x + (inner.width.saturating_sub(rc_w)) / 2,
        y: inner.y + 10,
        width: rc_w,
        height: 3,
    };
    render_button(f, app.restart_reset_cache_box, rc_lbl, Color::LightYellow, "restart_reset_cache", app);
}

pub fn render_update_modal(f: &mut Frame, area: Rect, app: &mut App) {
    let w = 78.min(area.width.saturating_sub(2));
    let h = 24.min(area.height.saturating_sub(2));
    let x = (area.width.saturating_sub(w)) / 2;
    let y = (area.height.saturating_sub(h)) / 2;
    let modal_rect = Rect { x, y, width: w, height: h };

    f.render_widget(Clear, modal_rect);
    let block = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Double)
        .border_style(Style::default().fg(Color::Cyan))
        .style(Style::default().bg(Color::Rgb(10, 14, 20)));
    f.render_widget(block, modal_rect);

    let inner = Rect {
        x: modal_rect.x + 1,
        y: modal_rect.y + 1,
        width: modal_rect.width.saturating_sub(2),
        height: modal_rect.height.saturating_sub(2),
    };

    let info = app.update_info.clone();
    let mut header_lines = vec![
        Line::from(Span::styled(
            " 🚀 ДОСТУПНО НОВОЕ ОБНОВЛЕНИЕ ",
            Style::default().fg(Color::Black).bg(Color::LightGreen).add_modifier(Modifier::BOLD),
        )).alignment(Alignment::Center),
        Line::raw(""),
        Line::from(vec![
            Span::styled("Текущая версия: ", Style::default().fg(Color::Gray)),
            Span::styled(CURRENT_VERSION, Style::default().fg(Color::White).add_modifier(Modifier::BOLD)),
            Span::styled("  ➜  Новая версия: ", Style::default().fg(Color::Gray)),
            Span::styled(&info.latest_version, Style::default().fg(Color::LightYellow).add_modifier(Modifier::BOLD)),
        ]).alignment(Alignment::Center),
    ];
    if !info.release_title.is_empty() {
        header_lines.push(
            Line::from(Span::styled(
                format!("« {} »", info.release_title),
                Style::default().fg(Color::LightCyan).add_modifier(Modifier::BOLD),
            ))
            .alignment(Alignment::Center),
        );
    }
    header_lines.push(Line::from(Span::styled("─".repeat(inner.width as usize), Style::default().fg(Color::DarkGray))));
    header_lines.push(Line::from(Span::styled(
        " ЧТО ДОБАВИЛИ / ИЗМЕНИЛИ: ",
        Style::default().fg(Color::LightYellow).add_modifier(Modifier::BOLD),
    )));

    f.render_widget(
        Paragraph::new(header_lines),
        Rect { x: inner.x, y: inner.y, width: inner.width, height: 6 },
    );

    let notes_raw = if info.release_notes.is_empty() {
        "Описание изменений в этой версии не указано."
    } else {
        &info.release_notes
    };
    let mut note_lines = Vec::new();
    for raw_line in notes_raw.lines().take(12) {
        let line = raw_line.trim_end();
        if line.is_empty() {
            continue;
        }
        if line.starts_with('#') {
            let clean = line.trim_start_matches(['#', ' ']);
            note_lines.push(Line::from(Span::styled(
                format!(" ▶ {}", clean),
                Style::default().fg(Color::LightCyan).add_modifier(Modifier::BOLD),
            )));
        } else if line.starts_with('-') || line.starts_with('*') {
            let clean = line[1..].trim_start();
            note_lines.push(Line::from(vec![
                Span::styled("  • ", Style::default().fg(Color::LightGreen).add_modifier(Modifier::BOLD)),
                Span::styled(clean.to_string(), Style::default().fg(Color::White)),
            ]));
        } else {
            note_lines.push(Line::from(Span::styled(
                format!("    {}", line),
                Style::default().fg(Color::Gray),
            )));
        }
    }
    if note_lines.is_empty() {
        note_lines.push(Line::from(Span::styled(
            "    Нет дополнительной информации.",
            Style::default().fg(Color::DarkGray),
        )));
    }

    let notes_h = inner.height.saturating_sub(11).max(3);
    let notes_rect = Rect { x: inner.x, y: inner.y + 6, width: inner.width, height: notes_h };
    let notes_box = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(Color::DarkGray))
        .style(Style::default().bg(Color::Rgb(15, 18, 26)));
    f.render_widget(Paragraph::new(note_lines).block(notes_box), notes_rect);

    let action_y = inner.y + 6 + notes_h;
    if info.is_downloading {
        let spin = circle_spinner(app.frame_count);
        let label = if info.status_text.is_empty() {
            "Скачивание обновления..."
        } else {
            &info.status_text
        };
        f.render_widget(
            Paragraph::new(Line::from(vec![
                Span::styled(spin, Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD)),
                Span::styled(format!("  {}", label), Style::default().fg(Color::LightYellow).add_modifier(Modifier::BOLD)),
            ]))
            .alignment(Alignment::Center),
            Rect { x: inner.x, y: action_y + 1, width: inner.width, height: 1 },
        );
        if info.download_percent >= 0 {
            let pct = info.download_percent.clamp(0, 100) as u16;
            let gw = 40.min(inner.width);
            let gx = inner.x + (inner.width.saturating_sub(gw)) / 2;
            let gauge = Gauge::default()
                .gauge_style(Style::default().fg(Color::Cyan).bg(Color::DarkGray))
                .percent(pct);
            f.render_widget(gauge, Rect { x: gx, y: action_y + 3, width: gw, height: 1 });
        }
    } else {
        let u_lbl = "ОБНОВИТЬ СЕЙЧАС";
        let l_lbl = "НАПОМНИТЬ ПОЗЖЕ";
        let uw = button_width(u_lbl);
        let lw = button_width(l_lbl);
        let tot = uw + 4 + lw;
        let bx = inner.x + (inner.width.saturating_sub(tot)) / 2;

        app.update_now_box = Rect { x: bx, y: action_y, width: uw, height: 3 };
        render_button(f, app.update_now_box, u_lbl, Color::LightGreen, "update_now", app);

        app.update_later_box = Rect { x: bx + uw + 4, y: action_y, width: lw, height: 3 };
        render_button(f, app.update_later_box, l_lbl, Color::Gray, "update_later", app);

        f.render_widget(
            Paragraph::new(Span::styled(
                " [ENTER / Y] Обновить  •  [ESC / N] Напомнить позже ",
                Style::default().fg(Color::DarkGray),
            ))
            .alignment(Alignment::Center),
            Rect { x: inner.x, y: action_y + 3, width: inner.width, height: 1 },
        );
    }
}

pub fn render_post_match_overlay(f: &mut Frame, area: Rect, app: &App) {
    let info = &app.post_match_info;
    let tier_before = if info.tier_before > 0 { info.tier_before } else { info.tier_after };
    let tier_after = if info.tier_after > 0 { info.tier_after } else { tier_before };
    let mut target_rr_before = info.rr_before.max(0);
    let target_rr_after = info.rr_after.max(0);
    let rr_earned = info.rr_earned;
    if info.tier_before <= 0 && target_rr_before == 0 && rr_earned != 0 {
        target_rr_before = (target_rr_after - rr_earned).max(0);
    }

    let is_promo = tier_after > tier_before && tier_before > 0;
    let is_demo = tier_after < tier_before && tier_after > 0;
    let is_major_promo = is_promo && ((tier_before - 3) / 3 != (tier_after - 3) / 3);

    let elapsed_ms = app.post_match_start_time.elapsed().as_millis() as i32;
    let remaining = (15 - elapsed_ms / 1000).max(0);

    let anim_progress = if elapsed_ms > 300 {
        ((elapsed_ms - 300) as f32 / 2100.0).min(1.0)
    } else {
        0.0
    };
    let ease = if anim_progress >= 1.0 {
        1.0
    } else {
        1.0 - (1.0 - anim_progress).powf(2.2)
    };

    let display_earned = (ease * rr_earned as f32).round() as i32;
    let rr_sign = if rr_earned > 0 { "+" } else { "" };
    let rr_text = format!("{}{} RR", rr_sign, display_earned);

    let (outcome_col, outcome_title) = if rr_earned > 0 {
        (Color::LightGreen, "ПОБЕДА")
    } else if rr_earned < 0 {
        (Color::LightRed, "ПОРАЖЕНИЕ")
    } else {
        (Color::LightYellow, "НИЧЬЯ")
    };

    let (cur_tier, mut cur_rr) = if is_promo {
        if anim_progress < 0.45 {
            let p1 = anim_progress / 0.45;
            (tier_before, (target_rr_before as f32 + (100 - target_rr_before) as f32 * (1.0 - (1.0 - p1).powf(1.8))) as i32)
        } else if anim_progress < 0.55 {
            (tier_after, 0)
        } else if anim_progress < 1.0 {
            let p2 = (anim_progress - 0.55) / 0.45;
            (tier_after, (target_rr_after as f32 * (1.0 - (1.0 - p2).powf(2.0))) as i32)
        } else {
            (tier_after, target_rr_after)
        }
    } else if is_demo {
        if anim_progress < 0.45 {
            let p1 = anim_progress / 0.45;
            (tier_before, (target_rr_before as f32 * (1.0 - p1)) as i32)
        } else if anim_progress < 0.55 {
            (tier_after, 100)
        } else if anim_progress < 1.0 {
            let p2 = (anim_progress - 0.55) / 0.45;
            (tier_after, (100.0 - (100 - target_rr_after) as f32 * (1.0 - (1.0 - p2).powf(2.0))) as i32)
        } else {
            (tier_after, target_rr_after)
        }
    } else {
        (tier_after, (target_rr_before as f32 + ease * (target_rr_after - target_rr_before) as f32).round() as i32)
    };
    cur_rr = cur_rr.clamp(0, 100);

    let (br, bg, bb) = get_rank_rgb(cur_tier);
    let mut rank_col = Color::Rgb(br, bg, bb);
    let mut rank_mid = Color::Rgb((br as u16 * 6 / 10) as u8, (bg as u16 * 6 / 10) as u8, (bb as u16 * 6 / 10) as u8);
    let rank_dark = Color::Rgb((br as u16 * 3 / 10) as u8, (bg as u16 * 3 / 10) as u8, (bb as u16 * 3 / 10) as u8);
    let rank_deep = Color::Rgb(br / 7, bg / 7, bb / 7);

    if is_promo && anim_progress >= 0.45 {
        let pulse = 0.5 + 0.5 * ((elapsed_ms - 1200) as f32 * 0.008).sin();
        let pr = ((br as f32) * (0.85 + 0.35 * pulse)).min(255.0) as u8;
        let pg = ((bg as f32) * (0.85 + 0.35 * pulse)).min(255.0) as u8;
        let pb = ((bb as f32) * (0.85 + 0.35 * pulse)).min(255.0) as u8;
        rank_col = Color::Rgb(pr, pg, pb);
        rank_mid = Color::Rgb(
            ((br as f32) * (0.6 + 0.25 * pulse)).min(255.0) as u8,
            ((bg as f32) * (0.6 + 0.25 * pulse)).min(255.0) as u8,
            ((bb as f32) * (0.6 + 0.25 * pulse)).min(255.0) as u8,
        );
    }

    f.render_widget(Clear, area);
    f.render_widget(Block::default().style(Style::default().bg(Color::Black)), area);

    let outer_w = 72.min(area.width);
    let outer_h = 26.min(area.height);
    let ox = (area.width.saturating_sub(outer_w)) / 2;
    let oy = (area.height.saturating_sub(outer_h)) / 2;
    let outer_rect = Rect { x: ox, y: oy, width: outer_w, height: outer_h };

    let outer_block = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(rank_dark))
        .style(Style::default().bg(Color::Rgb(br / 15, bg / 15, bb / 15)));
    f.render_widget(outer_block, outer_rect);

    let glow_rect = Rect {
        x: outer_rect.x + 1,
        y: outer_rect.y + 1,
        width: outer_rect.width.saturating_sub(2),
        height: outer_rect.height.saturating_sub(2),
    };
    let glow_block = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Thick)
        .border_style(Style::default().fg(rank_mid))
        .style(Style::default().bg(rank_deep));
    f.render_widget(glow_block, glow_rect);

    let card_rect = Rect {
        x: glow_rect.x + 2,
        y: glow_rect.y + 1,
        width: glow_rect.width.saturating_sub(4),
        height: glow_rect.height.saturating_sub(2),
    };
    let card_block = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Double)
        .border_style(Style::default().fg(rank_col))
        .style(Style::default().bg(rank_deep).fg(Color::White));
    f.render_widget(card_block, card_rect);

    let inner = Rect {
        x: card_rect.x + 1,
        y: card_rect.y + 1,
        width: card_rect.width.saturating_sub(2),
        height: card_rect.height.saturating_sub(2),
    };

    let mut earned_bg = if outcome_col == Color::LightGreen {
        Color::Rgb(20, 100, 30)
    } else if outcome_col == Color::LightRed {
        Color::Rgb(130, 20, 20)
    } else {
        Color::Rgb(60, 60, 60)
    };
    if anim_progress < 1.0 && rr_earned != 0 && (elapsed_ms / 100) % 2 == 0 {
        earned_bg = if outcome_col == Color::LightGreen {
            Color::Rgb(30, 130, 40)
        } else {
            Color::Rgb(160, 30, 30)
        };
    }

    let bar_w = 26usize;
    let filled = ((cur_rr * bar_w as i32) / 100).clamp(0, bar_w as i32) as usize;
    let bar_str = format!(
        "[{}{}] {} / 100 RR",
        "█".repeat(filled),
        "░".repeat(bar_w - filled),
        cur_rr
    );

    let rank_disp = format_rank(cur_tier, cur_rr, 0, 0);
    let sep = "─".repeat(inner.width as usize);

    let mut lines = vec![
        Line::from(Span::styled(
            format!("★ {} ★", outcome_title),
            Style::default().fg(outcome_col).add_modifier(Modifier::BOLD),
        )).alignment(Alignment::Center),
        Line::raw(""),
        Line::from(Span::styled(
            format!("  {}  ", rr_text),
            Style::default().fg(Color::White).bg(earned_bg).add_modifier(Modifier::BOLD),
        )).alignment(Alignment::Center),
    ];

    if info.performance_bonus > 0 && anim_progress >= 0.8 {
        lines.push(Line::raw(""));
        lines.push(
            Line::from(Span::styled(
                format!(" ★ ЗВЕЗДНЫЙ БОНУС: +{} RR за отличную игру! ★ ", info.performance_bonus),
                Style::default().fg(Color::LightYellow).bg(Color::Rgb(60, 45, 10)).add_modifier(Modifier::BOLD),
            ))
            .alignment(Alignment::Center),
        );
    }

    if is_promo {
        lines.push(Line::raw(""));
        if anim_progress >= 0.45 {
            let phase = (elapsed_ms / 120) % 4;
            let banner = match phase {
                0 => "✨ ✦ ★  ПОВЫШЕНИЕ РАНГА!  ★ ✦ ✨",
                1 => "✧ ★ ✦  ПОВЫШЕНИЕ РАНГА!  ✦ ★ ✧",
                2 => "✦ ✧ ★  ПОВЫШЕНИЕ РАНГА!  ★ ✧ ✦",
                _ => "★ ✨ ✧  ПОВЫШЕНИЕ РАНГА!  ✧ ✨ ★",
            };
            lines.push(
                Line::from(Span::styled(
                    banner,
                    Style::default().fg(Color::Rgb(255, 235, 90)).add_modifier(Modifier::BOLD),
                ))
                .alignment(Alignment::Center),
            );
            lines.push(
                Line::from(vec![
                    Span::styled(format!(" {} ", rank_tier_name(tier_before)), Style::default().fg(Color::Gray).add_modifier(Modifier::BOLD)),
                    Span::styled("  ══════►  ", Style::default().fg(Color::LightYellow).add_modifier(Modifier::BOLD)),
                    Span::styled(format!(" {} ", rank_tier_name(tier_after)), Style::default().fg(Color::White).bg(rank_dark).add_modifier(Modifier::BOLD)),
                ])
                .alignment(Alignment::Center),
            );
            if is_major_promo {
                let div = match tier_after {
                    27.. => "RADIANT",
                    24.. => "IMMORTAL",
                    21.. => "ASCENDANT",
                    18.. => "DIAMOND",
                    15.. => "PLATINUM",
                    12.. => "GOLD",
                    9.. => "SILVER",
                    6.. => "BRONZE",
                    3.. => "IRON",
                    _ => "UNRATED",
                };
                lines.push(
                    Line::from(Span::styled(
                        format!(" ⚡ НОВЫЙ ДИВИЗИОН: {}! ⚡ ", div),
                        Style::default().fg(Color::LightCyan).add_modifier(Modifier::BOLD),
                    ))
                    .alignment(Alignment::Center),
                );
            }
        } else {
            lines.push(
                Line::from(Span::styled(
                    " ★ ЗАВЕРШЕНИЕ ДИВИЗИОНА... ★ ",
                    Style::default().fg(Color::Rgb(255, 215, 0)).add_modifier(Modifier::BOLD),
                ))
                .alignment(Alignment::Center),
            );
        }
    } else if is_demo {
        lines.push(Line::raw(""));
        lines.push(
            Line::from(Span::styled(
                " ▼ ПОНИЖЕНИЕ РАНГА ▼ ",
                Style::default().fg(Color::White).bg(Color::Rgb(130, 20, 20)).add_modifier(Modifier::BOLD),
            ))
            .alignment(Alignment::Center),
        );
        if anim_progress >= 0.45 {
            lines.push(
                Line::from(Span::styled(
                    format!(" {}  ══════►  {} ", rank_tier_name(tier_before), rank_tier_name(tier_after)),
                    Style::default().fg(Color::LightRed).add_modifier(Modifier::BOLD),
                ))
                .alignment(Alignment::Center),
            );
        }
    }

    lines.push(Line::raw(""));
    lines.push(Line::from(Span::styled(&sep, Style::default().fg(Color::DarkGray))));
    lines.push(Line::from(Span::styled("ВАШ РАНГ:", Style::default().fg(rank_col).add_modifier(Modifier::BOLD))).alignment(Alignment::Center));
    lines.push(Line::from(Span::styled(format!(" {} ", rank_disp), Style::default().fg(Color::White).bg(rank_dark).add_modifier(Modifier::BOLD))).alignment(Alignment::Center));
    lines.push(Line::raw(""));
    lines.push(Line::from(Span::styled(bar_str, Style::default().fg(rank_col).add_modifier(Modifier::BOLD))).alignment(Alignment::Center));
    lines.push(Line::raw(""));
    lines.push(Line::from(Span::styled(&sep, Style::default().fg(Color::DarkGray))));
    lines.push(
        Line::from(Span::styled(
            format!(" Окно закроется через {} сек  (или нажмите [ESC]) ", remaining),
            Style::default().fg(Color::Gray),
        ))
        .alignment(Alignment::Center),
    );

    f.render_widget(Paragraph::new(lines), inner);
}
