use std::time::Instant;

use ratatui::{
    Frame,
    layout::Rect,
    style::{Color, Modifier, Style},
    text::{Line, Span, Text},
    widgets::Paragraph,
};

use crate::game::{Game, Room, MIN_H, MIN_W};

const RED: Color = Color::Rgb(139, 0, 0);
const WHITE: Color = Color::Rgb(255, 255, 255);
const BG: Color = Color::Rgb(0, 0, 0);

fn bold(color: Color) -> Style {
    Style::new().fg(color).add_modifier(Modifier::BOLD)
}

pub fn draw_menu(frame: &mut Frame, game: &Game, room: &Room, now: Instant) {
    if room.rh < MIN_H || room.rw < MIN_W {
        let area = frame.area();
        if area.height > 2 {
            frame.render_widget(
                Paragraph::new("Окно слишком маленькое"),
                Rect::new(0, 1, area.width, 1),
            );
        }
        return;
    }

    let Room { rx, ry, rw, rh, .. } = *room;
    let bottom = ry + rh - 1;
    let inner_w = rw.saturating_sub(2);

    // фон и рамка как в остальных сценах
    let buf = frame.buffer_mut();
    for y in ry..=bottom {
        for x in rx..rx + rw {
            let cell = &mut buf[(x, y)];
            if y == ry || y == bottom || x == rx || x == rx + rw - 1 {
                cell.set_symbol("█").set_fg(Color::DarkGray).set_bg(Color::Reset);
            } else {
                cell.set_symbol(" ").set_bg(BG);
            }
        }
    }

    let anim = now.duration_since(game.scene_start).as_millis();
    let cursor = if (anim / 500) % 2 == 0 { "█" } else { " " };

    // логотип как в img/logo.svg
    let full = inner_w >= 48 && rh >= 18;
    let mut lines: Vec<Line> = Vec::new();

    if full {
        lines.push(Line::from(Span::styled(
            "+------------------------------------------+",
            bold(RED),
        )));
        lines.push(Line::from(vec![
            Span::styled("|", bold(RED)),
            Span::styled(" root@horror:~# ./run                     ", bold(WHITE)),
            Span::styled("|", bold(RED)),
        ]));
        lines.push(Line::from(Span::styled(
            "+------------------------------------------+",
            bold(RED),
        )));
        lines.push(Line::from(""));
        lines.push(Line::from(Span::styled("> I must", bold(WHITE))));
        lines.push(Line::from(vec![
            Span::styled("> do it", bold(WHITE)),
            Span::styled(cursor, bold(WHITE)),
        ]));
        lines.push(Line::from(""));
        lines.push(Line::from(Span::styled(
            "[##########..........] 50%  ERR 0xDEAD",
            bold(RED),
        )));
        lines.push(Line::from(Span::styled(
            "/!\\ /!\\ /!\\ ... _ ... SIGKILL ... /!\\",
            bold(WHITE),
        )));
    } else {
        lines.push(Line::from(Span::styled("> I must", bold(WHITE))));
        lines.push(Line::from(vec![
            Span::styled("> do it", bold(WHITE)),
            Span::styled(cursor, bold(WHITE)),
        ]));
    }

    lines.push(Line::from(""));
    lines.push(Line::from(vec![
        Span::styled(
            "Enter",
            Style::new()
                .fg(RED)
                .add_modifier(Modifier::BOLD),
        ),
        Span::styled(" — начать игру", Style::new().fg(Color::Rgb(190, 190, 200))),
    ]));

    let total = lines.len() as u16;
    let inner_h = rh.saturating_sub(2);
    let start_y = ry + 1 + inner_h.saturating_sub(total) / 2;
    let max_h = bottom.saturating_sub(start_y);
    frame.render_widget(
        Paragraph::new(Text::from(lines)).centered(),
        Rect::new(rx + 1, start_y, inner_w, total.min(max_h)),
    );
}
