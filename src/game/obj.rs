use super::{Game, Room};
use super::near;
use std::time::{Duration, Instant};

#[derive(Clone, Copy, PartialEq)]
pub enum Kind {
    Door,
    Mailbox,
    Elevator,
    Radiator,
    Panel,
    Stairs,
}

// объект на карте; ox — смещение от левого края комнаты
pub struct Obj {
    pub ox: i32,
    pub kind: Kind,
    pub open: bool,
}

impl Obj {
    pub fn new(ox: i32, kind: Kind) -> Self {
        Obj { ox, kind, open: false }
    }
}

pub fn interact(game: &mut Game, room: &Room) {
    let Some(i) = near(game, room) else { return };

    let text = {
        let o = &mut game.objs[i];
        o.open = !o.open;
        match (o.kind, o.open) {
            (Kind::Door, true) => "Дверь открыта",
            (Kind::Door, false) => "Дверь закрыта",
            (Kind::Mailbox, true) => "Почтовые ящики открыты",
            (Kind::Mailbox, false) => "Почтовые ящики заперты",
            (Kind::Elevator, true) => "Лифт открыт",
            (Kind::Elevator, false) => "Лифт закрыт. Кнопка не горит",
            (Kind::Radiator, true) => "Батарея тёплая",
            (Kind::Radiator, false) => "Батарея еле тёплая",
            (Kind::Panel, true) => "Щиток открыт",
            (Kind::Panel, false) => "Щиток закрыт",
            (Kind::Stairs, true) => "Лестница ведёт наверх",
            (Kind::Stairs, false) => "Сверху скрипят половицы",
        }
    };

    game.msg = text.to_string();
    game.msg_until = Instant::now() + Duration::from_secs(2);
}
