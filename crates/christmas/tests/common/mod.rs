#![allow(dead_code)]

use bevy::{
    asset::uuid::Uuid, platform::collections::HashMap, prelude::*, state::app::StatesPlugin,
    world_serialization::WorldAsset,
};
use bevy_asset_loader::loading_state::{LoadingState, LoadingStateAppExt};
use game_assets::GameAssetsState;
use game_audio::GameAudioPlugin;
use game_christmas::{ChristmasAssets, ChristmasPlugin};
use gameplay::{
    facility::{FacilityAssets, Module},
    fuses::FuseSeed,
    presets::GamePreset,
};

pub fn world_asset(n: u128) -> Handle<WorldAsset> {
    Handle::Uuid(Uuid::from_u128(n), default())
}

pub fn clip(n: u128) -> Handle<AudioSource> {
    Handle::Uuid(Uuid::from_u128(n), default())
}

pub fn fuse_module() -> Handle<WorldAsset> {
    world_asset(1)
}

pub fn christmas_assets() -> ChristmasAssets {
    ChristmasAssets {
        candy_cane_fuse: world_asset(101),
        peppermint_fuse: world_asset(102),
        christmas_tree: world_asset(103),
        christmas_tree_small: world_asset(104),
        present_small: world_asset(105),
        present_tall: world_asset(106),
        present_stack: world_asset(107),
        present_open: world_asset(108),
        snow_globe: world_asset(109),
        bauble_set: world_asset(110),
        bauble_hanging: world_asset(111),
        bauble_shattered: world_asset(112),
        tinsel_swag: world_asset(113),
        sign_tinsel: world_asset(114),
        string_lights: world_asset(115),
        wreath: world_asset(116),
        stocking: world_asset(117),
        mistletoe: world_asset(118),
        gingerbread_man: world_asset(119),
        candy_cane: world_asset(120),
        advent_wreath: world_asset(121),
        santa_hat: world_asset(122),
        hand_bell: world_asset(123),
        sleigh_bells: world_asset(124),
        bell_ding: clip(202),
        silent_night: clip(203),
    }
}

fn facility_assets() -> FacilityAssets {
    FacilityAssets {
        modules: HashMap::from_iter([(Module::FusePickup, fuse_module())]),
    }
}

pub fn level_app() -> App {
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .insert_resource(FuseSeed(7))
        .insert_resource(GamePreset::default());
    app
}

pub fn christmas_app() -> App {
    let mut app = level_app();
    app.add_plugins((AssetPlugin::default(), StatesPlugin, GameAudioPlugin))
        .init_asset::<Mesh>()
        .init_asset::<StandardMaterial>()
        .init_asset::<AudioSource>()
        .insert_state(GameAssetsState::Ready)
        .add_loading_state(LoadingState::new(GameAssetsState::Loading))
        .insert_resource(facility_assets())
        .insert_resource(christmas_assets())
        .add_plugins(ChristmasPlugin);
    app
}
