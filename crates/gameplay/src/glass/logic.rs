use bevy::prelude::*;
use game_audio::{Curve, Falloff};

use crate::{
    audible::{Audible, Origin},
    facility::{Module, Prop},
    player::PlayerController,
};

pub const GLASS_STEP: f32 = 0.6;
pub const GLASS_REARM: f32 = 1.2;
const GLASS_FALLOFF: Falloff = Falloff {
    range: 10.0,
    scale: 0.3,
    curve: Curve::InverseSquare {
        gain: 0.7,
        coefficient: 0.06,
    },
};

#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct GlassPatch {
    pub armed: bool,
}

impl Default for GlassPatch {
    fn default() -> Self {
        Self { armed: true }
    }
}

#[derive(Message, Clone, Copy, Debug, PartialEq)]
pub struct GlassCue {
    pub patch: Entity,
}

impl Audible for GlassCue {
    fn name(&self) -> Option<&'static str> {
        Some("glass_crunch")
    }

    fn origin(&self) -> Origin {
        Origin::From(self.patch)
    }

    fn falloff(&self) -> Falloff {
        GLASS_FALLOFF
    }
}

pub struct GlassPlugin;

impl Plugin for GlassPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<GlassCue>()
            .add_observer(arm_floor_glass)
            .add_systems(Update, step_on_glass);
    }
}

fn arm_floor_glass(added: On<Add<Prop>>, props: Query<&Prop>, mut commands: Commands) {
    if props
        .get(added.entity)
        .is_ok_and(|prop| prop.0 == Module::FloorGlass)
    {
        commands.entity(added.entity).insert(GlassPatch::default());
    }
}

fn step_on_glass(
    player: Single<&Transform, With<PlayerController>>,
    mut patches: Query<(Entity, &GlobalTransform, &mut GlassPatch)>,
    mut cues: MessageWriter<GlassCue>,
) {
    let feet = player.translation.xz();
    for (patch, transform, mut glass) in &mut patches {
        let distance = transform.translation().xz().distance(feet);
        if glass.armed && distance <= GLASS_STEP {
            glass.armed = false;
            cues.write(GlassCue { patch });
        } else if !glass.armed && distance >= GLASS_REARM {
            glass.armed = true;
        }
    }
}
