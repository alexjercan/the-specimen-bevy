mod common;

use std::{fs, path::Path};

use bevy::{prelude::*, world_serialization::WorldAssetRoot};
use game_audio::AmbientLoop;
use game_christmas::{
    decor_for, ChristmasAssets, ChristmasBell, ChristmasDecor, ADVENT_WREATH, BAUBLE_SHATTERED,
    CHRISTMAS_TREE, CHRISTMAS_TREE_SMALL, DECOR, HAND_BELL, MISTLETOE, PLANT_TREE_SCALE,
    SIGN_TINSEL, SLEIGH_BELLS, SNOW_GLOBE, STRING_LIGHTS, TINSEL_SWAG,
};
use gameplay::{
    facility::{
        build_first_floor, build_main_menu_background, Module, Prop, PropCollider, FUSE_TABLES,
    },
    glass::GlassPatch,
    interaction::PickupKind,
};

use common::{christmas_app, christmas_assets, level_app};

const LIT: [&str; 3] = [CHRISTMAS_TREE, CHRISTMAS_TREE_SMALL, ADVENT_WREATH];
const OVERHEAD: [&str; 4] = [SIGN_TINSEL, MISTLETOE, TINSEL_SWAG, STRING_LIGHTS];

fn spawn_menu_background(mut commands: Commands) {
    build_main_menu_background(&mut commands);
}

fn props(menu: bool, floor: bool) -> Vec<(Module, Transform)> {
    let mut app = level_app();
    if floor {
        app.add_systems(Startup, build_first_floor);
    }
    if menu {
        app.add_systems(Startup, spawn_menu_background);
    }
    app.update();
    let world = app.world_mut();
    world
        .query::<(&Prop, &Transform)>()
        .iter(world)
        .map(|(prop, transform)| (prop.0, *transform))
        .collect()
}

fn sign_label(module: Module) -> bool {
    matches!(
        module,
        Module::SignLabelBoilerRoom
            | Module::SignLabelStorage
            | Module::SignLabelMaintenance
            | Module::SignLabelUtility
            | Module::SignLabelOffice
            | Module::SignLabelLab
            | Module::SignLabelSecurity
            | Module::SignLabelPrep
            | Module::SignLabelExit
    )
}

fn placed_decor(app: &mut App) -> Vec<Entity> {
    let world = app.world_mut();
    world
        .query_filtered::<Entity, With<ChristmasDecor>>()
        .iter(world)
        .collect()
}

fn module_name(world: &World, entity: Entity) -> String {
    world
        .get::<Name>(entity)
        .unwrap()
        .as_str()
        .strip_prefix("christmas ")
        .expect("decor is named after its module")
        .to_owned()
}

fn manifest(dir: &str) -> serde_json::Value {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../assets")
        .join(dir)
        .join("modules.manifest.json");
    serde_json::from_slice(&fs::read(path).unwrap()).unwrap()
}

fn bounds(entry: &serde_json::Value, key: &str) -> Vec<f32> {
    entry["bounds_bevy"][key]
        .as_array()
        .unwrap()
        .iter()
        .map(|value| value.as_f64().unwrap() as f32)
        .collect()
}

fn stem(module: Module) -> String {
    let mut stem = String::new();
    for (index, character) in format!("{module:?}").char_indices() {
        if character.is_ascii_uppercase() && index > 0 {
            stem.push('_');
        }
        stem.push(character.to_ascii_lowercase());
    }
    stem
}

#[test]
fn every_table_decoration_anchors_to_exactly_one_authored_prop() {
    let props = props(true, true);
    for decor in &DECOR {
        let matches = props
            .iter()
            .filter(|(module, transform)| {
                decor_for(*module, transform)
                    .iter()
                    .any(|placed| std::ptr::eq(*placed, decor))
            })
            .count();
        assert_eq!(
            matches, 1,
            "{} on {:?} at {}",
            decor.module, decor.prop, decor.anchor
        );
    }
    let all: Vec<&str> = props
        .iter()
        .flat_map(|(module, transform)| decor_for(*module, transform))
        .map(|decor| decor.module)
        .collect();
    let count = |module: &str| all.iter().filter(|name| **name == module).count();
    assert_eq!(count(BAUBLE_SHATTERED), 4);
    assert_eq!(count(SNOW_GLOBE), 4);
    assert!(count(HAND_BELL) + count(SLEIGH_BELLS) >= 6);
    assert!(count(STRING_LIGHTS) > count(TINSEL_SWAG));
}

#[test]
fn decorations_stay_clear_of_pickups() {
    let mut app = level_app();
    app.add_systems(Startup, build_first_floor);
    app.update();
    let world = app.world_mut();
    let pickups: Vec<Vec2> = world
        .query_filtered::<&Transform, With<PickupKind>>()
        .iter(world)
        .map(|transform| transform.translation.xz())
        .chain(FUSE_TABLES.iter().map(|table| table.position.xz()))
        .collect();
    let crowded: Vec<String> = props(false, true)
        .iter()
        .flat_map(|(module, transform)| {
            decor_for(*module, transform)
                .into_iter()
                .filter(|decor| !OVERHEAD.contains(&decor.module))
                .map(move |decor| (decor.module, transform.transform_point(decor.offset).xz()))
        })
        .flat_map(|(module, at)| {
            pickups
                .iter()
                .filter(move |pickup| at.distance(**pickup) <= 1.0)
                .map(move |pickup| format!("{module} at {at} crowds a pickup at {pickup}"))
        })
        .collect();
    assert!(crowded.is_empty(), "{}", crowded.join("\n"));
}

#[test]
fn surface_decorations_rest_on_their_prop_tops() {
    let facility = manifest("facility/modules");
    let christmas = manifest("christmas");
    for decor in &DECOR {
        let prop_module = decor.prop.unwrap();
        let prop = &facility["modules"][stem(prop_module)];
        let module = &christmas["modules"][decor.module];
        let label = format!("{} on {:?} at {}", decor.module, prop_module, decor.anchor);
        if prop["snap"] == "wall_mount" {
            assert_eq!(module["snap"], "wall_mount", "{label}");
            assert!(decor.offset.y.abs() <= 0.17, "{label}");
            assert!(decor.offset.z <= bounds(prop, "min")[2] + 1e-3, "{label}");
            continue;
        }
        assert!(bounds(module, "min")[1].abs() < 3e-3, "{label}");
        if decor.offset.y == 0.0 {
            assert!(
                decor.offset.x.abs() >= bounds(prop, "max")[0] - 0.1,
                "{label}"
            );
            continue;
        }
        let top = if prop_module == Module::Workbench {
            0.9
        } else {
            bounds(prop, "max")[1]
        };
        assert!((decor.offset.y - top).abs() < 0.03, "{label}");
        let reach = [0, 2]
            .into_iter()
            .flat_map(|axis| {
                [
                    bounds(module, "min")[axis].abs(),
                    bounds(module, "max")[axis],
                ]
            })
            .fold(0.0_f32, f32::max)
            * decor.scale;
        let (prop_min, prop_max) = (bounds(prop, "min"), bounds(prop, "max"));
        assert!(decor.offset.x - reach >= prop_min[0] - 0.02, "{label}");
        assert!(decor.offset.x + reach <= prop_max[0] + 0.02, "{label}");
        assert!(
            decor.offset.z.abs() + reach <= prop_max[2] + 0.02,
            "{label}"
        );
    }
}

#[test]
fn decorations_spawn_as_visual_children_with_their_light_and_sound_parts() {
    let mut app = christmas_app();
    app.add_systems(Startup, build_first_floor);
    app.update();
    let placed = placed_decor(&mut app);
    let world = app.world_mut();
    let props: Vec<(Entity, Module, Transform)> = world
        .query::<(Entity, &Prop, &Transform)>()
        .iter(world)
        .map(|(entity, prop, transform)| (entity, prop.0, *transform))
        .collect();
    let authored: usize = props
        .iter()
        .map(|(_, module, transform)| decor_for(*module, transform).len())
        .sum();
    assert_eq!(placed.len(), authored);
    let assets = christmas_assets();
    let mut lit = 0;
    for &entity in &placed {
        let decor = world.entity(entity);
        assert!(decor.get::<Prop>().is_none());
        assert!(decor.get::<PropCollider>().is_none());
        assert!(decor.get::<PickupKind>().is_none());
        let parent = decor
            .get::<ChildOf>()
            .expect("decor follows its prop")
            .parent();
        assert!(world.get::<Prop>(parent).is_some());
        let module = module_name(world, entity);
        let children = world.get::<Children>(entity).unwrap();
        let visuals: Vec<_> = children
            .iter()
            .filter_map(|child| world.get::<WorldAssetRoot>(child))
            .collect();
        assert_eq!(visuals.len(), 1);
        assert_eq!(visuals[0].0, *assets.module(&module).unwrap());
        let lights = children
            .iter()
            .filter(|child| world.get::<PointLight>(*child).is_some())
            .count();
        assert_eq!(
            lights,
            usize::from(LIT.contains(&module.as_str())),
            "{module}"
        );
        lit += lights;
        assert_eq!(
            world.get::<ChristmasBell>(entity).is_some(),
            module == HAND_BELL || module == SLEIGH_BELLS,
            "{module}"
        );
        assert_eq!(
            world.get::<GlassPatch>(entity).is_some(),
            module == BAUBLE_SHATTERED,
            "{module}"
        );
        assert_eq!(
            world
                .get::<AmbientLoop>(entity)
                .map(|ambient| ambient.handle.clone()),
            (module == SNOW_GLOBE).then(|| assets.silent_night.clone()),
            "{module}"
        );
        if module == SIGN_TINSEL {
            assert!(sign_label(world.get::<Prop>(parent).unwrap().0));
        }
    }
    let labels = props
        .iter()
        .filter(|(_, module, _)| sign_label(*module))
        .count();
    let tinsel = placed
        .iter()
        .filter(|entity| module_name(world, **entity) == SIGN_TINSEL)
        .count();
    assert!(labels >= 20);
    assert_eq!(tinsel, labels);
    assert!(lit > 0);
}

#[test]
fn main_menu_gets_a_lit_tree_and_tabletop_decor() {
    let mut app = christmas_app();
    app.add_systems(Startup, spawn_menu_background);
    app.update();
    let placed = placed_decor(&mut app);
    let world = app.world();
    let mut modules: Vec<String> = placed
        .iter()
        .map(|&entity| {
            let parent = world.get::<ChildOf>(entity).unwrap().parent();
            assert!(world.get::<Prop>(parent).is_some());
            module_name(world, entity)
        })
        .collect();
    modules.sort();
    assert_eq!(
        modules,
        [
            ADVENT_WREATH,
            CHRISTMAS_TREE,
            CHRISTMAS_TREE_SMALL,
            SNOW_GLOBE
        ]
    );
}

#[test]
fn plant_visuals_become_small_lit_trees_without_changing_their_prop_identity() {
    let mut app = christmas_app();
    app.add_systems(Startup, build_first_floor);
    app.update();
    let before = placed_decor(&mut app).len();
    let plants: Vec<Entity> = {
        let world = app.world_mut();
        world
            .query::<(Entity, &Prop)>()
            .iter(world)
            .filter(|(_, prop)| prop.0 == Module::PottedPlant)
            .map(|(entity, _)| entity)
            .collect()
    };
    assert_eq!(plants.len(), 8);
    let visuals: Vec<Entity> = plants
        .iter()
        .map(|&plant| {
            app.world_mut()
                .spawn((WorldAssetRoot(Handle::default()), ChildOf(plant)))
                .id()
        })
        .collect();
    app.update();
    assert_eq!(placed_decor(&mut app).len(), before + plants.len());
    let world = app.world();
    let assets = world.resource::<ChristmasAssets>();
    for (&plant, &visual) in plants.iter().zip(&visuals) {
        assert_eq!(world.get::<Prop>(plant).unwrap().0, Module::PottedPlant);
        assert_eq!(
            world.get::<WorldAssetRoot>(visual).unwrap().0,
            assets.christmas_tree
        );
        assert_eq!(
            world.get::<Transform>(visual).unwrap().scale,
            Vec3::splat(PLANT_TREE_SCALE)
        );
        assert!(world
            .get::<Children>(visual)
            .unwrap()
            .iter()
            .any(|child| world.get::<PointLight>(child).is_some()));
    }
}
