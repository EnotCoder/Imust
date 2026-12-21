use std::{io, time::Instant};

use ratatui::DefaultTerminal;

use imust::game::{Action, Game, Room};
use imust::ui;

fn run(terminal: &mut DefaultTerminal) -> io::Result<()> {
    let mut game = Game::new();

    loop {
        let room = Room::new(terminal.size()?);
        let now = Instant::now();

        game.update(&room, now);
        terminal.draw(|frame| ui::draw(frame, &game, &room, now))?;

        match ui::input::read_action()? {
            Action::Quit => return Ok(()),
            action => {
                if game.apply(action, &room, now) {
                    return Ok(());
                }
            }
        }
    }
}

fn main() -> io::Result<()> {
    let mut terminal = ratatui::init();
    let result = run(&mut terminal);
    ratatui::restore();
    result
}
