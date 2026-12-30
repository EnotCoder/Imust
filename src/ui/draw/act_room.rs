use std::time::{Duration, Instant};


use ratatui::{Frame, buffer::Buffer, style::Color, style::Style};


use crate::game::{Figure, Game, Room, MAP_COLS, MAP_ROWS, near_spot};
use super::sprites::player_pose;


const NIGHT: Color = Color::Rgb(8, 10, 20);
const HALL: Color = Color::Rgb(7, 8, 12);


fn hash(a: u32, b: u32) -> u32 {
    let mut h = a
        .wrapping_mul(374_761_393)
        .wrapping_add(b.wrapping_mul(668_265_263));
    h = (h ^ (h >> 13)).wrapping_mul(1_274_126_177);
    h ^ (h >> 16)
}


fn mix(a: Color, b: Color, t: f32) -> Color {
    let (Color::Rgb(ar, ag, ab), Color::Rgb(br, bg, bb)) = (a, b) else {
        return a;
    };
    let f = |x: u8, y: u8| -> u8 {
        (x as f32 + (y as f32 - x as f32) * t)
            .round()
            .clamp(0.0, 255.0) as u8
    };
    Color::Rgb(f(ar, br), f(ag, bg), f(ab, bb))
}


fn put(buf: &mut Buffer, x: u16, y: u16, ch: char, fg: Color, bg: Color) {
    let mut tmp = [0u8; 4];
    buf[(x, y)]
        .set_symbol(ch.encode_utf8(&mut tmp))
        .set_fg(fg)
        .set_bg(bg);
}


fn color_of(ch: char, row: usize, col: i32, outdoor: bool, elapsed_ms: u128) -> Color {
    match ch {
        '█' => {
            if row == 0 || row == MAP_ROWS - 1 || col == 0 || col == MAP_COLS - 1 {
                Color::Rgb(42, 44, 54)
            } else {
                Color::Rgb(80, 66, 54) // полотна дверей
            }
        }
        '▒' => Color::Rgb(126, 98, 58), // ковёр у консьержки
        '●' => {
            if (elapsed_ms / 130) % 17 == 0 {
                Color::Rgb(110, 100, 85)
            } else {
                Color::Rgb(255, 220, 140)
            }
        }
        '7' => Color::Rgb(255, 206, 110), // ключ от машины
        '=' => Color::Rgb(120, 200, 230), // телефон
        '+' => Color::Rgb(160, 230, 150), // ключ от лифта
        'O' | 'o' => Color::Rgb(255, 220, 180),
        'Ọ' => Color::Rgb(224, 166, 220), // Зинаида Павловна
        '/' | '|' | '\\' => Color::Rgb(150, 152, 160),
        'П' => Color::Rgb(90, 140, 255),
        '▲' => Color::Rgb(255, 200, 90),
        '#' => {
            if outdoor && row >= 6 {
                Color::Rgb(44, 82, 52) // куст
            } else {
                Color::Rgb(176, 92, 72) // замок / лифт
            }
        }
        '&' => Color::Rgb(96, 166, 226),
        '@' => Color::Rgb(70, 120, 72),
        '*' => {
            if row <= 3 {
                Color::Rgb(175, 180, 205) // звезда
            } else {
                Color::Rgb(62, 108, 68) // куст
            }
        }
        '_' if outdoor => Color::Rgb(62, 86, 62),
        '<' | '>' | '[' | ']' | 'C' | 'P' | 'A' | '│' | '║' | '┏' | '┓' | '┗'
        | '┛' | '━' | '┃' | '┻' | '─' => {
            if row <= 2 && (ch == '<' || ch == '>' || ch == '[' || ch == ']') {
                Color::Rgb(232, 204, 140)
            } else {
                Color::Rgb(108, 110, 120)
            }
        }
        _ => Color::Rgb(130, 130, 140),
    }
}


fn draw_stars(buf: &mut Buffer, top: u16, left: u16, right: u16, bottom: u16) {
    for y in top..bottom {
        for x in left..=right {
            match hash(x as u32, y as u32) % 131 {
                0 => put(buf, x, y, '*', Color::Rgb(95, 100, 130), NIGHT),
                9 => put(buf, x, y, '·', Color::Rgb(60, 66, 92), NIGHT),
                _ => {}
            }
        }
    }
}


/// Трёхстрочный персонаж: голова, руки, ноги.
#[allow(clippy::too_many_arguments)]
fn draw_actor(
    buf: &mut Buffer,
    cx: i32,
    y0: u16,
    head: &str,
    arms: [&str; 3],
    legs: &str,
    left: u16,
    right: u16,
    bottom: u16,
    head_color: Color,
    arms_color: Color,
    legs_color: Color,
    bg: Color,
) {
    if y0 + 2 >= bottom {
        return;
    }
    if cx >= left as i32 && cx <= right as i32 {
        put(buf, cx as u16, y0, head.chars().next().unwrap(), head_color, bg);
        put(buf, cx as u16, y0 + 2, legs.chars().next().unwrap(), legs_color, bg);
    }
    for (i, s) in arms.iter().enumerate() {
        let x = cx + i as i32 - 1;
        if x >= left as i32 && x <= right as i32 {
            put(buf, x as u16, y0 + 1, s.chars().next().unwrap(), arms_color, bg);
        }
    }
}


/// Отрисовка одной из комнат Акта 1
pub fn draw_act_room(frame: &mut Frame, game: &Game, room: &Room, now: Instant) {
    let Some(loc) = game.scene.location() else { return };
    let Room { ry, rw, rh, left, right, .. } = *room;
    let bottom = ry + rh - 1;
    let top = ry + 1;
    if bottom <= top || right < left {
        return;
    }
    let outdoor = game.scene == crate::game::Scene::Gate;
    let bg = if outdoor { NIGHT } else { HALL };
    let buf = frame.buffer_mut();


    // фон комнаты
    for y in top..bottom {
        for x in left..=right {
            buf[(x, y)].set_symbol(" ").set_bg(bg);
        }
    }
    if outdoor {
        draw_stars(buf, top, left, right, bottom);
    }


    // карта фиксированной ширины 71: если не помещается — прокрутка за игроком
    let inner_w = right - left + 1;
    let (start_x, offset) = if inner_w >= MAP_COLS as u16 {
        (left + (inner_w - MAP_COLS as u16) / 2, 0)
    } else {
        let w = inner_w as i32;
        (left, (game.x - w / 2).clamp(0, MAP_COLS - w))
    };
    let inner_h = bottom - top;
    let map_y = top
        + if inner_h >= MAP_ROWS as u16 + 2 { 1 } else { 0 }
        + (inner_h.saturating_sub(MAP_ROWS as u16 + 1) / 2)
            .min(inner_h.saturating_sub(MAP_ROWS as u16));


    let elapsed = now - game.scene_start;
    let elapsed_ms = elapsed.as_millis();
    let pulse = (elapsed_ms / 380) % 2 == 0;
    let spot_i = near_spot(game);
    let active_ox = spot_i.map(|i| loc.spots[i].ox);


    // цель комнаты и подсказка о ближайшем объекте
    if inner_h >= MAP_ROWS as u16 + 2 {
        let mut caption = format!("Цель: {}", loc.goal);
        if let Some(i) = spot_i {
            caption.push_str(&format!("   │ [E] {}", loc.spots[i].label));
        }
        let w = right - left + 1;
        let x = left + w.saturating_sub(caption.chars().count() as u16) / 2;
        buf.set_stringn(x, top, &caption, w as usize, Style::new()
            .fg(Color::Rgb(200, 188, 156))
            .bg(bg));
    }


    // статичная карта
    for (r, row) in loc.rows.iter().enumerate() {
        let y = map_y + r as u16;
        if y >= bottom {
            break;
        }
        for (c, ch) in row.chars().enumerate() {
            if ch == ' ' {
                continue;
            }
            let col = c as i32;
            if let Some((fc, _)) = loc.figure {
                if (5..=7).contains(&r) && (col - fc).abs() <= 1 {
                    continue;
                }
            }
            if loc.concierge_x == Some(col) && r == 5 && ch == 'Ọ' {
                continue;
            }
            let tx = start_x as i32 + col - offset;
            if tx < left as i32 || tx > right as i32 {
                continue;
            }
            let mut color = color_of(ch, r, col, outdoor, elapsed_ms);
            if pulse
                && let Some(ox) = active_ox
                && (col - ox).abs() <= 3
                && r > 0
                && r < MAP_ROWS - 1
                && ch != '█'
            {
                color = mix(color, Color::Rgb(255, 206, 110), 0.45);
            }
            put(buf, tx as u16, y, ch, color, bg);
        }
    }


    // маркер [E] над активной точкой на верхней стене карты
    if let Some(ox) = active_ox {
        let mx = start_x as i32 + ox - offset;
        let badge = if pulse { "[E]" } else { " ▼ " };
        for (i, ch) in badge.chars().enumerate() {
            let tx = mx + i as i32 - 1;
            if tx >= left as i32 && tx <= right as i32 && map_y < bottom {
                put(
                    buf,
                    tx as u16,
                    map_y,
                    ch,
                    Color::Rgb(255, 206, 110),
                    Color::Rgb(32, 28, 20),
                );
            }
        }
    }


    // пыль из-под ног
    for d in &game.dust {
        let age = now.duration_since(d.born).as_millis();
        let (sym, col, dy) = if age < 130 {
            ("•", Color::Gray, 1)
        } else if age < 260 {
            ("∙", Color::Gray, 1)
        } else {
            ("·", Color::DarkGray, 2)
        };
        let dx = start_x as i32 + d.x - offset;
        let y = map_y + MAP_ROWS as u16 - 1 - dy;
        if dx >= left as i32 && dx <= right as i32 && y < bottom {
            put(buf, dx as u16, y, sym.chars().next().unwrap(), col, bg);
        }
    }


    // охранник: не виден, пока не сработала сигнализация,
    // потом бежит с GUARD_START к GUARD_END и остаётся там
    if matches!(loc.figure, Some((_, Figure::Guard))) && game.act1.guard_visible() {
        let walking = game.act1.guard_walk.is_some_and(|w| !w.done(now));
        let (head, arms, legs) = player_pose(Duration::from_millis(elapsed_ms as u64), walking);
        let gx = start_x as i32 + game.act1.guard_x(now) - offset;
        draw_actor(
            buf, gx, map_y + 5, head, arms, legs, left, right, bottom,
            Color::Rgb(220, 188, 152), Color::Rgb(122, 132, 150),
            Color::Rgb(72, 82, 112), bg,
        );
    }


    // Зинаида Павловна идёт в комнату <<P>> после звонка
    if loc.concierge_x.is_some() {
        let cx = start_x as i32 + game.act1.concierge_x(now) - offset;
        let walking = game.act1.concierge_walk.is_some_and(|w| !w.done(now));
        let sym = if walking && (elapsed_ms / 160) % 2 == 0 { "ọ" } else { "Ọ" };
        let y = map_y + 5;
        if cx >= left as i32 && cx <= right as i32 && y < bottom {
            put(buf, cx as u16, y, sym.chars().next().unwrap(), Color::Rgb(224, 166, 220), bg);
        }
    }


    // игрок (поверх карты и NPC)
    let moving = now.duration_since(game.last_move) < Duration::from_millis(500);
    let (head, arms, legs) = player_pose(elapsed, moving);
    let px = start_x as i32 + game.x - offset;
    draw_actor(
        buf, px, map_y + 5, head, arms, legs, left, right, bottom,
        Color::Rgb(255, 220, 180), Color::Rgb(150, 150, 150),
        Color::Rgb(90, 140, 255), bg,
    );


    // рамка комнаты
    let wall = Color::DarkGray;
    for x in room.rx..room.rx + rw {
        put(buf, x, room.ry, '█', wall, Color::Reset);
        put(buf, x, bottom, '█', wall, Color::Reset);
    }
    for y in room.ry..room.ry + rh {
        put(buf, room.rx, y, '█', wall, Color::Reset);
        put(buf, room.rx + rw - 1, y, '█', wall, Color::Reset);
    }
}


/// Короткая заставка в начале акта.
pub fn draw_act_title(frame: &mut Frame, game: &Game, now: Instant) {
    let Some(act) = game.scene.act() else { return };
    if !matches!(game.scene, crate::game::Scene::Gate | crate::game::Scene::Floors) {
        return;
    }
    let total = Duration::from_millis(1800);
    let elapsed = now.duration_since(game.scene_start);
    if elapsed >= total {
        return;
    }
    let p = elapsed.as_millis() as f32 / total.as_millis() as f32;
    let alpha = if p < 0.18 {
        (p / 0.18).clamp(0.0, 1.0)
    } else {
        ((1.0 - p) / 0.82).clamp(0.0, 1.0)
    };


    let area = frame.area();
    let title = format!(" АКТ {}. {} ", act.number(), act.title().to_uppercase());
    let bar = "═".repeat(title.chars().count());
    let lines = [
        format!("╔{}╗", bar),
        title,
        format!("╚{}╝", bar),
    ];
    let w = bar.chars().count() as u16 + 2;
    let x = area.left() + area.width.saturating_sub(w) / 2;
    let y = area.top() + area.height.saturating_sub(3) / 2;
    let bg = Color::Rgb(4, 5, 9);
    let fg = mix(bg, Color::Rgb(255, 200, 90), alpha);
    let border = mix(bg, Color::Rgb(150, 112, 56), alpha);


    let buf = frame.buffer_mut();
    for (i, line) in lines.iter().enumerate() {
        for (c, ch) in line.chars().enumerate() {
            let tx = x + c as u16;
            if tx < area.right() && y + (i as u16) < area.bottom() {
                let color = if i == 1 { fg } else { border };
                put(buf, tx, y + i as u16, ch, color, bg);
            }
        }
    }
}