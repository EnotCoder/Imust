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
const MIN_H: u16 = 14;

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


fn draw_hud(frame: &mut Frame, game: &Game, room: &Room) {
    let area = frame.area();
    if area.height < 2 {
        return;
    }
    let bar = Style::new().bg(Color::Rgb(30, 30, 40)).fg(Color::Gray);
    let accent = Style::new().bg(Color::Rgb(30, 30, 40)).fg(Color::Rgb(255, 200, 90));

    // верхняя панель: название, позиция, время
    let secs = game.start.elapsed().as_secs();
    let pos = game.x - room.left as i32;
    let top = Line::from(vec![
        Span::styled(" Imust ", accent),
        Span::styled(
            format!("│ x: {:>3} │ время: {:02}:{:02}", pos, secs / 60, secs % 60),
            bar,
        ),
    ]);
    frame.render_widget(
        Paragraph::new(top).style(bar),
        Rect::new(0, 0, area.width, 1),
    );

    // нижняя панель: подсказки по управлению
    let bottom = Line::from(vec![
        Span::styled(" ←/→ A/D ", accent),
        Span::styled("двигаться  ", bar),
        Span::styled("Q/Esc ", accent),
        Span::styled("выход", bar),
    ]);
    frame.render_widget(
        Paragraph::new(bottom).style(bar),
        Rect::new(0, area.height - 1, area.width, 1),
    );
}

fn draw(frame: &mut Frame, game: &Game, room: &Room, now: Instant) {
    draw_hud(frame, game, room);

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

        // ниже: просто тёмный камень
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