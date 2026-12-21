use std::time::Instant;

use ratatui::{
    Frame,
    buffer::Cell,
    style::Color,
};

use crate::game::Game;

fn hash(a: u32, b: u32) -> u32 {
    let mut h = a
        .wrapping_mul(374_761_393)
        .wrapping_add(b.wrapping_mul(668_265_263));
    h = (h ^ (h >> 13)).wrapping_mul(1_274_126_177);
    h ^ (h >> 16)
}

fn cover(cell: &mut Cell, x: u16, y: u16, tick: u32) {
    let dark = Color::Rgb(4, 6, 11);
    cell.set_symbol("█").set_fg(dark).set_bg(dark);
    match hash(x as u32, y as u32 + tick % 997) % 29 {
        0 => {
            cell.set_symbol("░").set_fg(Color::Rgb(26, 34, 50));
        }
        1 => {
            cell.set_symbol("·").set_fg(Color::Rgb(54, 66, 92));
        }
        2 => {
            cell.set_symbol("▒").set_fg(Color::Rgb(18, 24, 36));
        }
        _ => {}
    }
}

fn band(cell: &mut Cell, d: f32) {
    if d < 1.0 {
        cell.set_symbol("█")
            .set_fg(Color::Rgb(255, 228, 150))
            .set_bg(Color::Rgb(24, 18, 8));
    } else if d < 2.0 {
        cell.set_symbol("▓")
            .set_fg(Color::Rgb(240, 184, 96))
            .set_bg(Color::Rgb(18, 14, 8));
    } else if d < 3.0 {
        cell.set_symbol("▒")
            .set_fg(Color::Rgb(140, 108, 66))
            .set_bg(Color::Rgb(10, 9, 8));
    } else {
        cell.set_symbol("░")
            .set_fg(Color::Rgb(66, 62, 60))
            .set_bg(Color::Rgb(4, 6, 11));
    }
}

pub fn draw_transition(frame: &mut Frame, game: &Game, now: Instant) {
    let Some(tr) = game.transition else { return };
    let elapsed = now.duration_since(tr.start);
    let total = tr.duration.as_millis().max(1) as f32;
    let p = (elapsed.as_millis() as f32 / total).clamp(0.0, 1.0);

    let area = frame.area();
    if area.width == 0 || area.height == 0 {
        return;
    }

    let max_d = (area.width + area.height) as f32 - 2.0;
    let tick = (elapsed.as_millis() / 55) as u32;
    let covering = p < 0.5;
    let q = if covering {
        (p / 0.5).clamp(0.0, 1.0)
    } else {
        ((p - 0.5) / 0.5).clamp(0.0, 1.0)
    };

    let buf = frame.buffer_mut();
    for y in area.top()..area.bottom() {
        for x in area.left()..area.right() {
            let diag = (x - area.left()) as f32 + (y - area.top()) as f32;
            let cell = &mut buf[(x, y)];

            if covering {
                // первая половина: экран закрывается диагональной волной
                let edge = q * (max_d + 12.0) - 4.0;
                if diag <= edge - 4.0 {
                    cover(cell, x, y, tick);
                } else if diag <= edge {
                    band(cell, edge - diag);
                }
            } else {
                // вторая половина: новая сцена проявляется из темноты
                let edge = q * (max_d + 12.0) - 8.0;
                if diag <= edge {
                    // уже открыто — не трогаем новую сцену
                } else if diag <= edge + 4.0 {
                    band(cell, diag - edge);
                } else {
                    cover(cell, x, y, tick);
                }
            }
        }
    }
}
