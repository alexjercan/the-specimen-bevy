mod common;

use bevy::world_serialization::WorldAssetRoot;
use game_christmas::ChristmasFuses;

use common::{christmas_app, christmas_assets, fuse_module, world_asset};

#[test]
fn fuse_visuals_alternate_between_candy_cane_and_peppermint() {
    let fuse = fuse_module();
    let other = world_asset(3);
    let assets = christmas_assets();
    let mut app = christmas_app();
    app.update();

    let fuses = app.world().resource::<ChristmasFuses>();
    assert_eq!(fuses.fuse, fuse.id());

    let world = app.world_mut();
    let wrapped: Vec<_> = (0..4)
        .map(|_| world.spawn(WorldAssetRoot(fuse.clone())).id())
        .collect();
    let untouched = world.spawn(WorldAssetRoot(other.clone())).id();
    world.flush();
    let sweets: Vec<_> = wrapped
        .iter()
        .map(|entity| world.get::<WorldAssetRoot>(*entity).unwrap().0.clone())
        .collect();
    assert_eq!(
        sweets,
        [
            assets.candy_cane_fuse.clone(),
            assets.peppermint_fuse.clone(),
            assets.candy_cane_fuse.clone(),
            assets.peppermint_fuse,
        ]
    );
    assert_eq!(world.get::<WorldAssetRoot>(untouched).unwrap().0, other);
}
