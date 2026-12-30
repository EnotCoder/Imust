use std::time::Duration;

use super::act::{ACT1_ROOMS, Act, Act1Room};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Scene {
    Menu,          // главное меню
    RoadCrossing,  // ролик на улице
    Gate,          // Акт 1. Вход
    ConciergeHall, // Акт 1. Ну вот и консьерж
    ConciergeRoom, // Акт 1. Не званный гость у консьержки
    ToElevator,    // Акт 1. Пора покататься на лифте
    Floors,        // Акт 2. Этажи (подъезд с лифтом)
    Ending,        // финальный экран
}

impl Scene {
    pub fn is_cutscene(self) -> bool {
        self.duration().is_some()
    }

    // сколько длится ролик; None — обычная сцена
    pub fn duration(self) -> Option<Duration> {
        match self {
            Scene::RoadCrossing => Some(Duration::from_secs(6)),
            _ => None,
        }
    }

    pub fn next(self) -> Option<Scene> {
        match self {
            Scene::Menu => Some(Scene::RoadCrossing),
            Scene::RoadCrossing => Some(Scene::Gate),
            Scene::Gate => Some(Scene::ConciergeHall),
            Scene::ConciergeHall => Some(Scene::ConciergeRoom),
            Scene::ConciergeRoom => Some(Scene::ToElevator),
            Scene::ToElevator => Some(Scene::Floors),
            Scene::Floors => Some(Scene::Ending),
            Scene::Ending => None,
        }
    }

    /// К какому акту относится сцена (у меню, ролика и концовки акта нет).
    pub fn act(self) -> Option<Act> {
        match self {
            Scene::Gate | Scene::ConciergeHall | Scene::ConciergeRoom | Scene::ToElevator => {
                Some(Act::Entrance)
            }
            Scene::Floors => Some(Act::Floors),
            _ => None,
        }
    }

    /// Комната Акта 1 с готовой ASCII-картой из плана.
    pub fn location(self) -> Option<&'static Act1Room> {
        match self {
            Scene::Gate => Some(&ACT1_ROOMS[0]),
            Scene::ConciergeHall => Some(&ACT1_ROOMS[1]),
            Scene::ConciergeRoom => Some(&ACT1_ROOMS[2]),
            Scene::ToElevator => Some(&ACT1_ROOMS[3]),
            _ => None,
        }
    }

    pub fn title(self) -> &'static str {
        match self.location() {
            Some(loc) => loc.title,
            None => match self {
                Scene::Floors => "Подъезд с лифтом",
                _ => "",
            },
        }
    }
}
