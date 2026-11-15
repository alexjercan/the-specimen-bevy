use bevy::{
    prelude::*,
    world_serialization::{WorldAsset, WorldAssetRoot},
};
use gameplay::facility::{FacilityAssets, Module};

use crate::ChristmasAssets;

pub const CANDY_CANE_FUSE: &str = "candy_cane_fuse";
pub const PEPPERMINT_FUSE: &str = "peppermint_fuse";

#[derive(Resource, Clone, Debug)]
pub struct ChristmasFuses {
    pub fuse: AssetId<WorldAsset>,
    pub sweets: [Handle<WorldAsset>; 2],
}

#[derive(Resource, Default)]
struct FuseTurn(usize);

pub(crate) struct ChristmasFusePlugin;

impl Plugin for ChristmasFusePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<FuseTurn>().add_systems(
            Update,
            prepare_fuses.run_if(resource_added::<FacilityAssets>),
        );
    }
}

fn prepare_fuses(
    facility: Res<FacilityAssets>,
    christmas: Res<ChristmasAssets>,
    mut commands: Commands,
) {
    let fuse = facility
        .module(Module::FusePickup)
        .unwrap_or_else(|| panic!("missing fuse module: {:?}", Module::FusePickup));
    commands.insert_resource(ChristmasFuses {
        fuse: fuse.id(),
        sweets: [
            christmas.candy_cane_fuse.clone(),
            christmas.peppermint_fuse.clone(),
        ],
    });
    commands.add_observer(wrap_fuse);
}

fn wrap_fuse(
    inserted: On<Insert<WorldAssetRoot>>,
    fuses: Res<ChristmasFuses>,
    mut turn: ResMut<FuseTurn>,
    mut roots: Query<&mut WorldAssetRoot>,
) {
    let Ok(mut root) = roots.get_mut(inserted.entity) else {
        return;
    };
    if root.0.id() != fuses.fuse {
        return;
    }
    root.0 = fuses.sweets[turn.0 % fuses.sweets.len()].clone();
    turn.0 += 1;
}
