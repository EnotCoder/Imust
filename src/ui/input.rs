use std::{io, time::Duration};

use ratatui::crossterm::event::{self, Event, KeyCode, KeyEventKind, KeyModifiers};

use crate::game::Action;

pub fn read_action() -> io::Result<Action> {
    if !event::poll(Duration::from_millis(16))? {
        return Ok(Action::None);
    }
    let Event::Key(key) = event::read()? else {
        return Ok(Action::None);
    };
    if key.kind != KeyEventKind::Press {
        return Ok(Action::None);
    }

    let ctrl = key.modifiers.contains(KeyModifiers::CONTROL);
    Ok(match key.code {
        KeyCode::Char('c') if ctrl => Action::Quit,
        KeyCode::Esc | KeyCode::Char('q') => Action::Quit,
        KeyCode::Char('e') => Action::Interact,
        KeyCode::Left | KeyCode::Char('a') => Action::Move(-1),
        KeyCode::Right | KeyCode::Char('d') => Action::Move(1),
        _ => Action::None,
    })
}