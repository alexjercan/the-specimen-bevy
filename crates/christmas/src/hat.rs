use bevy::{prelude::*, world_serialization::WorldAssetRoot};
use gameplay::monster::MONSTER_HEAD_JOINT;

use crate::ChristmasAssets;

// NOTE: head joint space; derived from the approved gallery pose (hat at 0, 2.0, 0.06, yaw 2.6, scale 0.7 over the monster at scale 0.42).
pub const SANTA_HAT_ON_HEAD: Transform = Transform {
    translation: Vec3::new(-166.6015, 479.5442, -33.3346),
    rotation: Quat::from_xyzw(-0.170_134_2, 0.461_848_1, 0.300_901_3, 0.816_828_7),
    scale: Vec3::splat(3_086.681),
};

#[derive(Component)]
pub struct SantaHat;

pub struct SantaHatPlugin;

impl Plugin for SantaHatPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            PostUpdate,
            crown_monster.run_if(resource_exists::<ChristmasAssets>),
        );
    }
}

fn crown_monster(
    joints: Query<(Entity, &Name), Added<Name>>,
    assets: Res<ChristmasAssets>,
    mut commands: Commands,
) {
    for (joint, name) in &joints {
        if name.as_str() != MONSTER_HEAD_JOINT {
            continue;
        }
        commands.spawn((
            Name::new("christmas santa_hat"),
            SantaHat,
            WorldAssetRoot(assets.santa_hat.clone()),
            SANTA_HAT_ON_HEAD,
            ChildOf(joint),
        ));
    }
}
