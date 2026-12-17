use std::time::{Duration, Instant};

use ratatui::{
    Frame,
    layout::Rect,
    style::{Color, Style},
    text::{Line, Span},
    widgets::Paragraph,
};

pub mod ui;
pub mod game;

pub use game::*;
pub use ui::*;
use crate::input::input;


const MAP_H: i32 = 25;
const MAP_W: i32 = MAP_H * 4;

const MIN_W: u16 = 8;
const MIN_H: u16 = 15;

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