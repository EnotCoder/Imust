use std::time::Instant;

use ratatui::{
    Frame,
    buffer::Buffer,
    layout::Rect,
    style::Color,
    widgets::Paragraph,
};

use crate::game::{Game, Room, MIN_H, MIN_W};

type Sprite = &'static [(&'static str, Color)];

const GREEN: Color = Color::Rgb(40, 120, 55);
const DGREEN: Color = Color::Rgb(30, 85, 45);
const BROWN: Color = Color::Rgb(110, 75, 40);
const IRON: Color = Color::Rgb(110, 110, 120);
const LAMP: Color = Color::Rgb(255, 210, 100);
const RED: Color = Color::Rgb(170, 45, 45);
const DOOR: Color = Color::Rgb(130, 90, 50);

const TREE: Sprite = &[
    (" ▄█▄ ", GREEN),
    ("█████", GREEN),
    (" ▀█▀ ", GREEN),
    ("  █  ", BROWN),
    ("  █  ", BROWN),
];
const BENCH: Sprite = &[
    ("▀▀▀▀▀▀", BROWN),
    ("▄▄▄▄▄▄", BROWN),
    ("╨    ╨", IRON),
];
const LIGHT: Sprite = &[
    ("▄█▄", LAMP),
    (" ║ ", IRON),
    (" ║ ", IRON),
    (" ║ ", IRON),
    (" ║ ", IRON),
    ("═╩═", IRON),
];
const BUSH: Sprite = &[("▄█▄█▄", DGREEN), ("█████", DGREEN)];
const CAR: Sprite = &[
    ("  ▄▄▄▄  ", RED),
    ("▄██████▄", RED),
    ("▀O▀▀▀▀O▀", IRON),
];
const ENTRANCE: Sprite = &[
    ("╔═══╗", DOOR),
    ("║▓▓▓║", DOOR),
    ("║▓▓■║", DOOR),
    ("║▓▓▓║", DOOR),
];

struct Clip {
    x0: i32,
    x1: i32,
    y0: i32,
    y1: i32,
}

fn hash(a: u32, b: u32) -> u32 {
    let mut h = a
        .wrapping_mul(374_761_393)
        .wrapping_add(b.wrapping_mul(668_265_263));
    h = (h ^ (h >> 13)).wrapping_mul(1_274_126_177);
    h ^ (h >> 16)
}

fn put(buf: &mut Buffer, clip: &Clip, x: i32, y: i32, s: &str, c: Color) {
    if y < clip.y0 || y > clip.y1 {
        return;
    }
    for (i, ch) in s.chars().enumerate() {
        let cx = x + i as i32;
        if ch == ' ' || cx < clip.x0 || cx > clip.x1 {
            continue;
        }
        let mut tmp = [0u8; 4];
        buf[(cx as u16, y as u16)]
            .set_symbol(ch.encode_utf8(&mut tmp))
            .set_fg(c);
    }
}

// bottom — строка, на которой стоят "ноги" спрайта
fn put_sprite(buf: &mut Buffer, clip: &Clip, sprite: Sprite, x0: i32, bottom: i32) {
    let n = sprite.len() as i32;
    for (r, (row, col)) in sprite.iter().enumerate() {
        put(buf, clip, x0, bottom - n + 1 + r as i32, row, *col);
    }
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
    let (left, right) = (left as i32, right as i32);
    let floor = floor_y as i32;
    let top = ry as i32 + 1;
    let bot = ry as i32 + rh as i32 - 2;
    let clip = Clip { x0: left, x1: right, y0: top, y1: bot };

    let buf = frame.buffer_mut();

    // небо со звёздами
    for y in top..floor {
        for x in left..=right {
            if hash(x as u32, y as u32) % 53 == 0 {
                put(buf, &clip, x, y, "·", Color::Rgb(130, 130, 160));
            }
        }
    }

    // дома с окнами
    let max_h = floor - top;
    let mut bx = left;
    let mut i = 0u32;
    while bx <= right {
        let bw = 8 + (hash(i, 1) % 5) as i32;
        let bh = (4 + (hash(i, 2) % 7) as i32).min(max_h).max(2);
        for dy in 0..bh {
            for dx in 0..bw - 1 {
                let (x, y) = (bx + dx, floor - 1 - dy);
                let window = dx % 3 == 1 && dy % 2 == 1 && dy < bh - 1;
                if window {
                    let lit = hash(i * 31 + dx as u32, dy as u32) % 3 != 0;
                    let col = if lit {
                        Color::Rgb(240, 200, 90)
                    } else {
                        Color::Rgb(40, 50, 80)
                    };
                    put(buf, &clip, x, y, "▪", col);
                } else {
                    put(buf, &clip, x, y, "█", Color::Rgb(34, 34, 46));
                }
            }
        }
        bx += bw;
        i += 1;
    }

    // тротуар и бордюр
    for x in left..=right {
        put(buf, &clip, x, floor, "█", Color::Rgb(95, 95, 105));
        put(buf, &clip, x, floor + 1, "▓", Color::Rgb(70, 70, 80));
    }

    // дорога
    let road_top = floor + 2;
    let mid = road_top + (bot - road_top) / 2;
    for y in road_top..=bot {
        for x in left..=right {
            put(buf, &clip, x, y, "█", Color::Rgb(38, 38, 44));
        }
    }
    for x in left..=right {
        if (x - left) % 6 < 3 {
            put(buf, &clip, x, mid, "-", Color::Rgb(200, 200, 90));
        }
    }

    // пешеходный переход
    let cx0 = left + (right - left) / 2 - 5;
    for x in cx0..cx0 + 10 {
        if ((x - cx0) / 2) % 2 == 0 {
            for y in road_top..=bot {
                put(buf, &clip, x, y, "█", Color::Rgb(190, 190, 190));
            }
        }
    }

    // деревья, лавочки, фонари, кусты
    let decor: [(Sprite, i32); 9] = [
        (TREE, 6),
        (LIGHT, 18),
        (BENCH, 27),
        (TREE, 39),
        (BUSH, 50),
        (LIGHT, 60),
        (BENCH, 69),
        (TREE, 82),
        (LIGHT, 92),
    ];
    for (sprite, ox) in decor {
        let w = sprite[0].0.chars().count() as i32;
        put_sprite(buf, &clip, sprite, left + ox - w / 2, floor - 1);
    }

    // подъезд дома 10 справа
    let door_x = right - 7;
    put_sprite(buf, &clip, ENTRANCE, door_x, floor - 1);
    put(buf, &clip, door_x + 1, floor - 6, " 10 ", LAMP);

    // машина едет справа налево по верхней полосе
    let span = (right - left) + 10;
    let car_x = right - (elapsed.as_millis() as i32 / 18) % span;
    put_sprite(buf, &clip, CAR, car_x, mid - 1);

    // Артём идёт слева направо по нижней полосе
    let px = left + ((right - left - 2) as f32 * p) as i32;
    let legs = if (elapsed.as_millis() / 150) % 2 == 0 { "/ \\" } else { "| |" };
    let col = Color::Rgb(255, 235, 170);
    put(buf, &clip, px, bot - 2, " O ", col);
    put(buf, &clip, px, bot - 1, "/|\\", col);
    put(buf, &clip, px, bot, legs, col);

    // рамка как у комнаты
    let wall = Color::DarkGray;
    for fx in rx..rx + rw {
        buf[(fx, ry)].set_symbol("█").set_fg(wall);
        buf[(fx, ry + rh - 1)].set_symbol("█").set_fg(wall);
    }
    for fy in ry..ry + rh {
        buf[(rx, fy)].set_symbol("█").set_fg(wall);
        buf[(rx + rw - 1, fy)].set_symbol("█").set_fg(wall);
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