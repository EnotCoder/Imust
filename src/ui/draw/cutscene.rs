use std::time::Instant;

use ratatui::{
    Frame,
    layout::Rect,
    style::Color,
    widgets::Paragraph,
};

use crate::game::{Game, Room, MIN_H, MIN_W};

fn hash(a: u32, b: u32) -> u32 {
    let mut h = a
        .wrapping_mul(374_761_393)
        .wrapping_add(b.wrapping_mul(668_265_263));
    h = (h ^ (h >> 13)).wrapping_mul(1_274_126_177);
    h ^ (h >> 16)
}

// спрайт из строк, рисуется с левым верхним углом в (x, y)
fn draw_sprite(buf: &mut ratatui::buffer::Buffer, x: i32, y: u16, rows: &[(&str, Color)], left: u16, right: u16) {
    for (r, (row, col)) in rows.iter().enumerate() {
        for (c, ch) in row.chars().enumerate() {
            if ch == ' ' {
                continue;
            }
            let tx = x + c as i32;
            if tx < left as i32 || tx > right as i32 {
                continue;
            }
            let mut tmp = [0u8; 4];
            buf[(tx as u16, y + r as u16)]
                .set_symbol(ch.encode_utf8(&mut tmp))
                .set_fg(*col);
        }
    }
}

pub fn draw_cutscene(frame: &mut Frame, game: &Game, room: &Room, now: Instant) {
    let area = frame.area();
    if room.rh < MIN_H || room.rw < MIN_W {
        if area.height > 0 {
            frame.render_widget(
                Paragraph::new("Окно слишком маленькое"),
                Rect::new(0, 0, area.width, 1),
            );
        }
        return;
    }
    let Some(total) = game.scene.duration() else { return };

    let elapsed = now.duration_since(game.scene_start);
    let elapsed_ms = elapsed.as_millis();
    let total_ms = total.as_millis().max(1);
    let p = (elapsed_ms as f32 / total_ms as f32).min(1.0);

    let Room { rx, ry, rw, rh, floor_y, left, right } = *room;
    let bottom = ry + rh - 1;
    let wall = Color::DarkGray;

    let buf = frame.buffer_mut();

    // ночное небо
    let sky_bg = Color::Rgb(8, 10, 20);
    for y in ry + 1..floor_y {
        for x in left..=right {
            buf[(x, y)].set_symbol(" ").set_bg(sky_bg);
        }
    }

    // звёзды
    for y in ry + 1..floor_y {
        for x in left..=right {
            match hash(x as u32, y as u32) % 83 {
                0 => {
                    buf[(x, y)]
                        .set_symbol("*")
                        .set_fg(Color::Rgb(175, 180, 205))
                        .set_bg(sky_bg);
                }
                7 => {
                    buf[(x, y)]
                        .set_symbol("·")
                        .set_fg(Color::Rgb(105, 110, 140))
                        .set_bg(sky_bg);
                }
                _ => {}
            }
        }
    }

    // луна
    let moon_x = left + 5;
    let moon_y = ry + 2;
    if moon_x <= right && moon_y < floor_y {
        buf[(moon_x, moon_y)]
            .set_symbol("●")
            .set_fg(Color::Rgb(228, 222, 184))
            .set_bg(sky_bg);
    }

    // земля и трава
    for x in left..=right {
        buf[(x, floor_y)]
            .set_symbol("▀")
            .set_fg(Color::Rgb(58, 86, 60))
            .set_bg(Color::Rgb(16, 18, 20));
        for y in floor_y + 1..bottom {
            buf[(x, y)]
                .set_symbol("█")
                .set_fg(Color::Rgb(22, 25, 22));
        }
    }

    // несколько кустов
    let bush_top = Color::Rgb(62, 108, 68);
    let bush_body = Color::Rgb(44, 82, 52);
    let bush = [
        (" *@8@* ", bush_top),
        ("*#####*", bush_body),
    ];
    for ox in [rw / 8, rw * 3 / 10, rw * 4 / 5] {
        let bx = (left as i32 + ox as i32).min(right as i32 - 6).max(left as i32);
        draw_sprite(buf, bx, floor_y - 2, &bush, left, right);
    }

    // одна лавочка
    let bench = [
        ("_______", Color::Rgb(116, 82, 52)),
        ("█     █", Color::Rgb(84, 60, 40)),
    ];
    let bench_x = (left as i32 + (rw / 2) as i32 + 4)
        .min(right as i32 - 6)
        .max(left as i32);
    draw_sprite(buf, bench_x, floor_y - 2, &bench, left, right);

    // герой идёт слева направо
    let step = (elapsed_ms / 110) as usize % 4;
    let head = if step % 2 == 1 { "o" } else { "O" };
    let arms = [
        ["/", "|", "\\"],
        ["/", "|", "|"],
        ["/", "|", "\\"],
        ["|", "|", "\\"],
    ][step];
    let legs = ["/", "|", "\\", "|"][step];

    let start = left + 2;
    let end = right.saturating_sub(7).max(start);
    let px = start + ((end - start) as f32 * p) as u16;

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
    for x in rx..rx + rw {
        buf[(x, ry)].set_symbol("█").set_fg(wall);
        buf[(x, bottom)].set_symbol("█").set_fg(wall);
    }
    for y in ry..ry + rh {
        buf[(rx, y)].set_symbol("█").set_fg(wall);
        buf[(rx + rw - 1, y)].set_symbol("█").set_fg(wall);
    }

    // титры сверху, подсказка снизу
    let caption = if p < 0.32 {
        "Петровское, 815. Дом 10."
    } else if p < 0.68 {
        "Поздний вечер. Двор тихий…"
    } else {
        "Сегодня вечером всё пошло не так…"
    };
    frame.render_widget(
        Paragraph::new(caption)
            .centered()
            .style(Color::Rgb(228, 220, 196)),
        Rect::new(0, 0, area.width, 1),
    );
    frame.render_widget(
        Paragraph::new("E / Enter — пропустить")
            .centered()
            .style(Color::DarkGray),
        Rect::new(0, area.height - 1, area.width, 1),
    );
}
