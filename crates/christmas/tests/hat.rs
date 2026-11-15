mod common;

use bevy::{prelude::*, world_serialization::WorldAssetRoot};
use game_christmas::{SantaHat, SANTA_HAT_ON_HEAD};
use gameplay::monster::MONSTER_HEAD_JOINT;

use common::{christmas_app, christmas_assets};

#[test]
fn only_the_monster_head_joint_wears_the_santa_hat() {
    let mut app = christmas_app();
    let world = app.world_mut();
    let head = world.spawn(Name::new(MONSTER_HEAD_JOINT)).id();
    let neck = world.spawn(Name::new("C_Neck_J_022")).id();
    app.update();
    app.update();
    let world = app.world_mut();
    let hats: Vec<(Entity, Handle<_>, Transform)> = world
        .query_filtered::<(&ChildOf, &WorldAssetRoot, &Transform), With<SantaHat>>()
        .iter(world)
        .map(|(parent, root, transform)| (parent.parent(), root.0.clone(), *transform))
        .collect();
    assert_eq!(
        hats,
        [(head, christmas_assets().santa_hat, SANTA_HAT_ON_HEAD)]
    );
    assert!(world.get::<Children>(neck).is_none());
}

#[test]
fn santa_hat_cancels_the_head_joint_scale_with_a_uniform_scale() {
    let scale = SANTA_HAT_ON_HEAD.scale;
    assert_eq!(scale.x, scale.y);
    assert_eq!(scale.y, scale.z);
    assert!(SANTA_HAT_ON_HEAD.rotation.is_normalized());
}
