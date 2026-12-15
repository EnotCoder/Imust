use std::{
    io,
    time::{Duration, Instant},
};

use ratatui::{
    DefaultTerminal, Frame,
    crossterm::event::{self, Event, KeyCode, KeyEventKind, KeyModifiers},
    layout::Size,
    style::Color,
};

const MAP_H: i32 = 25;
const MAP_W: i32 = MAP_H * 4;

struct Dust {
    x: i32,
    born: Instant,
}

struct Game {
    start: Instant,
    last_move: Instant,
    x: i32,
    dust: Vec<Dust>,
}

impl Game {
    fn new() -> Self {
        let now = Instant::now();
        Game {
            start: now,
            last_move: now - Duration::from_secs(10),
            x: 10,
            dust: Vec::new(),
        }
    }

    // ограничить игрока комнатой и удалить старую пыль
    fn update(&mut self, room: &Room, now: Instant) {
        let min = room.left as i32 + 1;
        let max = (room.right as i32 - 1).max(min);
        self.x = self.x.clamp(min, max);
        self.dust
            .retain(|d| now.duration_since(d.born) < Duration::from_millis(400));
    }
}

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
    // комната фиксированного размера по центру (если окно меньше, она урезается)
    fn new(size: Size) -> Self {
        let rw = (MAP_W as u16).min(size.width);
        let rh = (MAP_H as u16).min(size.height);
        let rx = (size.width - rw) / 2;
        let ry = (size.height - rh) / 2;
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

fn draw(frame: &mut Frame, game: &Game, room: &Room, now: Instant) {
    if room.rh < 8 {
        return; // окно слишком маленькое
    }

    let t = game.start.elapsed();
    let moving = now.duration_since(game.last_move) < Duration::from_millis(500);
    let step = (t.as_millis() / 110) as usize % 4;

    // кадры: голова, руки, ноги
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

    // пол из досок и земля до самого низа карты
    const PLANK_W: u16 = 6;
    let bottom = ry + rh - 1; // строка нижней стены

    for fx in left..=right {
        let i = fx - left;
        let (sym, color) = if i % PLANK_W == PLANK_W - 1 {
            ("█", Color::Rgb(70, 55, 42)) // шов
        } else if (i / PLANK_W) % 2 == 0 {
            ("█", Color::Rgb(125, 100, 75)) // доска 1
        } else {
            ("█", Color::Rgb(115, 92, 68)) // доска 2
        };
        buf[(fx, floor_y)].set_symbol(sym).set_fg(color);

        // земля темнеет с глубиной
        for fy in floor_y + 1..bottom {
            let depth = (fy - floor_y) as u16;
            let shade = 80u16.saturating_sub(depth * 4).max(35);
            buf[(fx, fy)]
                .set_symbol("█")
                .set_fg(Color::Rgb(
                    shade as u8,
                    (shade * 4 / 5) as u8,
                    (shade * 3 / 5) as u8,
                ));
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

    // пыль: поднимается вверх и тускнеет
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

    // игрок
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

// возвращает true, если нужно выйти
fn input(game: &mut Game) -> io::Result<bool> {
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

        if input(&mut game)? {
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