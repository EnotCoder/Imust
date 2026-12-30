use std::time::{Duration, Instant};


use super::{Game, Scene, say};


/// Глава игры. Сейчас реализованы первые две.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Act {
    Entrance, // Акт 1. Подъезд
    Floors,   // Акт 2. Этажи
}


impl Act {
    pub fn number(self) -> u8 {
        match self {
            Act::Entrance => 1,
            Act::Floors => 2,
        }
    }


    pub fn title(self) -> &'static str {
        match self {
            Act::Entrance => "Подъезд",
            Act::Floors => "Этажи",
        }
    }
}


/// Ширина и высота ASCII-карт комнат Акта 1 (из плана «Комнаты.md»).
pub const MAP_COLS: i32 = 71;
pub const MAP_ROWS: usize = 9;


/// Охранник: в начале его не видно. После сигнализации он выбегает
/// с GUARD_START и останавливается на GUARD_END.
pub const GUARD_START: i32 = 40;
pub const GUARD_END: i32 = 16;
pub const GUARD_WALK_MS: u64 = 1100;


/// Предмет, который герой может подобрать и использовать.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Item {
    CarKey,      // '7' — ключ от машины
    Phone,       // '=' — телефон
    ElevatorKey, // '+' — ключ от лифта
}


impl Item {
    pub fn glyph(self) -> char {
        match self {
            Item::CarKey => '7',
            Item::Phone => '=',
            Item::ElevatorKey => '+',
        }
    }


    pub fn name(self) -> &'static str {
        match self {
            Item::CarKey => "ключ от машины (7)",
            Item::Phone => "телефон (=)",
            Item::ElevatorKey => "ключ от лифта (+)",
        }
    }
}


#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Hotspot {
    CarKey,        // '7' на земле
    Car,           // машина: использовать ключ
    HouseDoor,     // дверь подъезда
    ConciergeDoor, // <<C>> в холле
    TalkConcierge, // Зинаида Павловна в холле
    ElevatorHall,  // лифт в холле
    Phone,         // '=' в комнате консьержки
    PoliceRoom,    // <<P>>: запереть консьержку
    ElevatorKey,   // '+' на полу
    BackToHall,    // <<C>>: выход к лифту
    TakeElevator,  // лифт: переход в Акт 2
}


/// Фигура, нарисованная в статичной схеме: убираем её и рисуем живым спрайтом.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Figure {
    Hero,
    Guard,
}


pub struct Spot {
    pub ox: i32,
    pub radius: i32,
    pub label: &'static str,
    pub kind: Hotspot,
}


pub struct Act1Room {
    pub title: &'static str,
    pub goal: &'static str,
    pub start_x: i32,
    pub figure: Option<(i32, Figure)>,
    pub concierge_x: Option<i32>,
    pub rows: &'static [&'static str],
    pub spots: &'static [Spot],
}


/// Плавное перемещение NPC по карте комнаты.
#[derive(Clone, Copy)]
pub struct Walk {
    pub from: i32,
    pub to: i32,
    pub start: Instant,
    pub duration: Duration,
}


impl Walk {
    pub fn new(from: i32, to: i32, now: Instant, duration: Duration) -> Self {
        Walk { from, to, start: now, duration }
    }


    pub fn x(&self, now: Instant) -> i32 {
        let p = (now.duration_since(self.start).as_millis() as f32
            / self.duration.as_millis().max(1) as f32)
            .clamp(0.0, 1.0);
        self.from + ((self.to - self.from) as f32 * p).round() as i32
    }


    pub fn done(&self, now: Instant) -> bool {
        now.duration_since(self.start) >= self.duration
    }
}


#[derive(Default, Clone, Copy)]
pub struct Act1State {
    pub alarm: bool,
    pub guard_distracted: bool,
    pub phone_ring: bool,
    pub concierge_locked: bool,
    pub guard_walk: Option<Walk>,
    pub concierge_walk: Option<Walk>,
}


impl Act1State {
    /// Охранник виден только после запуска ходьбы (сигнализации).
    pub fn guard_visible(&self) -> bool {
        self.guard_walk.is_some()
    }


    pub fn guard_x(&self, now: Instant) -> i32 {
        self.guard_walk.map_or(GUARD_START, |w| w.x(now))
    }


    pub fn concierge_x(&self, now: Instant) -> i32 {
        match self.concierge_walk {
            Some(w) => w.x(now),
            None => 32,
        }
    }
}


pub fn has_item(game: &Game, item: Item) -> bool {
    game.inventory.contains(&item)
}


pub fn add_item(game: &mut Game, item: Item) {
    if !has_item(game, item) {
        game.inventory.push(item);
    }
}


pub const ACT1_ROOMS: [Act1Room; 4] = [
    Act1Room {
        title: "Вход",
        goal: "Взять ключ (7), отвлечь охранника машиной и войти в подъезд",
        start_x: 21,
        // колонка вырезает охранника из статичной карты; живой спрайт
        // появляется только после сигнализации и останавливается здесь
        figure: Some((GUARD_END, Figure::Guard)),
        concierge_x: None,
        rows: &[
            r"███████████████████████████████████████████████████████████████████████",
            r"█___               ___                     *                  ██----███",
            r"█*║*       *       *║*                                        █████████",
            r"█ ║                 ║          *                              █┏━━━┓███",
            r"█ ║     *           ║                  ┏=======┓              █┃███┃███",
            r"█ ║ ______      O   ║                  ┃=  o  =┃              █┃▲██┃███",
            r"█_║/_|__|_\__  /|\  ║         *@8@*    ┃= /|\ =┃              █┃#██┃███",
            r"█_║(o)____(o)|  П   ║     7  *#####*   ┃┃┃┃┃┃┃┃┃              █┃███┃███",
            r"███████████████████████████████████████████████████████████████████████",
        ],
        spots: &[
            Spot { ox: 26, radius: 2, label: "Ключ от машины (7)", kind: Hotspot::CarKey },
            Spot { ox: 43, radius: 3, label: "Машина", kind: Hotspot::Car },
            Spot { ox: 64, radius: 3, label: "Дверь подъезда", kind: Hotspot::HouseDoor },
        ],
    },
    Act1Room {
        title: "Ну вот и консьерж",
        goal: "Пройти в комнату консьержки <<C>>",
        start_x: 9,
        figure: Some((9, Figure::Hero)),
        concierge_x: None,
        rows: &[
            r"███████████████████████████████████████████████████████████████████████",
            r"█          │                                      │                   █",
            r"█          │    <<C>>                             │             [ ▲ ] █",
            r"█ ┏━━━┓    ●    ┏━━━┓      ┏━━==Concierge==━━┓    ●             ┏━#━┓ █",
            r"█ ┃███┃         ┃███┃      ┃    ┏━━━━━━┓     ┃                  ┃┃┃┃┃ █",
            r"█ ┃▲██┃  O      ┃███┃      ┃    ┃   Ọ  ┃     ┃                  ┃┃┃┃┃ █",
            r"█ ┃#██┃ /|\     ┃*██┃      ┃    ┗━━━┻━━┛     ┃                  ┃┃┃┃┃ █",
            r"█ ┃███┃  П      ┃███┃      ┃▒▒▒▒▒▒▒▒▒▒▒▒▒▒▒▒▒┃                  ┃┃┃┃┃ █",
            r"███████████████████████████████████████████████████████████████████████",
        ],
        spots: &[
            Spot { ox: 18, radius: 3, label: "Комната консьержки <<C>>", kind: Hotspot::ConciergeDoor },
            Spot { ox: 36, radius: 3, label: "Зинаида Павловна", kind: Hotspot::TalkConcierge },
            Spot { ox: 66, radius: 3, label: "Лифт", kind: Hotspot::ElevatorHall },
        ],
    },
    Act1Room {
        title: "Не званный гость у консьержки",
        goal: "Взять телефон (=), запереть консьержку в <<P>> и забрать ключ (+)",
        start_x: 17,
        figure: Some((17, Figure::Hero)),
        concierge_x: Some(32),
        rows: &[
            r"███████████████████████████████████████████████████████████████████████",
            r"███████            │                              │              ██████",
            r"███████  <<C>>     │                              │   <<P>>      ██████",
            r"███████  ┏━━━┓     ●                              ●   ┏━━━┓      ██████",
            r"███████  ┃███┃              ┏━━━━━━━┓                 ┃███┃      ██████",
            r"███████  ┃███┃   O          ┃   Ọ   ┃                 ┃███┃      ██████",
            r"███████  ┃*██┃  /|\ _=___   ┗━━###━━┛  __+__          ┃&██┃      ██████",
            r"███████  ┃███┃   П  ┃*|*┃      | |     ┃*|*┃          ┃███┃      ██████",
            r"███████████████████████████████████████████████████████████████████████",
        ],
        spots: &[
            Spot { ox: 11, radius: 3, label: "Выход <<C>>", kind: Hotspot::BackToHall },
            Spot { ox: 21, radius: 2, label: "Телефон (=)", kind: Hotspot::Phone },
            Spot { ox: 41, radius: 2, label: "Ключ от лифта (+)", kind: Hotspot::ElevatorKey },
            Spot { ox: 56, radius: 3, label: "Комната <<P>>", kind: Hotspot::PoliceRoom },
        ],
    },
    Act1Room {
        title: "Пора покататься на лифте",
        goal: "Открыть лифт ключом (+) и перейти в Акт 2. Этажи",
        start_x: 54,
        figure: Some((54, Figure::Hero)),
        concierge_x: None,
        rows: &[
            r"███████████████████████████████████████████████████████████████████████",
            r"█          │                                      │                   █",
            r"█          │    <<C>>                             │             [ ▲ ] █",
            r"█ ┏━━━┓    ●    ┏━━━┓      ┏━━==Concierge==━━┓    ●             ┏━#━┓ █",
            r"█ ┃███┃         ┃███┃      ┃    ┏━━━━━━┓     ┃                  ┃┃┃┃┃ █",
            r"█ ┃▲██┃         ┃███┃      ┃    ┃      ┃     ┃        O         ┃┃┃┃┃ █",
            r"█ ┃#██┃         ┃*██┃      ┃    ┗━━━━━━┛     ┃       /|\        ┃┃┃┃┃ █",
            r"█ ┃███┃         ┃███┃      ┃▒▒▒▒▒▒▒▒▒▒▒▒▒▒▒▒▒┃        П         ┃┃┃┃┃ █",
            r"███████████████████████████████████████████████████████████████████████",
        ],
        spots: &[
            Spot { ox: 66, radius: 3, label: "Лифт", kind: Hotspot::TakeElevator },
        ],
    },
];


/// Ближайшая точка взаимодействия в комнате Акта 1.
pub fn near_spot(game: &Game) -> Option<usize> {
    let room = game.scene.location()?;
    room.spots
        .iter()
        .position(|s| (game.x - s.ox).abs() <= s.radius)
}


pub fn interact_act1(game: &mut Game, now: Instant) {
    let Some(i) = near_spot(game) else { return };
    let kind = game.scene.location().unwrap().spots[i].kind;
    let mut st = game.act1; // Act1State: Copy, меняем локально и записываем обратно


    match kind {
        Hotspot::CarKey => {
            if has_item(game, Item::CarKey) {
                say(game, "Ключ от машины уже у вас", now);
            } else {
                add_item(game, Item::CarKey);
                say(game, "Подобрал ключ от машины (7). Используйте у машины", now);
            }
        }
        Hotspot::Car => {
            if !has_item(game, Item::CarKey) {
                say(game, "Машина заперта. Сначала возьмите ключ (7)", now);
            } else if !st.guard_distracted {
                st.alarm = true;
                st.guard_distracted = true;
                st.guard_walk = Some(Walk::new(
                    GUARD_START,
                    GUARD_END,
                    now,
                    Duration::from_millis(GUARD_WALK_MS),
                ));
                say(game, "Дзынь! Сигнализация — охранник бежит к машине", now);
            } else {
                say(game, "Охранник у машины. Бегите к двери!", now);
            }
        }
        Hotspot::HouseDoor => {
            if st.guard_distracted {
                say(game, "Пока охранник отвлёкся, герой входит в подъезд", now);
                game.transition_to(Scene::ConciergeHall, now);
            } else {
                say(game, "Охранник следит за входом. Отвлеките его ключом (7)", now);
            }
        }
        Hotspot::TalkConcierge => {
            if st.concierge_locked {
                say(game, "Комната консьержки пуста", now);
            } else {
                say(game, "Зинаида Павловна: «Вы кто такой?..»", now);
            }
        }
        Hotspot::ConciergeDoor => {
            say(game, "Герой заходит прямо в комнату консьержки", now);
            game.transition_to(Scene::ConciergeRoom, now);
        }
        Hotspot::ElevatorHall => {
            say(game, "Лифт рядом, но консьержка не пустит дальше", now);
        }
        Hotspot::Phone => {
            if !has_item(game, Item::Phone) {
                add_item(game, Item::Phone);
                st.phone_ring = true;
                st.concierge_walk = Some(Walk::new(32, 56, now, Duration::from_millis(1400)));
                say(game, "Взял телефон (=), он зазвонил — консьержка идёт в <<P>>", now);
            } else if !st.concierge_locked {
                say(game, "Телефон уже звонил. Консьержка в комнате <<P>>", now);
            } else {
                say(game, "Консьержка заперта, телефон больше не нужен", now);
            }
        }
        Hotspot::PoliceRoom => {
            if !st.phone_ring {
                say(game, "Чтобы выманить её сюда, возьмите телефон (=)", now);
            } else if st.concierge_walk.is_some_and(|w| !w.done(now)) {
                say(game, "Она ещё идёт… подождите", now);
            } else if st.concierge_locked {
                say(game, "Зинаида Павловна уже заперта в <<P>>", now);
            } else {
                st.concierge_locked = true;
                say(game, "Щёлк! Консьержка заперта в комнате <<P>>", now);
            }
        }
        Hotspot::ElevatorKey => {
            if !st.concierge_locked {
                say(game, "Сначала заприте консьержку в комнате <<P>>", now);
            } else if has_item(game, Item::ElevatorKey) {
                say(game, "Ключ от лифта уже у вас", now);
            } else {
                add_item(game, Item::ElevatorKey);
                say(game, "Подобрал ключ от лифта (+)", now);
            }
        }
        Hotspot::BackToHall => {
            if !st.concierge_locked {
                say(game, "Консьержка ещё не заперта — рано уходить", now);
            } else if !has_item(game, Item::ElevatorKey) {
                say(game, "Возьмите ключ от лифта (+)", now);
            } else {
                say(game, "Выходим через <<C>> к лифту", now);
                game.transition_to(Scene::ToElevator, now);
            }
        }
        Hotspot::TakeElevator => {
            if !has_item(game, Item::ElevatorKey) {
                say(game, "Лифт заперт. Нужен ключ (+)", now);
            } else {
                say(game, "Ключ (+) повёрнут… Акт 2. Этажи", now);
                game.transition_to(Scene::Floors, now);
            }
        }
    }


    game.act1 = st;
    game.msg_until = now + Duration::from_secs(3);
}