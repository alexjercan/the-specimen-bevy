mod common;

use std::time::Duration;

use bevy::{prelude::*, time::TimeUpdateStrategy};
use game_audio::{Placement, PlaySound};
use game_christmas::{ChristmasBell, BELL_RANGE};
use gameplay::player::PlayerController;

use common::{christmas_app, christmas_assets};

#[derive(Resource, Default)]
struct Heard(Vec<PlaySound>);

fn listen(mut sounds: MessageReader<PlaySound>, mut heard: ResMut<Heard>) {
    heard.0.extend(sounds.read().cloned());
}

fn sound_app() -> App {
    let mut app = christmas_app();
    app.add_plugins(TransformPlugin)
        .init_resource::<Heard>()
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
            250,
        )))
        .add_systems(PostUpdate, listen);
    app
}

fn heard(app: &mut App) -> Vec<PlaySound> {
    std::mem::take(&mut app.world_mut().resource_mut::<Heard>().0)
}

#[test]
fn bells_ring_now_and_then_only_while_the_player_is_near() {
    let mut app = sound_app();
    let world = app.world_mut();
    world.spawn((PlayerController, Transform::IDENTITY));
    let near = world
        .spawn((
            ChristmasBell::default(),
            Transform::from_xyz(BELL_RANGE - 1.0, 1.0, 0.0),
        ))
        .id();
    world.spawn((
        ChristmasBell::default(),
        Transform::from_xyz(BELL_RANGE + 3.0, 1.0, 0.0),
    ));
    let mut rings = Vec::new();
    for _ in 0..4 * 120 {
        app.update();
        rings.extend(heard(&mut app));
    }
    assert!(rings.len() >= 4, "{} rings in two minutes", rings.len());
    assert!(rings.len() <= 16, "{} rings in two minutes", rings.len());
    let bell = christmas_assets().bell_ding;
    for ring in &rings {
        assert_eq!(ring.handle, bell);
        assert!(matches!(ring.placement, Placement::From { source, .. } if source == near));
    }
}
