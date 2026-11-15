use bevy::{
    audio::{PlaybackSettings, SpatialScale},
    prelude::*,
};

use super::{volume, AudioGain, AudioPaused, Bus, Volumes};

const AMBIENT_SPATIAL_SCALE: f32 = 0.3;

#[derive(Clone, Debug, PartialEq)]
pub struct AmbientEmitter {
    pub source: Entity,
    pub handle: Handle<AudioSource>,
    pub volume: f32,
    pub spatial: bool,
}

#[derive(Resource, Default)]
pub struct AmbientEmitters(pub Vec<AmbientEmitter>);

#[derive(Component, Clone, Debug, PartialEq)]
pub struct AmbientLoop {
    pub handle: Handle<AudioSource>,
    pub volume: f32,
}

#[derive(Resource, Default)]
pub struct AmbienceActive(pub bool);

#[derive(SystemSet, Debug, Hash, PartialEq, Eq, Clone)]
pub struct AmbientUpdate;

#[derive(Component)]
pub(super) struct AmbientVoice(Entity);

pub(super) fn update_ambience(
    active: Res<AmbienceActive>,
    paused: Res<AudioPaused>,
    volumes: Res<Volumes>,
    emitters: Res<AmbientEmitters>,
    loops: Query<(Entity, &AmbientLoop)>,
    playing: Query<(Entity, &AmbientVoice)>,
    mut commands: Commands,
) {
    if !active.0 {
        for (entity, _) in &playing {
            commands.entity(entity).despawn();
        }
        return;
    }
    let looped: Vec<AmbientEmitter> = loops
        .iter()
        .map(|(source, ambient)| AmbientEmitter {
            source,
            handle: ambient.handle.clone(),
            volume: ambient.volume,
            spatial: true,
        })
        .collect();
    let sources: Vec<&AmbientEmitter> = emitters.0.iter().chain(&looped).collect();
    for (entity, voice) in &playing {
        if !sources.iter().any(|source| source.source == voice.0) {
            commands.entity(entity).despawn();
        }
    }
    for source in sources {
        if playing.iter().any(|(_, voice)| voice.0 == source.source) {
            continue;
        }
        let mut playback =
            PlaybackSettings::LOOP.with_volume(volume(&volumes, Bus::World, source.volume));
        if source.spatial {
            playback = playback
                .with_spatial(true)
                .with_spatial_scale(SpatialScale::new(AMBIENT_SPATIAL_SCALE));
        }
        if paused.0 {
            playback = playback.paused();
        }
        if let Ok(mut parent) = commands.get_entity(source.source) {
            parent.with_children(|children| {
                children.spawn((
                    AmbientVoice(source.source),
                    Bus::World,
                    AudioGain(source.volume),
                    AudioPlayer::new(source.handle.clone()),
                    playback,
                    Transform::IDENTITY,
                ));
            });
        }
    }
}
