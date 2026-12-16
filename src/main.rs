use std::{
    io,
    time::{Duration, Instant},
};

use ratatui::{
    DefaultTerminal, Frame,
    crossterm::event::{self, Event, KeyCode, KeyEventKind, KeyModifiers},
    layout::{Rect, Size},
    style::{Color, Style},
    text::{Line, Span},
    widgets::Paragraph,
};

const MAP_H: i32 = 25;
const MAP_W: i32 = MAP_H * 4;

const MIN_W: u16 = 8;
const MIN_H: u16 = 15;

struct Dust {
    x: i32,
    born: Instant,
}

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Crate,
    Door,
    Torch,
}

// объект на карте; ox — смещение от левого края комнаты
struct Obj {
    ox: i32,
    kind: Kind,
    open: bool,
    looted: bool,
}

impl Obj {
    fn new(ox: i32, kind: Kind) -> Self {
        Obj { ox, kind, open: false, looted: false }
    }
}

struct Game {
    start: Instant,
    last_move: Instant,
    x: i32,
    dust: Vec<Dust>,
    objs: Vec<Obj>,
    coins: u32,
    msg: String,
    msg_until: Instant,
}

impl Game {
    fn new() -> Self {
        let now = Instant::now();
        Game {
            start: now,
            last_move: now - Duration::from_secs(10),
            x: 10,
            dust: Vec::new(),
            objs: vec![
                Obj::new(8, Kind::Door),
                Obj::new(16, Kind::Torch),
                Obj::new(26, Kind::Crate),
                Obj::new(40, Kind::Torch),
                Obj::new(52, Kind::Crate),
                Obj::new(64, Kind::Torch),
                Obj::new(72, Kind::Crate),
                Obj::new(88, Kind::Door),
            ],
            coins: 0,
            msg: String::new(),
            msg_until: now,
        }
    }

    fn update(&mut self, room: &Room, now: Instant) {
        let min = room.left as i32 + 1;
        let max = (room.right as i32 - 1).max(min);
        self.x = self.x.clamp(min, max);
        self.dust
            .retain(|d| now.duration_since(d.born) < Duration::from_millis(400));
    }
}

#[derive(Clone, Copy)]
struct Room {
    rx: u16,
    ry: u16,
    rw: u16,
    rh: u16,
    floor_y: u16,
    left: u16,
    right: u16,
}

impl Room {
    // две строки терминала отдаём под интерфейс: сверху и снизу
    fn new(size: Size) -> Self {
        let avail_h = size.height.saturating_sub(2);
        let rw = (MAP_W as u16).min(size.width);
        let rh = (MAP_H as u16).min(avail_h);
        let rx = (size.width - rw) / 2;
        let ry = 1 + (avail_h - rh) / 2;
        let left = rx + 1;
        Room {
            rx,
            ry,
            rw,
            rh,
            floor_y: (ry + rh).saturating_sub(10),
            left,
            right: (rx + rw).saturating_sub(2).max(left),
        }
    }
}

// индекс объекта (ящик или дверь), рядом с которым стоит игрок
fn near(game: &Game, room: &Room) -> Option<usize> {
    game.objs.iter().position(|o| {
        o.kind != Kind::Torch && (game.x - (room.left as i32 + o.ox)).abs() <= 2
    })
}

// картинка объекта: строки (по 3 символа), цвет, насколько поднять над полом
fn sprite(o: &Obj, tick: u128) -> (&'static [&'static str], Color, u16) {
    match o.kind {
        Kind::Crate => {
            let c = Color::Rgb(150, 105, 60);
            if o.open {
                (&["┏ ┓", "┗━┛"], c, 0)
            } else {
                (&["┏━┓", "┗━┛"], c, 0)
            }
        }
        Kind::Door => {
            if o.open {
                (&["╔═══╗", "║   ║", "║   ║", "║   ║"], Color::Rgb(90, 65, 40), 0)
            } else {
                (&["╔═══╗", "║▓▓▓║", "║▓▓▓║", "║▓▓▓║"], Color::Rgb(130, 90, 50), 0)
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

fn interact(game: &mut Game, room: &Room) {
    let Some(i) = near(game, room) else { return };

    let (text, gain) = {
        let o = &mut game.objs[i];
        o.open = !o.open;
        match (o.kind, o.open, o.looted) {
            (Kind::Crate, true, false) => {
                o.looted = true;
                ("Найдено 3 монеты".to_string(), 3)
            }
            (Kind::Crate, true, true) => ("Ящик пуст".to_string(), 0),
            (Kind::Crate, false, _) => ("Ящик закрыт".to_string(), 0),
            (Kind::Door, true, _) => ("Дверь открыта".to_string(), 0),
            (Kind::Door, false, _) => ("Дверь закрыта".to_string(), 0),
            _ => (String::new(), 0),
        }
    };

    game.coins += gain;
    game.msg = text;
    game.msg_until = Instant::now() + Duration::from_secs(2);
}

fn draw_hud(frame: &mut Frame, game: &Game, room: &Room, now: Instant) {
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
                "│ x: {:>3} │ монеты: {} │ время: {:02}:{:02}",
                pos,
                game.coins,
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

fn draw(frame: &mut Frame, game: &Game, room: &Room, now: Instant) {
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

fn input(game: &mut Game, room: &Room) -> io::Result<bool> {
    if !event::poll(Duration::from_millis(16))? {
        return Ok(false);
    }
    let Event::Key(key) = event::read()? else {
        return Ok(false);
    };
    if key.kind != KeyEventKind::Press {
        return Ok(false);
    }

    let ctrl = key.modifiers.contains(KeyModifiers::CONTROL);
    let dir = match key.code {
        KeyCode::Char('c') if ctrl => return Ok(true),
        KeyCode::Esc | KeyCode::Char('q') => return Ok(true),
        KeyCode::Char('e') => {
            interact(game, room);
            return Ok(false);
        }
        KeyCode::Left | KeyCode::Char('a') => -1,
        KeyCode::Right | KeyCode::Char('d') => 1,
        _ => return Ok(false),
    };

    game.dust.push(Dust { x: game.x - dir, born: Instant::now() });
    game.x += dir;
    game.last_move = Instant::now();
    Ok(false)
}

fn run(terminal: &mut DefaultTerminal) -> io::Result<()> {
    let mut game = Game::new();

    loop {
        let room = Room::new(terminal.size()?);
        let now = Instant::now();
        game.update(&room, now);

        terminal.draw(|frame| draw(frame, &game, &room, now))?;

        if input(&mut game, &room)? {
            return Ok(());
        }
    }
}

fn main() -> io::Result<()> {
    let mut terminal = ratatui::init();
    let result = run(&mut terminal);
    ratatui::restore();
    result
}