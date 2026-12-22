use ratatui::{
    Frame,
    layout::Rect,
    style::{Color, Style},
    text::{Line, Span},
    widgets::Paragraph,
};
use std::time::Instant;
use crate::game::{near, near_npc, Game, Room};

pub fn draw_hud(frame: &mut Frame, game: &Game, room: &Room, now: Instant) {
    let area = frame.area();
    if area.height < 2 {
        return;
    }
    let bar = Style::new().bg(Color::Rgb(30, 30, 40)).fg(Color::Gray);
    let accent = Style::new().bg(Color::Rgb(30, 30, 40)).fg(Color::Rgb(255, 200, 90));

    // верхняя панель: название, место, позиция, время
    let secs = game.start.elapsed().as_secs();
    let pos = game.x - room.left as i32;
    let top = Line::from(vec![
        Span::styled(" Imust ", accent),
        Span::styled(
            format!(
                "│ Подъезд │ x: {:>3} │ время: {:02}:{:02}",
                pos,
                secs / 60,
                secs % 60
            ),
            bar,
        ),
    ]);
    frame.render_widget(
        Paragraph::new(top).style(bar),
        Rect::new(0, 0, area.width, 1),
    );

    // нижняя панель: подсказки и сообщение
    let mut spans = vec![
        Span::styled(" ←/→ A/D ", accent),
        Span::styled("двигаться  ", bar),
        Span::styled("E ", accent),
        Span::styled(
            if near(game, room).is_some() { "действие!  " } else { "действие  " },
            bar,
        ),
    ];
    if near_npc(game, room) {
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
