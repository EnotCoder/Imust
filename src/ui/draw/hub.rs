use ratatui::{
    Frame,
    layout::Rect,
    style::{Color, Style},
    text::{Line, Span},
    widgets::Paragraph,
};
use std::time::Instant;
use crate::game::{Game, Room, near, near_npc, near_spot};

pub fn draw_hud(frame: &mut Frame, game: &Game, room: &Room, now: Instant) {
    let area = frame.area();
    if area.height < 2 {
        return;
    }
    let bar = Style::new().bg(Color::Rgb(30, 30, 40)).fg(Color::Gray);
    let accent = Style::new().bg(Color::Rgb(30, 30, 40)).fg(Color::Rgb(255, 200, 90));
    let dim = Style::new().bg(Color::Rgb(30, 30, 40)).fg(Color::Rgb(170, 178, 196));

    // верхняя панель: название, акт, комната, инвентарь, позиция, время
    let secs = game.start.elapsed().as_secs();
    let pos = if game.scene.location().is_some() {
        game.x
    } else {
        game.x - room.left as i32
    };
    let act = match game.scene.act() {
        Some(a) => format!("Акт {}. {} │ {} │ ", a.number(), a.title(), game.scene.title()),
        None => String::new(),
    };
    let bag = if game.inventory.is_empty() {
        String::new()
    } else {
        let items: String = game.inventory.iter().map(|i| i.glyph()).collect();
        format!("инвентарь: {} │ ", items)
    };
    let top = Line::from(vec![
        Span::styled(" Imust ", accent),
        Span::styled(
            format!("│ {act}{bag}x: {:>3} │ время: {:02}:{:02}", pos, secs / 60, secs % 60),
            bar,
        ),
    ]);
    frame.render_widget(
        Paragraph::new(top).style(bar),
        Rect::new(0, 0, area.width, 1),
    );

    // нижняя панель: подсказки, цель взаимодействия и сообщение
    let spot = game
        .scene
        .location()
        .and_then(|loc| near_spot(game).map(|i| loc.spots[i].label));
    let can_interact = spot.is_some() || (game.scene.location().is_none() && near(game, room).is_some());
    let mut spans = vec![
        Span::styled(" ←/→ A/D ", accent),
        Span::styled("двигаться  ", bar),
        Span::styled("E ", accent),
        Span::styled(if can_interact { "действие!  " } else { "действие  " }, bar),
    ];
    if let Some(label) = spot {
        spans.push(Span::styled(format!("[{}]  ", label), dim));
    }
    spans.push(Span::styled("I ", accent));
    spans.push(Span::styled("инвентарь  ", bar));
    if game.scene == crate::game::Scene::Floors && near_npc(game, room) {
        spans.push(Span::styled("S ", accent));
        spans.push(Span::styled("сказать  ", bar));
    }
    spans.push(Span::styled("Q/Esc ", accent));
    spans.push(Span::styled("выход", bar));
    if now < game.msg_until && !game.msg.is_empty() {
        spans.push(Span::styled("  │ ", bar));
        spans.push(Span::styled(game.msg.clone(), accent));
    }
    frame.render_widget(
        Paragraph::new(Line::from(spans)).style(bar),
        Rect::new(0, area.height - 1, area.width, 1),
    );
}
