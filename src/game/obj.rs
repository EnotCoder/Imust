use crate::Game;
use crate::Room;
use crate::near;

use std::time::{Duration, Instant};

#[derive(Clone, Copy, PartialEq)]
pub enum Kind {
    Crate,
    Door,
    Torch,
}

// объект на карте; ox — смещение от левого края комнаты
pub struct Obj {
    pub ox: i32,
    pub kind: Kind,
    pub open: bool,
    pub looted: bool,
}

impl Obj {
    pub fn new(ox: i32, kind: Kind) -> Self {
        Obj { ox, kind, open: false, looted: false }
    }
}

pub fn interact(game: &mut Game, room: &Room) {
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