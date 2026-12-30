use std::time::{Duration, Instant};

pub mod act;
pub mod dust;
pub mod obj;
pub mod room;
pub mod scene;

#[cfg(test)]
mod tests;

pub use act::*;
pub use scene::*;
pub use dust::*;
pub use obj::*;
pub use room::*;

#[derive(Clone, Copy, PartialEq)]
pub enum Action {
    Quit,
    Move(i32),
    Interact,
    Say,
    Inventory,
    Confirm,
    None,
}

#[derive(Clone, Copy)]
pub struct Transition {
    pub to: Scene,
    pub start: Instant,
    pub duration: Duration,
    pub switched: bool,
}

pub struct Game {
    pub start: Instant,
    pub last_move: Instant,
    pub x: i32,
    pub dust: Vec<Dust>,
    pub objs: Vec<Obj>,
    pub inventory: Vec<Item>,
    pub act1: Act1State,
    pub msg: String,
    pub msg_until: Instant,
    pub npc_msg_until: Instant,
    pub scene: Scene,
    pub scene_start: Instant,
    pub transition: Option<Transition>,
}

/// Показать сообщение в нижней панели.
pub fn say(game: &mut Game, text: &str, now: Instant) {
    game.msg = text.to_string();
    game.msg_until = now + Duration::from_secs(2);
}

impl Game {
    pub fn set_scene(&mut self, scene: Scene, now: Instant) {
        self.scene = scene;
        self.scene_start = now;
        self.start = now; // таймер на 25 минут пойдёт с начала сцены
        self.dust.clear();
        self.x = match scene.location() {
            Some(loc) => loc.start_x,
            None => 12, // Акт 2: подъезд с лифтом
        };
    }

    pub fn transition_to(&mut self, scene: Scene, now: Instant) {
        if self.transition.is_none() {
            self.transition = Some(Transition {
                to: scene,
                start: now,
                duration: Duration::from_millis(900),
                switched: false,
            });
        }
    }

    fn finish_cutscene(&mut self, now: Instant) {
        if let Some(next) = self.scene.next() {
            self.transition_to(next, now);
        }
    }

    pub fn new() -> Self {
        let now = Instant::now();
        Game {
            start: now,
            last_move: now - Duration::from_secs(10),
            x: 12,
            dust: Vec::new(),
            objs: vec![
                Obj::new(6, Kind::Door),      // входная дверь
                Obj::new(14, Kind::Mailbox),  // почтовые ящики
                Obj::new(22, Kind::Radiator), // батарея
                Obj::new(30, Kind::Panel),    // электрощиток
                Obj::new(38, Kind::Door),     // квартира
                Obj::new(50, Kind::Elevator), // лифт
                Obj::new(76, Kind::Door),     // квартира
                Obj::new(86, Kind::Radiator), // батарея
            ],
            inventory: Vec::new(),
            act1: Act1State::default(),
            msg: String::new(),
            msg_until: now,
            npc_msg_until: now,
            scene: Scene::Menu,
            scene_start: now,
            transition: None,
        }
    }

    pub fn update(&mut self, room: &Room, now: Instant) {
        if let Some(tr) = self.transition {
            let elapsed = now.duration_since(tr.start);
            if elapsed >= tr.duration {
                if !tr.switched {
                    self.set_scene(tr.to, now);
                }
                self.transition = None;
            } else if !tr.switched && elapsed >= tr.duration / 2 {
                self.set_scene(tr.to, now);
                if let Some(t) = self.transition.as_mut() {
                    t.switched = true;
                }
            }
        } else if let Some(d) = self.scene.duration() {
            if now.duration_since(self.scene_start) >= d {
                self.finish_cutscene(now);
            }
        }
        let (min, max) = if self.scene.location().is_some() {
            (1, MAP_COLS - 2)
        } else {
            let min = room.left as i32 + 1;
            (min, (room.right as i32 - 1).max(min))
        };
        self.x = self.x.clamp(min, max);
        self.dust
            .retain(|d| now.duration_since(d.born) < Duration::from_millis(400));
    }

    // возвращает true, если игру нужно завершить
    pub fn apply(&mut self, action: Action, room: &Room, now: Instant) -> bool {
        if self.transition.is_some() {
            return false;
        }
        if self.scene == Scene::Ending {
            return matches!(action, Action::Confirm)
                && now.duration_since(self.scene_start) >= Duration::from_millis(400);
        }
        if self.scene == Scene::Menu {
            if action == Action::Confirm {
                self.finish_cutscene(now);
            }
            return false;
        }
        if self.scene.is_cutscene() {
            if matches!(action, Action::Interact | Action::Confirm) {
                self.finish_cutscene(now);
            }
            return false;
        }
        match action {
            Action::Move(dir) => {
                self.dust.push(Dust { x: self.x - dir, born: now });
                self.x += dir;
                self.last_move = now;
            }
            Action::Interact => {
                if self.scene.location().is_some() {
                    interact_act1(self, now);
                } else {
                    interact(self, room, now);
                }
            }
            Action::Say if self.scene == Scene::Floors => {
                if near_npc(self, room) {
                    self.msg = "Привет!".to_string();
                    self.msg_until = now + Duration::from_secs(3);
                    self.npc_msg_until = self.msg_until;
                }
            }
            Action::Inventory => {
                self.msg = if self.inventory.is_empty() {
                    "Инвентарь пуст".to_string()
                } else {
                    let list: Vec<&str> = self.inventory.iter().map(|i| i.name()).collect();
                    format!("Инвентарь: {}", list.join(", "))
                };
                self.msg_until = now + Duration::from_secs(3);
            }
            _ => {}
        }
        false
    }
}

// индекс объекта (ящик или дверь), рядом с которым стоит игрок (Акт 2)
pub fn near(game: &Game, room: &Room) -> Option<usize> {
    game.objs.iter().position(|o| {
        (game.x - (room.left as i32 + o.ox)).abs() <= 2
    })
}

// позиция NPC в подъезде (в клетках от левого края комнаты)
pub const NPC_OX: i32 = 60;

pub fn near_npc(game: &Game, room: &Room) -> bool {
    (game.x - (room.left as i32 + NPC_OX)).abs() <= 2
}
