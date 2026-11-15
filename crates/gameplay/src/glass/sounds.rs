use bevy::prelude::*;
use game_audio::PlaySound;

use super::logic::GlassCue;
use crate::audible::Audible;

#[derive(Resource)]
pub struct GlassSounds {
    pub crunch: Handle<AudioSource>,
}

// NOTE: app glue inserts GlassSounds once the loader is ready; this plugin never inits it.
pub struct GlassSoundsPlugin;

impl Plugin for GlassSoundsPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            play_glass_cues.run_if(resource_exists::<GlassSounds>),
        );
    }
}

fn play_glass_cues(
    mut cues: MessageReader<GlassCue>,
    sounds: Res<GlassSounds>,
    mut play: MessageWriter<PlaySound>,
) {
    for cue in cues.read() {
        play.write(PlaySound::from(
            sounds.crunch.clone(),
            cue.patch,
            Vec3::ZERO,
            cue.falloff(),
        ));
    }
}
