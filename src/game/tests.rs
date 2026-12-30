use std::time::{Duration, Instant};

use ratatui::layout::Size;

use super::*;

fn room() -> Room {
    Room::new(Size::new(100, 30))
}

fn step(game: &mut Game, action: Action, now: &mut Instant) {
    let room = room();
    game.apply(action, &room, *now);
    game.update(&room, *now);
}

fn finish_transition(game: &mut Game, now: &mut Instant) {
    *now += Duration::from_secs(1);
    game.update(&room(), *now);
}

fn move_to(game: &mut Game, x: i32, now: &mut Instant) {
    while game.x != x {
        let dir = if x > game.x { 1 } else { -1 };
        step(game, Action::Move(dir), now);
    }
}

#[test]
fn acts_progress_with_inventory_from_menu_to_ending() {
    let mut game = Game::new();
    let mut now = Instant::now();

    // Меню -> катсцена -> Акт 1. Вход
    step(&mut game, Action::Confirm, &mut now);
    finish_transition(&mut game, &mut now);
    assert_eq!(game.scene, Scene::RoadCrossing);
    step(&mut game, Action::Confirm, &mut now);
    finish_transition(&mut game, &mut now);
    assert_eq!(game.scene, Scene::Gate);
    assert_eq!(game.scene.act(), Some(Act::Entrance));
    assert_eq!(game.x, 21); // управляем игроком, а не курсором

    // без ключа машина не открывается
    move_to(&mut game, 43, &mut now);
    step(&mut game, Action::Interact, &mut now);
    assert!(!game.act1.guard_distracted);

    // берём ключ (7) -> используем у машины -> дверь
    move_to(&mut game, 26, &mut now);
    step(&mut game, Action::Interact, &mut now);
    assert!(has_item(&game, Item::CarKey));
    assert!(game.inventory.contains(&Item::CarKey));
    step(&mut game, Action::Inventory, &mut now);
    assert!(game.msg.contains("ключ от машины"));

    move_to(&mut game, 43, &mut now);
    step(&mut game, Action::Interact, &mut now);
    assert!(game.act1.guard_distracted);
    assert!(game.act1.guard_walk.is_some());
    assert_eq!(game.act1.guard_x(now), 16); // только начал идти

    move_to(&mut game, 64, &mut now);
    step(&mut game, Action::Interact, &mut now);
    finish_transition(&mut game, &mut now);
    assert_eq!(game.scene, Scene::ConciergeHall);

    // заходим в комнату консьержки через <<C>>
    move_to(&mut game, 18, &mut now);
    step(&mut game, Action::Interact, &mut now);
    finish_transition(&mut game, &mut now);
    assert_eq!(game.scene, Scene::ConciergeRoom);

    // телефон (=) -> консьержка идёт в <<P>>
    move_to(&mut game, 21, &mut now);
    step(&mut game, Action::Interact, &mut now);
    assert!(has_item(&game, Item::Phone));
    assert!(game.act1.phone_ring);

    // пока она идёт, запереть нельзя
    move_to(&mut game, 56, &mut now);
    step(&mut game, Action::Interact, &mut now);
    assert!(!game.act1.concierge_locked);
    now += Duration::from_secs(2);
    game.update(&room(), now);
    assert_eq!(game.act1.concierge_x(now), 56);
    step(&mut game, Action::Interact, &mut now);
    assert!(game.act1.concierge_locked);

    // ключ от лифта (+) и выход через <<C>>
    move_to(&mut game, 41, &mut now);
    step(&mut game, Action::Interact, &mut now);
    assert!(has_item(&game, Item::ElevatorKey));
    move_to(&mut game, 11, &mut now);
    step(&mut game, Action::Interact, &mut now);
    finish_transition(&mut game, &mut now);
    assert_eq!(game.scene, Scene::ToElevator);

    // лифт открывается с ключом (+)
    move_to(&mut game, 66, &mut now);
    step(&mut game, Action::Interact, &mut now);
    finish_transition(&mut game, &mut now);

    // Акт 2. Этажи — прежний подъезд с лифтом и NPC
    assert_eq!(game.scene, Scene::Floors);
    assert_eq!(game.scene.act(), Some(Act::Floors));
    assert_eq!(game.inventory.len(), 3);
    move_to(&mut game, room().left as i32 + NPC_OX, &mut now);
    step(&mut game, Action::Say, &mut now);
    assert_eq!(game.msg, "Привет!");

    // лифт запускает концовку, Enter из неё завершает игру
    move_to(&mut game, room().left as i32 + 50, &mut now);
    step(&mut game, Action::Interact, &mut now);
    finish_transition(&mut game, &mut now);
    assert_eq!(game.scene, Scene::Ending);
    now += Duration::from_millis(500);
    let exit_at = now;
    assert!(game.apply(Action::Confirm, &room(), exit_at));
}

#[test]
fn act1_maps_match_the_plan() {
    for loc in ACT1_ROOMS {
        assert_eq!(loc.rows.len(), MAP_ROWS);
        assert!(loc.rows.iter().all(|r| r.chars().count() as i32 == MAP_COLS));
        for spot in loc.spots {
            assert!((1..MAP_COLS - 1).contains(&spot.ox));
        }
        if let Some((fc, _)) = loc.figure {
            // в схеме на этой колонке действительно стоит голова персонажа
            assert_eq!(loc.rows[5].chars().nth(fc as usize), Some('O'));
        }
    }
}
