#![cfg(feature = "christmas")]

use bevy::prelude::*;
use game_app::{AppBuilder, Frontend};
use game_christmas::ChristmasDecor;
use gameplay::facility::Prop;

#[test]
fn headless_builds_skip_the_cosmetic_christmas_theme() {
    let mut app = AppBuilder::new(Frontend::Headless).build();
    app.finish();
    app.cleanup();
    app.update();
    app.update();
    let world = app.world_mut();
    assert!(world.query::<&Prop>().iter(world).count() > 0);
    assert_eq!(
        world
            .query_filtered::<(), With<ChristmasDecor>>()
            .iter(world)
            .count(),
        0
    );
}
