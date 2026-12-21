use std::time::{Duration, Instant};

pub mod dust;
pub mod obj;
pub mod room;
pub mod scene;

pub use scene::*;
pub use dust::*;
pub use obj::*;
pub use room::*;

#[derive(Clone, Copy, PartialEq)]
pub enum Action {
    Quit,
    Move(i32),
    Up,
    Down,
    Interact,
    Confirm,
    None,
}

pub struct Game {
    pub start: Instant,
    pub last_move: Instant,
    pub x: i32,
    pub dust: Vec<Dust>,
    pub objs: Vec<Obj>,
    pub msg: String,
    pub msg_until: Instant,
    pub scene: Scene,
    pub scene_start: Instant,
    pub menu_index: usize,
}

impl Game {
    pub fn set_scene(&mut self, scene: Scene, now: Instant) {
        self.scene = scene;
        self.scene_start = now;
        self.start = now; // таймер на 25 минут пойдёт с начала сцены
    }

    fn finish_cutscene(&mut self, now: Instant) {
        if let Some(next) = self.scene.next() {
            self.set_scene(next, now);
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
                Obj::new(64, Kind::Stairs),   // лестница
                Obj::new(76, Kind::Door),     // квартира
                Obj::new(86, Kind::Radiator), // батарея
            ],
            msg: String::new(),
            msg_until: now,
            scene: Scene::Menu,
            scene_start: now,
            menu_index: 0,
        }
    }

    pub fn update(&mut self, room: &Room, now: Instant) {
        if let Some(d) = self.scene.duration() {
            if now.duration_since(self.scene_start) >= d {
                self.finish_cutscene(now);
            }
        }
        let min = room.left as i32 + 1;
        let max = (room.right as i32 - 1).max(min);
        self.x = self.x.clamp(min, max);
        self.dust
            .retain(|d| now.duration_since(d.born) < Duration::from_millis(400));
    }

    // возвращает true, если игру нужно завершить
    pub fn apply(&mut self, action: Action, room: &Room, now: Instant) -> bool {
        if self.scene == Scene::Menu {
            let n = MENU_ITEMS.len();
            match action {
                Action::Up => self.menu_index = (self.menu_index + n - 1) % n,
                Action::Down => self.menu_index = (self.menu_index + 1) % n,
                Action::Confirm => {
                    if self.menu_index == 0 {
                        self.finish_cutscene(now);
                    } else {
                        return true;
                    }
                }
                _ => {}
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
            Action::Interact => interact(self, room),
            _ => {}
        }
        false
    }
}

// индекс объекта (ящик или дверь), рядом с которым стоит игрок
pub fn near(game: &Game, room: &Room) -> Option<usize> {
    game.objs.iter().position(|o| {
        (game.x - (room.left as i32 + o.ox)).abs() <= 2
    })
}
