use std::{
    io,
    time::{Duration, Instant},
};

use ratatui::{
    crossterm::event::{self, Event, KeyCode, KeyEventKind, KeyModifiers},
};

use crate::Game;
use crate::Room;
use crate::interact;
use crate::Dust;

pub fn input(game: &mut Game, room: &Room) -> io::Result<bool> {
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