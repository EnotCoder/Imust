use std::time::Duration;

#[derive(Clone, Copy, PartialEq)]
pub enum Scene {
    RoadCrossing, // ролик
    Entrance,     // игра у подъезда
}

impl Scene {
    pub fn is_cutscene(self) -> bool {
        self.duration().is_some()
    }

    // сколько длится ролик; None — обычная игровая сцена
    pub fn duration(self) -> Option<Duration> {
        match self {
            Scene::RoadCrossing => Some(Duration::from_secs(6)),
            Scene::Entrance => None,
        }
    }

    pub fn next(self) -> Option<Scene> {
        match self {
            Scene::RoadCrossing => Some(Scene::Entrance),
            Scene::Entrance => None,
        }
    }
}