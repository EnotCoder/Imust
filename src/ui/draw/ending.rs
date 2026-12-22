use std::time::Instant;

use ratatui::{
    Frame,
    buffer::Buffer,
    layout::Rect,
    style::{Color, Style},
};

use crate::game::{Game, Scene};

const BG: Color = Color::Rgb(4, 5, 9);

fn glyph(c: char) -> Option<[&'static str; 5]> {
    Some(match c {
        'T' => ["████", " ██ ", " ██ ", " ██ ", " ██ "],
        'O' => ["████", "█  █", "█  █", "█  █", "████"],
        'B' => ["███ ", "█  █", "███ ", "█  █", "███ "],
        'E' => ["████", "█   ", "███ ", "█   ", "████"],
        'C' => ["████", "█   ", "█   ", "█   ", "████"],
        'N' => ["█  █", "██ █", "█ ██", "█  █", "█  █"],
        'I' => ["████", " ██ ", " ██ ", " ██ ", "████"],
        'U' => ["█  █", "█  █", "█  █", "█  █", "████"],
        'D' => ["███ ", "█  █", "█  █", "█  █", "███ "],
        _ => return None,
    })
}

fn big_rows(text: &str) -> Vec<String> {
    let mut rows = vec![String::new(); 5];
    let mut started = false;
    for c in text.chars() {
        if c == ' ' {
            if started {
                for r in rows.iter_mut() {
                    r.push_str("  ");
                }
            }
            continue;
        }
        let Some(g) = glyph(c) else { continue };
        if started {
            for r in rows.iter_mut() {
                r.push(' ');
            }
        }
        started = true;
        for (i, row) in g.iter().enumerate() {
            rows[i].push_str(row);
        }
    }
    rows
}

fn mix(a: (u8, u8, u8), b: (u8, u8, u8), t: f32) -> Color {
    let f = |x: u8, y: u8| -> u8 {
        (x as f32 + (y as f32 - x as f32) * t)
            .round()
            .clamp(0.0, 255.0) as u8
    };
    Color::Rgb(f(a.0, b.0), f(a.1, b.1), f(a.2, b.2))
}

fn clear(buf: &mut Buffer, area: Rect) {
    for y in area.top()..area.bottom() {
        for x in area.left()..area.right() {
            buf[(x, y)].reset();
            buf[(x, y)].set_symbol(" ").set_bg(BG);
        }
    }
}

fn put_at(buf: &mut Buffer, area: Rect, x: u16, y: u16, text: &str, color: Color) {
    if y < area.top() || y >= area.bottom() || x >= area.right() {
        return;
    }
    let max = area.right().saturating_sub(x) as usize;
    buf.set_stringn(
        x,
        y,
        text,
        max,
        Style::new().fg(color).bg(BG),
    );
}

fn put_centered(buf: &mut Buffer, area: Rect, y: u16, text: &str, color: Color, dx: u16) {
    if y < area.top() || y >= area.bottom() {
        return;
    }
    let w = text.chars().count() as u16;
    let x = area.left() + area.width.saturating_sub(w) / 2 + dx;
    put_at(buf, area, x, y, text, color);
}

pub fn draw_ending(frame: &mut Frame, game: &Game, now: Instant) {
    if game.scene != Scene::Ending {
        return;
    }
    let area = frame.area();
    if area.width == 0 || area.height == 0 {
        return;
    }

    let elapsed_ms = now.duration_since(game.scene_start).as_millis() as u64;
    let t = (elapsed_ms as f32 / 900.0).clamp(0.0, 1.0);
    let ease = 1.0 - (1.0 - t) * (1.0 - t);
    let blink = (elapsed_ms / 500) % 2 == 0;

    let prompt = if area.width >= 36 {
        "Нажмите Enter, чтобы выйти из игры"
    } else if area.width >= 22 {
        "Enter — выйти из игры"
    } else {
        "Enter — выход"
    };

    let buf = frame.buffer_mut();
    clear(buf, area);

    let prompt_color = if ease < 1.0 {
        mix((60, 45, 20), (170, 130, 60), ease)
    } else if blink {
        Color::Rgb(255, 200, 90)
    } else {
        Color::Rgb(150, 110, 50)
    };

    // маленький терминал — простой текстовый вариант
    if area.width < 72 || area.height < 14 {
        let title_color = mix((90, 60, 40), (255, 232, 188), ease);
        let lines = ["TO BE CONTINUED", "К О Н Е Ц", prompt];
        let top = area.top() + area.height.saturating_sub(3) / 2;
        put_centered(buf, area, top, lines[0], title_color, 0);
        put_centered(
            buf,
            area,
            top + 1,
            lines[1],
            mix((70, 74, 88), (200, 200, 212), ease),
            0,
        );
        put_centered(buf, area, top + 2, lines[2], prompt_color, 0);
        return;
    }

    let rows = big_rows("TO BE CONTINUED");
    let block_h = 10u16;
    let top = area.top() + area.height.saturating_sub(block_h) / 2;

    let shadow = mix((16, 4, 4), (86, 14, 14), ease);
    let main = mix((78, 46, 28), (255, 232, 188), ease);

    for (i, row) in rows.iter().enumerate() {
        let y = top + i as u16;
        put_centered(buf, area, y + 1, row, shadow, 1);
        put_centered(buf, area, y, row, main, 0);
    }

    put_centered(
        buf,
        area,
        top + 7,
        "К О Н Е Ц",
        mix((70, 74, 88), (200, 200, 212), ease),
        0,
    );
    put_centered(buf, area, top + 9, prompt, prompt_color, 0);
}
