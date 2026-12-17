use ratatui::{
    Frame,
    layout::Rect,
    style::{Color, Style},
    text::{Line, Span},
    widgets::Paragraph,
};

use crate::Obj;
use crate::Kind;

// картинка объекта: строки (по 3 символа), цвет, насколько поднять над полом
pub fn sprite(o: &Obj, tick: u128) -> (&'static [&'static str], Color, u16) {
    match o.kind {
        Kind::Crate => {
            let c = Color::Rgb(150, 105, 60);
            if o.open {
                (&["┏ ┓", "┣ ┫"], c, 0)
            } else {
                (&["┏━┓", "┣@┫"], c, 0)
            }
        }
        Kind::Door => {
            if o.open {
                (&["╔═══╗", "║...║", "║...║", "║...║"], Color::Rgb(80, 55, 30), 0)
            } else {
                (&["╔═══╗", "║▓▓▓║", "║▓▓■║", "║▓▓▓║"], Color::Rgb(130, 90, 50), 0)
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