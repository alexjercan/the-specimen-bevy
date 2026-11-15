mod decor;
mod fuse;
mod hat;
mod sounds;

use bevy::{prelude::*, world_serialization::WorldAsset};
use bevy_asset_loader::prelude::*;
use game_assets::GameAssetsState;

pub use decor::{
    decor_for, spawn_decor, ChristmasDecor, Decor, ADVENT_WREATH, BAUBLE_HANGING, BAUBLE_SET,
    BAUBLE_SHATTERED, CANDY_CANE, CHRISTMAS_TREE, CHRISTMAS_TREE_SMALL, DECOR, GINGERBREAD_MAN,
    HAND_BELL, MISTLETOE, PLANT_TREE_SCALE, PRESENT_OPEN, PRESENT_SMALL, PRESENT_STACK,
    PRESENT_TALL, SANTA_HAT, SIGN_TINSEL, SLEIGH_BELLS, SNOW_GLOBE, STOCKING, STRING_LIGHTS,
    TINSEL_SWAG, WREATH,
};
pub use fuse::{ChristmasFuses, CANDY_CANE_FUSE, PEPPERMINT_FUSE};
pub use hat::{SantaHat, SantaHatPlugin, SANTA_HAT_ON_HEAD};
pub use sounds::{ChristmasBell, BELL_RANGE, GLOBE_VOLUME};

pub const CHRISTMAS_MODULES: [&str; 24] = [
    CANDY_CANE_FUSE,
    PEPPERMINT_FUSE,
    CHRISTMAS_TREE,
    CHRISTMAS_TREE_SMALL,
    PRESENT_SMALL,
    PRESENT_TALL,
    PRESENT_STACK,
    PRESENT_OPEN,
    SNOW_GLOBE,
    BAUBLE_SET,
    BAUBLE_HANGING,
    BAUBLE_SHATTERED,
    TINSEL_SWAG,
    SIGN_TINSEL,
    STRING_LIGHTS,
    WREATH,
    STOCKING,
    MISTLETOE,
    GINGERBREAD_MAN,
    CANDY_CANE,
    ADVENT_WREATH,
    SANTA_HAT,
    HAND_BELL,
    SLEIGH_BELLS,
];

#[derive(AssetCollection, Resource)]
pub struct ChristmasAssets {
    #[asset(path = "christmas/candy_cane_fuse.glb#Scene0")]
    pub candy_cane_fuse: Handle<WorldAsset>,
    #[asset(path = "christmas/peppermint_fuse.glb#Scene0")]
    pub peppermint_fuse: Handle<WorldAsset>,
    #[asset(path = "christmas/christmas_tree.glb#Scene0")]
    pub christmas_tree: Handle<WorldAsset>,
    #[asset(path = "christmas/christmas_tree_small.glb#Scene0")]
    pub christmas_tree_small: Handle<WorldAsset>,
    #[asset(path = "christmas/present_small.glb#Scene0")]
    pub present_small: Handle<WorldAsset>,
    #[asset(path = "christmas/present_tall.glb#Scene0")]
    pub present_tall: Handle<WorldAsset>,
    #[asset(path = "christmas/present_stack.glb#Scene0")]
    pub present_stack: Handle<WorldAsset>,
    #[asset(path = "christmas/present_open.glb#Scene0")]
    pub present_open: Handle<WorldAsset>,
    #[asset(path = "christmas/snow_globe.glb#Scene0")]
    pub snow_globe: Handle<WorldAsset>,
    #[asset(path = "christmas/bauble_set.glb#Scene0")]
    pub bauble_set: Handle<WorldAsset>,
    #[asset(path = "christmas/bauble_hanging.glb#Scene0")]
    pub bauble_hanging: Handle<WorldAsset>,
    #[asset(path = "christmas/bauble_shattered.glb#Scene0")]
    pub bauble_shattered: Handle<WorldAsset>,
    #[asset(path = "christmas/tinsel_swag.glb#Scene0")]
    pub tinsel_swag: Handle<WorldAsset>,
    #[asset(path = "christmas/sign_tinsel.glb#Scene0")]
    pub sign_tinsel: Handle<WorldAsset>,
    #[asset(path = "christmas/string_lights.glb#Scene0")]
    pub string_lights: Handle<WorldAsset>,
    #[asset(path = "christmas/wreath.glb#Scene0")]
    pub wreath: Handle<WorldAsset>,
    #[asset(path = "christmas/stocking.glb#Scene0")]
    pub stocking: Handle<WorldAsset>,
    #[asset(path = "christmas/mistletoe.glb#Scene0")]
    pub mistletoe: Handle<WorldAsset>,
    #[asset(path = "christmas/gingerbread_man.glb#Scene0")]
    pub gingerbread_man: Handle<WorldAsset>,
    #[asset(path = "christmas/candy_cane.glb#Scene0")]
    pub candy_cane: Handle<WorldAsset>,
    #[asset(path = "christmas/advent_wreath.glb#Scene0")]
    pub advent_wreath: Handle<WorldAsset>,
    #[asset(path = "christmas/santa_hat.glb#Scene0")]
    pub santa_hat: Handle<WorldAsset>,
    #[asset(path = "christmas/hand_bell.glb#Scene0")]
    pub hand_bell: Handle<WorldAsset>,
    #[asset(path = "christmas/sleigh_bells.glb#Scene0")]
    pub sleigh_bells: Handle<WorldAsset>,
    #[asset(path = "sounds/christmas/bell-ding.ogg")]
    pub bell_ding: Handle<AudioSource>,
    #[asset(path = "sounds/christmas/silent-night.ogg")]
    pub silent_night: Handle<AudioSource>,
}

impl ChristmasAssets {
    pub fn module(&self, name: &str) -> Option<&Handle<WorldAsset>> {
        match name {
            CANDY_CANE_FUSE => Some(&self.candy_cane_fuse),
            PEPPERMINT_FUSE => Some(&self.peppermint_fuse),
            CHRISTMAS_TREE => Some(&self.christmas_tree),
            CHRISTMAS_TREE_SMALL => Some(&self.christmas_tree_small),
            PRESENT_SMALL => Some(&self.present_small),
            PRESENT_TALL => Some(&self.present_tall),
            PRESENT_STACK => Some(&self.present_stack),
            PRESENT_OPEN => Some(&self.present_open),
            SNOW_GLOBE => Some(&self.snow_globe),
            BAUBLE_SET => Some(&self.bauble_set),
            BAUBLE_HANGING => Some(&self.bauble_hanging),
            BAUBLE_SHATTERED => Some(&self.bauble_shattered),
            TINSEL_SWAG => Some(&self.tinsel_swag),
            SIGN_TINSEL => Some(&self.sign_tinsel),
            STRING_LIGHTS => Some(&self.string_lights),
            WREATH => Some(&self.wreath),
            STOCKING => Some(&self.stocking),
            MISTLETOE => Some(&self.mistletoe),
            GINGERBREAD_MAN => Some(&self.gingerbread_man),
            CANDY_CANE => Some(&self.candy_cane),
            ADVENT_WREATH => Some(&self.advent_wreath),
            SANTA_HAT => Some(&self.santa_hat),
            HAND_BELL => Some(&self.hand_bell),
            SLEIGH_BELLS => Some(&self.sleigh_bells),
            _ => None,
        }
    }
}

pub struct ChristmasPlugin;

impl Plugin for ChristmasPlugin {
    fn build(&self, app: &mut App) {
        app.configure_loading_state(
            LoadingStateConfig::new(GameAssetsState::Loading).load_collection::<ChristmasAssets>(),
        )
        .add_plugins((
            fuse::ChristmasFusePlugin,
            decor::DecorPlugin,
            SantaHatPlugin,
            sounds::ChristmasSoundsPlugin,
        ));
    }
}
