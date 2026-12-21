use std::time::Instant;

use ratatui::{
    Frame,
    layout::Rect,
    style::{Color, Modifier, Style},
    text::{Line, Span, Text},
    widgets::Paragraph,
};

use crate::game::{Game, Room, MENU_ITEMS, MIN_H, MIN_W};

const TITLE: [&str; 6] = [
    " ██╗███╗   ███╗██╗   ██╗███████╗████████╗",
    " ██║████╗ ████║██║   ██║██╔════╝╚══██╔══╝",
    " ██║██╔████╔██║██║   ██║███████╗   ██║   ",
    " ██║██║╚██╔╝██║██║   ██║╚════██║   ██║   ",
    " ██║██║ ╚═╝ ██║╚██████╔╝███████║   ██║   ",
    " ╚═╝╚═╝     ╚═╝ ╚═════╝ ╚══════╝   ╚═╝   ",
];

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
                cell.set_symbol(" ").set_bg(Color::Rgb(10, 12, 18));
            }
        }
    }

    let full = inner_w >= TITLE[0].chars().count() as u16 + 4 && rh >= 18;
    let mut lines: Vec<Line> = Vec::new();

    if full {
        let shades = [
            Color::Rgb(255, 214, 120),
            Color::Rgb(250, 190, 96),
            Color::Rgb(238, 166, 80),
            Color::Rgb(216, 142, 74),
            Color::Rgb(188, 120, 74),
            Color::Rgb(156, 102, 78),
        ];
        for (row, shade) in TITLE.iter().zip(shades) {
            lines.push(Line::from(Span::styled(
                *row,
                Style::new().fg(shade).add_modifier(Modifier::BOLD),
            )));
        }
    } else {
        lines.push(Line::from(Span::styled(
            "I M U S T",
            Style::new()
                .fg(Color::Rgb(255, 205, 100))
                .add_modifier(Modifier::BOLD),
        )));
    }

    lines.push(Line::from(""));
    lines.push(Line::from(Span::styled(
        "терминальная история",
        Style::new().fg(Color::Rgb(130, 135, 150)),
    )));
    lines.push(Line::from(""));
    if full {
        lines.push(Line::from(""));
    }

    let tick = now.duration_since(game.scene_start).as_millis() / 450;
    for (i, item) in MENU_ITEMS.iter().enumerate() {
        if i == game.menu_index {
            let arrow = if tick % 2 == 0 { "»" } else { ">" };
            lines.push(Line::from(vec![
                Span::styled(
                    format!("{} ", arrow),
                    Style::new().fg(Color::Rgb(255, 200, 90)),
                ),
                Span::styled(
                    *item,
                    Style::new()
                        .fg(Color::Rgb(255, 228, 165))
                        .add_modifier(Modifier::BOLD),
                ),
            ]));
        } else {
            lines.push(Line::from(Span::styled(
                format!("  {}", item),
                Style::new().fg(Color::Rgb(140, 145, 160)),
            )));
        }
    }

    lines.push(Line::from(""));
    lines.push(Line::from(Span::styled(
        "Петровское, 815 · Дом 10",
        Style::new().fg(Color::Rgb(72, 78, 94)),
    )));
    lines.push(Line::from(""));
    lines.push(Line::from(vec![
        Span::styled("↑/↓ ", Style::new().fg(Color::Rgb(255, 200, 90))),
        Span::styled("выбор   ", Style::new().fg(Color::Gray)),
        Span::styled("Enter ", Style::new().fg(Color::Rgb(255, 200, 90))),
        Span::styled("подтвердить   ", Style::new().fg(Color::Gray)),
        Span::styled("Q ", Style::new().fg(Color::Rgb(255, 200, 90))),
        Span::styled("выход", Style::new().fg(Color::Gray)),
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
