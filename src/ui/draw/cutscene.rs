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

pub fn draw_cutscene(frame: &mut Frame, game: &Game, room: &Room, now: Instant) {
    let area = frame.area();
    if room.rh < MIN_H || room.rw < MIN_W {
        frame.render_widget(
            Paragraph::new("Окно слишком маленькое"),
            Rect::new(0, 0, area.width, 1),
        );
        return;
    }
    let Some(total) = game.scene.duration() else { return };

    let elapsed = now.duration_since(game.scene_start);
    let p = (elapsed.as_secs_f32() / total.as_secs_f32()).min(1.0);

    let Room { rx, ry, rw, rh, floor_y, left, right } = *room;
    let bottom = ry + rh - 1;
    let wall = Color::DarkGray;

    let buf = frame.buffer_mut();

    // небо со звёздами
    for y in ry + 1..floor_y {
        for x in left..=right {
            if hash(x as u32, y as u32) % 53 == 0 {
                buf[(x, y)].set_symbol("*").set_fg(Color::Rgb(130, 130, 160));
            }
        }
    }

    // тротуар и дорога
    for x in left..=right {
        buf[(x, floor_y)].set_symbol("#").set_fg(Color::Rgb(95, 95, 105));
        for y in floor_y + 1..bottom {
            buf[(x, y)].set_symbol("█").set_fg(Color::Rgb(30, 30, 30));
        }
    }

    // Артём идёт слева направо
    let step = (elapsed.as_millis() / 110) as usize % 4;
    let head = if step % 2 == 1 { "o" } else { "O" };
    let arms = [
        ["/", "|", "\\"],
        ["/", "|", "|"],
        ["/", "|", "\\"],
        ["|", "|", "\\"],
    ][step];
    let legs = ["/", "|", "\\", "|"][step];

    let start = left + 1;
    let end = right.saturating_sub(5).max(start);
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
    let caption = if p < 0.6 {
        "Сегодня вечером всё пошло не так..."
    } else {
        "Петровское, 815. Дом 10."
    };
    frame.render_widget(
        Paragraph::new(caption).centered(),
        Rect::new(0, 0, area.width, 1),
    );
    frame.render_widget(
        Paragraph::new("E — пропустить").centered().style(Color::DarkGray),
        Rect::new(0, area.height - 1, area.width, 1),
    );
}