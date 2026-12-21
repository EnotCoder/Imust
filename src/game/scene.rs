use std::time::Duration;

pub const MENU_ITEMS: [&str; 2] = ["Играть", "Выход"];

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Scene {
    Menu,         // главное меню
    RoadCrossing, // ролик на улице
    Entrance,     // подъезд
}

impl Scene {
    pub fn is_cutscene(self) -> bool {
        self.duration().is_some()
    }

    // сколько длится ролик; None — обычная сцена
    pub fn duration(self) -> Option<Duration> {
        match self {
            Scene::Menu => None,
            Scene::RoadCrossing => Some(Duration::from_secs(6)),
            Scene::Entrance => None,
        }
    }

    pub fn next(self) -> Option<Scene> {
        match self {
            Scene::Menu => Some(Scene::RoadCrossing),
            Scene::RoadCrossing => Some(Scene::Entrance),
            Scene::Entrance => None,
        }
    }
}
