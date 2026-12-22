use super::{Game, Room, Scene};
use super::near;
use std::time::{Duration, Instant};

#[derive(Clone, Copy, PartialEq)]
pub enum Kind {
    Door,
    Mailbox,
    Elevator,
    Radiator,
    Panel,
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

pub fn interact(game: &mut Game, room: &Room, now: Instant) {
    let Some(i) = near(game, room) else { return };

    let (kind, open) = {
        let o = &mut game.objs[i];
        o.open = !o.open;
        (o.kind, o.open)
    };

    // открытый лифт запускает финальный экран
    if kind == Kind::Elevator && open {
        game.transition_to(Scene::Ending, now);
        return;
    }

    let text = match (kind, open) {
        (Kind::Door, true) => "Дверь открыта",
        (Kind::Door, false) => "Дверь закрыта",
        (Kind::Mailbox, true) => "Почтовые ящики открыты",
        (Kind::Mailbox, false) => "Почтовые ящики заперты",
        (Kind::Elevator, _) => "Лифт закрыт. Кнопка не горит",
        (Kind::Radiator, true) => "Батарея тёплая",
        (Kind::Radiator, false) => "Батарея еле тёплая",
        (Kind::Panel, true) => "Щиток открыт",
        (Kind::Panel, false) => "Щиток закрыт",
    };

    game.msg = text.to_string();
    game.msg_until = now + Duration::from_secs(2);
}
