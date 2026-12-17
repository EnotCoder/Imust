use std::{
    io,
    time::{Duration, Instant},
};

use ratatui::{
    DefaultTerminal,
    layout::Size,
};

mod input;
mod draw;

use input::input;
use draw::*;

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

fn interact(game: &mut Game, room: &Room) {
    let Some(i) = near(game, room) else { return };

    let text = {
        let o = &mut game.objs[i];
        o.open = !o.open;
        match (o.kind, o.open, o.looted) {
            (Kind::Crate, true, true) => "Ящик пуст".to_string(),
            (Kind::Crate, false, _) => "Ящик закрыт".to_string(),
            (Kind::Door, true, _) => "Дверь открыта".to_string(),
            (Kind::Door, false, _) => "Дверь закрыта".to_string(),
            _ => String::new(),
        }
    };

    game.msg = text;
    game.msg_until = Instant::now() + Duration::from_secs(2);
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