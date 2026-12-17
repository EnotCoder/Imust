use std::time::{Duration, Instant};

use ratatui::{
    Frame,
    layout::Rect,
    style::{Color, Style},
    text::{Line, Span},
    widgets::Paragraph,
};

use crate::Room;
use crate::MIN_W;
use crate::MIN_H;
use crate::Game;
use crate::near;
use crate::Kind;
use crate::Obj;

// картинка объекта: строки (по 3 символа), цвет, насколько поднять над полом
pub fn sprite(o: &Obj, tick: u128) -> (&'static [&'static str], Color, u16) {
    match o.kind {
        Kind::Crate => {
            let c = Color::Rgb(150, 105, 60);
            if o.open {
                (&["┏ ┓", "┣ ┫"], c, 0)
            } else {
                (&["┏━┓", "┣@┫"], c, 0)
            }
        }
        Kind::Door => {
            if o.open {
                (&["╔═══╗", "║...║", "║...║", "║...║"], Color::Rgb(80, 55, 30), 0)
            } else {
                (&["╔═══╗", "║▓▓▓║", "║▓▓■║", "║▓▓▓║"], Color::Rgb(130, 90, 50), 0)
            }
        }
        Kind::Torch => {
            if tick % 2 == 0 {
                (&[" ^ ", " ╽ "], Color::Rgb(255, 160, 40), 2)
            } else {
                (&[" * ", " ╽ "], Color::Rgb(255, 200, 70), 2)
            }
        }
    }
}

pub fn draw_hud(frame: &mut Frame, game: &Game, room: &Room, now: Instant) {
    let area = frame.area();
    if area.height < 2 {
        return;
    }
    let bar = Style::new().bg(Color::Rgb(30, 30, 40)).fg(Color::Gray);
    let accent = Style::new().bg(Color::Rgb(30, 30, 40)).fg(Color::Rgb(255, 200, 90));

    // верхняя панель: название, позиция, монеты, время
    let secs = game.start.elapsed().as_secs();
    let pos = game.x - room.left as i32;
    let top = Line::from(vec![
        Span::styled(" Imust ", accent),
        Span::styled(
            format!(
                "│ x: {:>3} │ время: {:02}:{:02}",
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
        Span::styled("Q/Esc ", accent),
        Span::styled("выход", bar),
    ];
    if now < game.msg_until && !game.msg.is_empty() {
        spans.push(Span::styled("  │ ", bar));
        spans.push(Span::styled(game.msg.clone(), accent));
    }
    frame.render_widget(
        Paragraph::new(Line::from(spans)).style(bar),
        Rect::new(0, area.height - 1, area.width, 1),
    );
}

pub fn draw(frame: &mut Frame, game: &Game, room: &Room, now: Instant) {
    draw_hud(frame, game, room, now);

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

    let t = game.start.elapsed();
    let moving = now.duration_since(game.last_move) < Duration::from_millis(500);
    let step = (t.as_millis() / 110) as usize % 4;

    let (head, arms, legs) = if moving {
        (
            if step % 2 == 1 { "o" } else { "O" },
            [
                ["/", "|", "\\"],
                ["/", "|", "|"],
                ["/", "|", "\\"],
                ["|", "|", "\\"],
            ][step],
            ["/", "|", "\\", "|"][step],
        )
    } else {
        (
            if (t.as_millis() / 700) % 2 == 0 { "O" } else { "o" },
            ["/", "|", "\\"],
            "Π",
        )
    };

    let Room { rx, ry, rw, rh, floor_y, left, right } = *room;
    let buf = frame.buffer_mut();
    let wall = Color::DarkGray;

    // каменный пол
    let bottom = ry + rh - 1;

    for fx in left..=right {
        buf[(fx, floor_y)].set_symbol("#").set_fg(Color::Rgb(50, 50, 58));

        for fy in floor_y + 1..bottom {
            buf[(fx, fy)]
                .set_symbol("█")
                .set_fg(Color::Rgb(30, 30, 38));
        }
    }

    // стены
    for fx in rx..rx + rw {
        buf[(fx, ry)].set_symbol("█").set_fg(wall);
        buf[(fx, ry + rh - 1)].set_symbol("█").set_fg(wall);
    }
    for fy in ry..ry + rh {
        buf[(rx, fy)].set_symbol("█").set_fg(wall);
        buf[(rx + rw - 1, fy)].set_symbol("█").set_fg(wall);
    }

    // объекты
    let tick = t.as_millis() / 200;
    for o in &game.objs {
        let cx = left as i32 + o.ox;
        if cx - 1 < left as i32 || cx + 1 > right as i32 {
            continue; // не помещается в окно
        }
        let (rows, color, lift) = sprite(o, tick);
        let y0 = floor_y - rows.len() as u16 - lift;
        for (r, row) in rows.iter().enumerate() {
            for (c, ch) in row.chars().enumerate() {
                if ch == ' ' {
                    continue;
                }
                let mut tmp = [0u8; 4];
                buf[((cx - 1) as u16 + c as u16, y0 + r as u16)]
                    .set_symbol(ch.encode_utf8(&mut tmp))
                    .set_fg(color);
            }
        }
    }

    // пыль
    for d in &game.dust {
        if d.x < left as i32 || d.x > right as i32 {
            continue;
        }
        let age = now.duration_since(d.born).as_millis();
        let (sym, color, dy) = if age < 130 {
            ("•", Color::Gray, 1)
        } else if age < 260 {
            ("∙", Color::Gray, 1)
        } else {
            ("·", Color::DarkGray, 2)
        };
        buf[(d.x as u16, floor_y - dy)].set_symbol(sym).set_fg(color);
    }

    // игрок (рисуется поверх объектов)
    let px = game.x as u16;
    buf[(px, floor_y - 3)]
        .set_symbol(head)
        .set_fg(Color::Rgb(255, 220, 180));
    for (i, s) in arms.iter().enumerate() {
        buf[(px + i as u16 - 1, floor_y - 2)]
            .set_symbol(s)
            .set_fg(Color::Rgb(150, 150, 150));
    }
    buf[(px, floor_y - 1)]
        .set_symbol(legs)
        .set_fg(Color::Rgb(90, 140, 255));
}