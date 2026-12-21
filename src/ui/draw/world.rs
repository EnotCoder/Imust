use std::time::{Duration, Instant};

use ratatui::{
    Frame,
    layout::Rect,
    style::Color,
    widgets::Paragraph,
};

use crate::game::{Game, Room, Scene, MIN_H, MIN_W};
use super::sprites::sprite;
use super::hub::draw_hud;

pub fn draw(frame: &mut Frame, game: &Game, room: &Room, now: Instant) {
    if game.scene == Scene::Menu {
        super::menu::draw_menu(frame, game, room, now);
        return;
    }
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

    draw_entrance(frame, game, room, now);
}

fn draw_entrance(frame: &mut Frame, game: &Game, room: &Room, now: Instant) {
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
    let bottom = ry + rh - 1;
    let ceiling_y = floor_y.saturating_sub(8);

    let buf = frame.buffer_mut();

    // тёмный потолок
    for y in ry..ceiling_y {
        for x in left..=right {
            buf[(x, y)]
                .set_symbol("█")
                .set_fg(Color::Rgb(10, 10, 10));
        }
    }

    // стены одним тёмно-серым цветом
    let wall = Color::Rgb(20, 20, 20);
    for x in left..=right {
        buf[(x, ceiling_y)]
            .set_symbol("█")
            .set_fg(Color::Rgb(50, 50, 50));
        for y in ceiling_y + 1..floor_y {
            buf[(x, y)].set_symbol(" ").set_bg(wall);
        }
    }

    // лампы на проводах
    let elapsed_ms = t.as_millis();
    for (i, ox) in [rw / 3, rw * 2 / 3].into_iter().enumerate() {
        let lx = left + ox;
        if lx <= left || lx >= right {
            continue;
        }
        let on = (elapsed_ms / 110 + i as u128 * 7) % 19 != 0;
        let ly = (ceiling_y + 3).min(floor_y - 1);
        for y in ceiling_y + 1..ly {
            buf[(lx, y)]
                .set_symbol("│")
                .set_fg(Color::Rgb(40, 42, 46));
        }
        let (sym, col) = if on {
            ("●", Color::Rgb(255, 221, 140))
        } else {
            ("○", Color::Rgb(90, 92, 96))
        };
        buf[(lx, ly)].set_symbol(sym).set_fg(col);
    }

    // номер дома на стене
    let gy = (ceiling_y + 2).min(floor_y - 1);
    let mut cx = left as i32 + 70;
    for ch in "815".chars() {
        if cx >= left as i32 && cx <= right as i32 {
            let mut tmp = [0u8; 4];
            buf[(cx as u16, gy)]
                .set_symbol(ch.encode_utf8(&mut tmp))
                .set_fg(Color::Rgb(120, 124, 130));
        }
        cx += 1;
    }

    // пол
    for x in left..=right {
        buf[(x, floor_y)]
            .set_symbol("█")
            .set_fg(Color::Rgb(50, 50, 50))
            .set_bg(Color::Rgb(24, 24, 26));
        for y in floor_y + 1..bottom {
            buf[(x, y)]
                .set_symbol("█")
                .set_fg(Color::Rgb(10, 10, 10));
        }
    }

    // объекты
    let tick = t.as_millis() / 200;
    for o in &game.objs {
        let cx = left as i32 + o.ox;
        if cx - 1 < left as i32 || cx + 3 > right as i32 {
            continue; // не помещается в окно
        }
        let (rows, color, lift) = sprite(o, tick);
        let y0 = floor_y.saturating_sub(rows.len() as u16 + lift);
        for (r, row) in rows.iter().enumerate() {
            for (c, ch) in row.chars().enumerate() {
                if ch == ' ' {
                    continue;
                }
                let tx = cx - 1 + c as i32;
                let ty = y0 + r as u16;
                if tx < left as i32 || tx > right as i32 || ty <= ceiling_y || ty >= floor_y {
                    continue;
                }
                let mut tmp = [0u8; 4];
                buf[(tx as u16, ty)]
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
        buf[(d.x as u16, floor_y - dy)]
            .set_symbol(sym)
            .set_fg(color);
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

    // рамка комнаты
    let frame_color = Color::DarkGray;
    for x in rx..rx + rw {
        buf[(x, ry)].set_symbol("█").set_fg(frame_color);
        buf[(x, bottom)].set_symbol("█").set_fg(frame_color);
    }
    for y in ry..ry + rh {
        buf[(rx, y)].set_symbol("█").set_fg(frame_color);
        buf[(rx + rw - 1, y)].set_symbol("█").set_fg(frame_color);
    }
}
