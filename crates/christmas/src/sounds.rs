use bevy::prelude::*;
use game_audio::{Curve, Falloff, PlaySound};
use gameplay::player::PlayerController;

use crate::ChristmasAssets;

pub const BELL_RANGE: f32 = 7.0;
pub const GLOBE_VOLUME: f32 = 0.01;
const BELL_WAIT_MIN: f32 = 8.0;
const BELL_WAIT_SPAN: f32 = 14.0;
const BELL_OFFSET: Vec3 = Vec3::new(0.0, 0.15, 0.0);
const BELL_FALLOFF: Falloff = Falloff {
    range: 12.0,
    scale: 0.3,
    curve: Curve::InverseSquare {
        gain: 0.35,
        coefficient: 0.08,
    },
};

#[derive(Component, Default)]
pub struct ChristmasBell {
    pub wait: Timer,
}

#[derive(Resource)]
struct BellRng(u64);

impl BellRng {
    fn wait(&mut self) -> f32 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        BELL_WAIT_MIN + BELL_WAIT_SPAN * (x >> 40) as f32 / (1u64 << 24) as f32
    }
}

pub(crate) struct ChristmasSoundsPlugin;

impl Plugin for ChristmasSoundsPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(BellRng(0x9E37_79B9_7F4A_7C15))
            .add_systems(
                Update,
                ring_bells.run_if(resource_exists::<ChristmasAssets>),
            );
    }
}

fn ring_bells(
    time: Res<Time>,
    player: Single<&Transform, With<PlayerController>>,
    mut bells: Query<(Entity, &GlobalTransform, &mut ChristmasBell)>,
    mut rng: ResMut<BellRng>,
    assets: Res<ChristmasAssets>,
    mut sounds: MessageWriter<PlaySound>,
) {
    for (entity, transform, mut bell) in &mut bells {
        if bell.wait.duration().is_zero() {
            bell.wait = Timer::from_seconds(rng.wait(), TimerMode::Once);
            continue;
        }
        if !bell.wait.tick(time.delta()).is_finished() {
            continue;
        }
        bell.wait = Timer::from_seconds(rng.wait(), TimerMode::Once);
        if transform.translation().distance(player.translation) <= BELL_RANGE {
            sounds.write(PlaySound::from(
                assets.bell_ding.clone(),
                entity,
                BELL_OFFSET,
                BELL_FALLOFF,
            ));
        }
    }
}
