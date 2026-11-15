mod common;

use bevy::{asset::uuid::Uuid, prelude::*};
use game_audio::{Bus, GameAudioPlugin, Placement, PlaySound};
use gameplay::{
    audible::Audible,
    facility::{build_first_floor, Module, Prop},
    glass::{
        GlassCue, GlassPatch, GlassPlugin, GlassSounds, GlassSoundsPlugin, GLASS_REARM, GLASS_STEP,
    },
    player::PlayerController,
};

#[derive(Resource, Default)]
struct Heard(Vec<GlassCue>);

fn listen(mut cues: MessageReader<GlassCue>, mut heard: ResMut<Heard>) {
    heard.0.extend(cues.read().copied());
}

fn app() -> App {
    let mut app = common::level_app();
    app.add_plugins((TransformPlugin, GlassPlugin))
        .init_resource::<Heard>()
        .add_systems(PostUpdate, listen);
    app
}

fn heard(app: &mut App) -> Vec<GlassCue> {
    std::mem::take(&mut app.world_mut().resource_mut::<Heard>().0)
}

#[test]
fn floor_glass_props_are_armed_and_other_props_are_not() {
    let mut app = app();
    let glass = app.world_mut().spawn(Prop(Module::FloorGlass)).id();
    let papers = app.world_mut().spawn(Prop(Module::ClutterPapers)).id();
    app.update();
    assert_eq!(
        app.world().get::<GlassPatch>(glass),
        Some(&GlassPatch { armed: true })
    );
    assert!(app.world().get::<GlassPatch>(papers).is_none());
}

#[test]
fn stepping_on_glass_crunches_once_until_the_player_steps_away() {
    let mut app = app();
    let player = app
        .world_mut()
        .spawn((PlayerController, Transform::from_xyz(3.0, 0.0, 0.0)))
        .id();
    let glass = app
        .world_mut()
        .spawn((GlassPatch::default(), Transform::IDENTITY))
        .id();
    let walk = |app: &mut App, x: f32| {
        app.world_mut()
            .get_mut::<Transform>(player)
            .unwrap()
            .translation
            .x = x;
        app.update();
        app.update();
        heard(app)
    };
    let crunch = vec![GlassCue { patch: glass }];
    assert_eq!(walk(&mut app, 3.0), vec![]);
    assert_eq!(walk(&mut app, GLASS_STEP - 0.1), crunch);
    assert_eq!(walk(&mut app, 0.0), vec![]);
    assert_eq!(walk(&mut app, GLASS_REARM - 0.2), vec![]);
    assert_eq!(walk(&mut app, 0.1), vec![]);
    assert_eq!(walk(&mut app, GLASS_REARM + 0.2), vec![]);
    assert_eq!(walk(&mut app, 0.2), crunch);
}

#[test]
fn glass_cues_play_the_crunch_from_the_patch_on_the_world_bus() {
    let mut app = App::new();
    app.add_plugins((
        MinimalPlugins,
        GameAudioPlugin,
        GlassPlugin,
        GlassSoundsPlugin,
    ));
    let crunch = Handle::<AudioSource>::Uuid(Uuid::from_u128(70), default());
    app.insert_resource(GlassSounds {
        crunch: crunch.clone(),
    });
    let patch = app.world_mut().spawn(Transform::IDENTITY).id();
    let cue = GlassCue { patch };
    app.world_mut().write_message(cue);
    app.update();
    let played: Vec<PlaySound> = app
        .world_mut()
        .resource_mut::<Messages<PlaySound>>()
        .drain()
        .collect();
    assert_eq!(played.len(), 1);
    assert_eq!(played[0].handle, crunch);
    assert_eq!(played[0].bus, Bus::World);
    assert_eq!(
        played[0].placement,
        Placement::From {
            source: patch,
            offset: Vec3::ZERO,
            falloff: cue.falloff(),
        }
    );
}

#[test]
fn the_first_floor_has_four_armed_glass_patches() {
    let mut app = app();
    app.add_systems(Startup, build_first_floor);
    app.update();
    let patches = app
        .world_mut()
        .query_filtered::<&Prop, With<GlassPatch>>()
        .iter(app.world())
        .filter(|prop| prop.0 == Module::FloorGlass)
        .count();
    assert_eq!(patches, 4);
}
