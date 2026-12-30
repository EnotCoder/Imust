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
        KeyCode::Esc | KeyCode::Char('q') | KeyCode::Char('й') => Action::Quit,
        KeyCode::Char('e') | KeyCode::Char('у') => Action::Interact,
        KeyCode::Char('s') | KeyCode::Char('ы') | KeyCode::Char('S') | KeyCode::Char('Ы') => Action::Say,
        KeyCode::Char('i') | KeyCode::Char('ш') => Action::Inventory,
        KeyCode::Char(' ') | KeyCode::Enter => Action::Confirm,
        KeyCode::Left | KeyCode::Char('a') | KeyCode::Char('ф') => Action::Move(-1),
        KeyCode::Right | KeyCode::Char('d') | KeyCode::Char('в') => Action::Move(1),
        _ => Action::None,
    })
}
