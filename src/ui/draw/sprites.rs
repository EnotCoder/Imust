use crate::game::{Kind, Obj};
use ratatui::style::Color;

// картинка объекта: строки (по 5 символов), цвет, насколько поднять над полом
pub fn sprite(o: &Obj, _tick: u128) -> (&'static [&'static str], Color, u16) {
    match o.kind {
        Kind::Door => {
            if o.open {
                (
                    &["╔═══╗", "║...║", "║...║", "║...║", "║...║"],
                    Color::Rgb(125, 88, 56),
                    0,
                )
            } else {
                (
                    &["┏━━━┓", "┃███┃", "┃███┃", "┃██*┃", "┃███┃"],
                    Color::Rgb(140, 98, 62),
                    0,
                )
            }
        }
        Kind::Mailbox => {
            if o.open {
                (
                    &["╔═╦═╗", "║.║.║", "╠═╬═╣", "╚═╩═╝", "     "],
                    Color::Rgb(120, 132, 145),
                    0,
                )
            } else {
                (
                    &["╔═╦═╗", "║@║@║", "╠═╬═╣", "╚═╩═╝", "     "],
                    Color::Rgb(105, 115, 128),
                    0,
                )
            }
        }
        Kind::Elevator => {
            let rows: &'static [&'static str] = if o.open {
                &[
                    "[ ▼ ]", "╔═#═╗", "║   ║", "║   ║", "║   ║", "║   ║",
                ]
            } else {
                &[
                    "[ ▲ ]", "┏━#━┓", "┃┃┃┃┃", "┃┃┃┃┃", "┃┃┃┃┃", "┃┃┃┃┃",
                ]
            };
            (rows, Color::Rgb(118, 124, 134), 0)
        }
        Kind::Radiator => {
            let color = if o.open {
                Color::Rgb(196, 148, 100) // тёплая
            } else {
                Color::Rgb(140, 146, 138) // остывшая
            };
            (&["┏━=━┓", "┃┃┃┃┃", "┗===┛"], color, 1)
        }
        Kind::Panel => {
            if o.open {
                (
                    &["┏━━━┓", "┃...┃", "┗─┻─┛", "    "],
                    Color::Rgb(150, 138, 120),
                    0,
                )
            } else {
                (
                    &["┏━━━┓", "┃###┃", "┗─┻─┛", "    "],
                    Color::Rgb(130, 120, 104),
                    0,
                )
            }
        }
        Kind::Stairs => (
             &["        ┏━┛","      ┏━┛", "    ┏━┛", "  ┏━┛ ", "┏━┛  "],
            Color::Rgb(124, 118, 106),
            0,
        ),
    }
}
