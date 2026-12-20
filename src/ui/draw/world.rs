use std::time::{Duration, Instant};

use ratatui::{
    Frame,
    layout::Rect,
    style::Color,
    widgets::Paragraph,
};

use crate::game::{Game, Room, MIN_H, MIN_W};
use super::sprites::sprite;
use super::hub::draw_hud;



pub fn draw(frame: &mut Frame, game: &Game, room: &Room, now: Instant) {
    if game.scene.is_cutscene() {
        super::cutscene::draw_cutscene(frame, game, room, now);
        return;
    }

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
        buf[(fx, floor_y)].set_symbol("#").set_fg(Color::Rgb(50, 50, 50));

        for fy in floor_y + 1..bottom {
            buf[(fx, fy)]
                .set_symbol("█")
                .set_fg(Color::Rgb(30, 30, 30));
        }
    }

    // каменный потолок
    let ceiling_y = floor_y.saturating_sub(8); // высота прохода 8 клеток
    let top = ry;                              // верх области

    for fx in left..=right {
        // линия потолка
        buf[(fx, ceiling_y)].set_symbol("#").set_fg(Color::Rgb(50, 50, 50));

        // заливка над потолком, от верха области до линии потолка
        for fy in top..ceiling_y {
            buf[(fx, fy)]
                .set_symbol("█")
                .set_fg(Color::Rgb(30, 30, 30));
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