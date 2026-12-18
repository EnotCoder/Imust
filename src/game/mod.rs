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
    Interact,
    None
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
            x: 10,
            dust: Vec::new(),
            objs: vec![
                Obj::new(8, Kind::Door),
                Obj::new(16, Kind::Torch),
                Obj::new(26, Kind::Crate),
                Obj::new(40, Kind::Torch),
                Obj::new(52, Kind::Crate),
                Obj::new(64, Kind::Torch),
                Obj::new(72, Kind::Crate),
                Obj::new(88, Kind::Door),
            ],
            msg: String::new(),
            msg_until: now,
            scene: Scene::RoadCrossing,
            scene_start: now,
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
    
    pub fn apply(&mut self, action: Action, room: &Room, now: Instant) {
        if self.scene.is_cutscene() {
            if action == Action::Interact {
                self.finish_cutscene(now);
            }
            return;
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
    }
}

// индекс объекта (ящик или дверь), рядом с которым стоит игрок
pub fn near(game: &Game, room: &Room) -> Option<usize> {
    game.objs.iter().position(|o| {
        o.kind != Kind::Torch && (game.x - (room.left as i32 + o.ox)).abs() <= 2
    })
}