use std::f32::consts::PI;

use bevy::{prelude::*, world_serialization::WorldAssetRoot};
use game_audio::AmbientLoop;
use gameplay::{
    facility::{Module, Prop},
    glass::GlassPatch,
};

use crate::{
    sounds::{ChristmasBell, GLOBE_VOLUME},
    ChristmasAssets,
};

pub const CHRISTMAS_TREE: &str = "christmas_tree";
pub const CHRISTMAS_TREE_SMALL: &str = "christmas_tree_small";
pub const PRESENT_SMALL: &str = "present_small";
pub const PRESENT_TALL: &str = "present_tall";
pub const PRESENT_STACK: &str = "present_stack";
pub const PRESENT_OPEN: &str = "present_open";
pub const SNOW_GLOBE: &str = "snow_globe";
pub const BAUBLE_SET: &str = "bauble_set";
pub const BAUBLE_HANGING: &str = "bauble_hanging";
pub const BAUBLE_SHATTERED: &str = "bauble_shattered";
pub const TINSEL_SWAG: &str = "tinsel_swag";
pub const SIGN_TINSEL: &str = "sign_tinsel";
pub const STRING_LIGHTS: &str = "string_lights";
pub const WREATH: &str = "wreath";
pub const STOCKING: &str = "stocking";
pub const MISTLETOE: &str = "mistletoe";
pub const GINGERBREAD_MAN: &str = "gingerbread_man";
pub const CANDY_CANE: &str = "candy_cane";
pub const ADVENT_WREATH: &str = "advent_wreath";
pub const SANTA_HAT: &str = "santa_hat";
pub const HAND_BELL: &str = "hand_bell";
pub const SLEIGH_BELLS: &str = "sleigh_bells";

pub const PLANT_TREE_SCALE: f32 = 0.62;

const DRUM_SPOT: Vec3 = Vec3::new(-0.06, 0.89, 0.0);
const CRATE_TOP: f32 = 0.7;
const TABLE_TOP: f32 = 0.8;
const BENCH_TOP: f32 = 0.9;
const CABINET_TOP: f32 = 1.32;
const SHELF_LOW: f32 = 1.005;
const SHELF_TOP: f32 = 2.005;
const PEGBOARD_FRONT: f32 = -0.06;
const HANGER_EDGE: f32 = 2.2;
const HANGER_FACE: f32 = 0.015;
const ANCHOR_TOLERANCE: f32 = 0.01;

#[derive(Clone, Copy, Debug)]
pub struct Decor {
    pub prop: Option<Module>,
    pub anchor: Vec2,
    pub module: &'static str,
    pub offset: Vec3,
    pub yaw: f32,
    pub scale: f32,
}

impl Decor {
    const fn turned(mut self, yaw: f32) -> Self {
        self.yaw = yaw;
        self
    }

    const fn scaled(mut self, scale: f32) -> Self {
        self.scale = scale;
        self
    }
}

const fn decor(prop: Module, x: f32, z: f32, module: &'static str, offset: Vec3) -> Decor {
    Decor {
        prop: Some(prop),
        anchor: Vec2::new(x, z),
        module,
        offset,
        yaw: 0.0,
        scale: 1.0,
    }
}

const fn on(y: f32, x: f32) -> Vec3 {
    Vec3::new(x, y, 0.0)
}

const fn pegboard(x: f32, y: f32) -> Vec3 {
    Vec3::new(x, y, PEGBOARD_FRONT)
}

const fn rule(module: &'static str, offset: Vec3) -> Decor {
    Decor {
        prop: None,
        anchor: Vec2::ZERO,
        module,
        offset,
        yaw: 0.0,
        scale: 1.0,
    }
}

pub static DECOR: [Decor; 59] = [
    decor(Module::SteelDrum, -4.4, -23.1, ADVENT_WREATH, DRUM_SPOT),
    decor(Module::SteelDrum, -12.5, -2.5, SNOW_GLOBE, DRUM_SPOT),
    decor(Module::SteelDrum, 7.0, 10.5, ADVENT_WREATH, DRUM_SPOT),
    decor(Module::SteelDrum, -12.8, 18.2, HAND_BELL, DRUM_SPOT),
    decor(Module::SteelDrum, 13.2, -9.7, BAUBLE_SET, DRUM_SPOT),
    decor(
        Module::SteelDrum,
        12.6,
        11.8,
        CHRISTMAS_TREE_SMALL,
        DRUM_SPOT,
    ),
    decor(
        Module::StorageCrate,
        2.8,
        2.6,
        PRESENT_STACK,
        Vec3::new(0.2, CRATE_TOP, 0.05),
    )
    .turned(0.4),
    decor(
        Module::StorageCrate,
        12.8,
        18.1,
        PRESENT_TALL,
        on(CRATE_TOP, -0.2),
    )
    .turned(-0.6),
    decor(
        Module::StorageCrate,
        2.8,
        -2.4,
        CHRISTMAS_TREE_SMALL,
        Vec3::new(-0.15, CRATE_TOP, 0.1),
    ),
    decor(
        Module::StorageCrate,
        2.5,
        -26.25,
        PRESENT_OPEN,
        on(CRATE_TOP, -0.04),
    )
    .turned(PI),
    decor(
        Module::StorageCrate,
        12.5,
        -30.0,
        PRESENT_SMALL,
        on(CRATE_TOP, 0.0),
    )
    .turned(0.3),
    decor(
        Module::StorageCrate,
        12.0,
        -8.0,
        PRESENT_STACK,
        on(CRATE_TOP, 0.0),
    )
    .turned(-0.2),
    decor(
        Module::StorageCrate,
        -10.3,
        -22.9,
        PRESENT_TALL,
        on(CRATE_TOP, 0.0),
    )
    .turned(0.2),
    decor(
        Module::StorageCrate,
        11.0,
        6.2,
        PRESENT_OPEN,
        on(CRATE_TOP, -0.04),
    )
    .turned(-0.3),
    decor(
        Module::StorageCrate,
        7.8,
        15.6,
        PRESENT_SMALL,
        on(CRATE_TOP, 0.0),
    )
    .turned(0.5),
    decor(
        Module::StorageCrate,
        -7.0,
        4.4,
        PRESENT_SMALL,
        on(CRATE_TOP, 0.0),
    )
    .turned(-0.4),
    decor(
        Module::StorageCrate,
        -7.4,
        2.6,
        PRESENT_STACK,
        on(CRATE_TOP, 0.0),
    )
    .turned(0.1),
    decor(
        Module::ConceptTable,
        -1.5,
        12.5,
        GINGERBREAD_MAN,
        on(TABLE_TOP, -0.4),
    )
    .turned(0.3),
    decor(
        Module::ConceptTable,
        -1.5,
        12.5,
        CANDY_CANE,
        on(TABLE_TOP, 0.5),
    )
    .turned(0.8),
    decor(
        Module::ConceptTable,
        9.0,
        0.0,
        SNOW_GLOBE,
        on(TABLE_TOP, -0.45),
    ),
    decor(
        Module::ConceptTable,
        9.0,
        0.0,
        ADVENT_WREATH,
        on(TABLE_TOP, 0.5),
    ),
    decor(
        Module::ConceptTable,
        -7.5,
        13.75,
        SANTA_HAT,
        on(TABLE_TOP, -0.35),
    )
    .turned(1.2),
    decor(
        Module::ConceptTable,
        -2.5,
        -10.0,
        HAND_BELL,
        on(TABLE_TOP, 0.5),
    ),
    decor(
        Module::ConceptTable,
        -7.5,
        -22.9,
        CHRISTMAS_TREE_SMALL,
        on(TABLE_TOP, 0.5),
    ),
    decor(
        Module::ConceptTable,
        6.8,
        -25.7,
        GINGERBREAD_MAN,
        on(TABLE_TOP, 0.5),
    )
    .turned(-0.5),
    decor(
        Module::ConceptTable,
        3.75,
        -18.75,
        SNOW_GLOBE,
        Vec3::new(-0.42, TABLE_TOP, 0.1),
    ),
    decor(
        Module::Workbench,
        2.2,
        -4.6,
        ADVENT_WREATH,
        on(BENCH_TOP, -0.35),
    ),
    decor(Module::Workbench, 2.2, -4.6, SNOW_GLOBE, on(BENCH_TOP, 0.3)),
    decor(
        Module::ShelfUnitBins,
        -2.7,
        -5.7,
        CHRISTMAS_TREE,
        Vec3::new(1.45, 0.0, 0.2),
    )
    .turned(0.4),
    decor(
        Module::ClutterTools,
        -12.4,
        -11.5,
        PRESENT_SMALL,
        on(0.0, 0.85),
    )
    .turned(0.7),
    decor(
        Module::ClutterTools,
        12.3,
        -4.2,
        BAUBLE_SHATTERED,
        on(0.0, -0.85),
    ),
    decor(
        Module::ShelfUnit,
        13.35,
        -18.75,
        BAUBLE_SET,
        on(SHELF_TOP, 0.0),
    ),
    decor(
        Module::ShelfUnitBins,
        8.1,
        -17.5,
        CHRISTMAS_TREE_SMALL,
        on(SHELF_TOP, -0.35),
    ),
    decor(
        Module::FileCabinetOpen,
        13.4,
        -26.25,
        GINGERBREAD_MAN,
        on(CABINET_TOP, -0.18),
    ),
    decor(
        Module::FileCabinetOpen,
        13.4,
        -26.25,
        HAND_BELL,
        on(CABINET_TOP, 0.18),
    ),
    decor(
        Module::ShelfUnitLow,
        8.3,
        -23.5,
        PRESENT_SMALL,
        on(SHELF_LOW, 0.35),
    )
    .turned(0.2),
    decor(
        Module::ShelfUnitAlt,
        10.75,
        -12.5,
        SANTA_HAT,
        on(SHELF_TOP, -0.35),
    )
    .turned(-0.6),
    decor(
        Module::ShelfUnitBins,
        10.75,
        -14.8,
        BAUBLE_SET,
        on(SHELF_TOP, 0.0),
    ),
    decor(
        Module::ShelfUnitLow,
        13.15,
        -6.25,
        CANDY_CANE,
        on(SHELF_LOW, 0.0),
    )
    .turned(1.4),
    decor(
        Module::ShelfUnitLow,
        13.15,
        -6.25,
        GINGERBREAD_MAN,
        on(SHELF_LOW, -0.36),
    ),
    decor(
        Module::ShelfUnitLow,
        13.15,
        -6.25,
        PRESENT_SMALL,
        on(SHELF_LOW, 0.36),
    )
    .turned(0.3),
    decor(
        Module::ShelfUnitBins,
        -9.5,
        -7.0,
        BAUBLE_SET,
        on(SHELF_TOP, 0.0),
    ),
    decor(
        Module::ShelfUnitLow,
        -13.1,
        -9.4,
        GINGERBREAD_MAN,
        on(SHELF_LOW, 0.0),
    )
    .turned(-0.4),
    decor(
        Module::ShelfUnitLow,
        -12.8,
        -3.75,
        ADVENT_WREATH,
        on(SHELF_LOW, 0.0),
    ),
    decor(
        Module::ShelfUnitAlt,
        -10.0,
        -5.7,
        CHRISTMAS_TREE_SMALL,
        on(SHELF_TOP, 0.0),
    ),
    decor(
        Module::ShelfUnitLow,
        -13.3,
        -13.2,
        PRESENT_TALL,
        on(SHELF_LOW, 0.0),
    )
    .turned(0.2),
    decor(
        Module::ShelfUnitBins,
        -7.5,
        9.7,
        HAND_BELL,
        on(SHELF_TOP, 0.0),
    ),
    decor(
        Module::ShelfUnit,
        -12.35,
        15.65,
        BAUBLE_SET,
        on(SHELF_TOP, 0.0),
    ),
    decor(
        Module::ShelfUnitLow,
        -2.5,
        -15.85,
        GINGERBREAD_MAN,
        on(SHELF_LOW, 0.0),
    )
    .turned(0.6),
    decor(
        Module::ShelfUnit,
        9.0,
        4.25,
        PRESENT_TALL,
        on(SHELF_TOP, 0.0),
    )
    .turned(-0.3),
    decor(
        Module::ShelfUnitBins,
        7.1,
        13.75,
        CHRISTMAS_TREE_SMALL,
        on(SHELF_TOP, 0.0),
    ),
    decor(
        Module::ShelfUnitLow,
        -7.5,
        18.38,
        ADVENT_WREATH,
        on(SHELF_LOW, 0.0),
    ),
    decor(
        Module::ShelfUnitLow,
        7.5,
        18.38,
        PRESENT_STACK,
        on(SHELF_LOW, 0.0),
    )
    .turned(-0.2),
    decor(
        Module::ToolPegboard,
        -13.64,
        2.3,
        STOCKING,
        pegboard(-0.35, 0.15),
    ),
    decor(
        Module::ToolPegboard,
        -13.64,
        2.3,
        SLEIGH_BELLS,
        pegboard(0.15, 0.12),
    ),
    decor(
        Module::ToolPegboard,
        -13.64,
        8.0,
        STOCKING,
        pegboard(-0.35, 0.15),
    ),
    decor(
        Module::ToolPegboard,
        -13.64,
        8.0,
        WREATH,
        pegboard(0.28, 0.0),
    ),
    decor(
        Module::ToolPegboard,
        -13.64,
        17.5,
        STOCKING,
        pegboard(-0.35, 0.15),
    ),
    decor(
        Module::ToolPegboard,
        -13.64,
        17.5,
        SLEIGH_BELLS,
        pegboard(0.15, 0.12),
    ),
];

static SHARD_HANGERS: [Vec2; 3] = [
    Vec2::new(0.0, -17.5),
    Vec2::new(-5.0, 1.0),
    Vec2::new(5.0, 15.0),
];

static PIPE_LIGHTS: Decor = decor(
    Module::PipeManifold,
    -13.65,
    0.0,
    STRING_LIGHTS,
    Vec3::new(0.0, 0.15, -0.24),
);

static SIGN_LABEL_DECOR: Decor = rule(SIGN_TINSEL, Vec3::ZERO);
static HIGH_SIGN_DECOR: Decor = rule(MISTLETOE, Vec3::new(0.48, -0.1, -0.034));
static EXIT_SIGN_DECOR: Decor = rule(MISTLETOE, Vec3::new(0.0, -0.1, -0.07));
static HANGER_DECOR: [Decor; 2] = [
    rule(TINSEL_SWAG, Vec3::new(0.0, HANGER_EDGE, -HANGER_FACE)).scaled(0.8),
    rule(STRING_LIGHTS, Vec3::new(0.0, HANGER_EDGE, HANGER_FACE))
        .turned(PI)
        .scaled(0.82),
];
static SHARD_DECOR: Decor = rule(BAUBLE_SHATTERED, Vec3::new(0.3, 0.0, 0.0)).turned(0.9);

fn sign_label(prop: Module) -> bool {
    matches!(
        prop,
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

fn high_sign(prop: Module, transform: &Transform) -> bool {
    transform.translation.y > 2.5
        && matches!(
            prop,
            Module::SignLabelBoilerRoom
                | Module::SignLabelLab
                | Module::SignLabelSecurity
                | Module::SignLabelPrep
        )
}

fn anchored(at: Vec2, anchor: Vec2) -> bool {
    anchor.distance(at) <= ANCHOR_TOLERANCE
}

pub fn decor_for(prop: Module, transform: &Transform) -> Vec<&'static Decor> {
    let at = transform.translation.xz();
    let mut placed: Vec<&'static Decor> = DECOR
        .iter()
        .chain([&PIPE_LIGHTS])
        .filter(|decor| decor.prop == Some(prop) && anchored(at, decor.anchor))
        .collect();
    if sign_label(prop) {
        placed.push(&SIGN_LABEL_DECOR);
        if high_sign(prop, transform) {
            placed.push(&HIGH_SIGN_DECOR);
        }
    }
    match prop {
        Module::ExitSign => placed.push(&EXIT_SIGN_DECOR),
        Module::SignHanger => {
            placed.extend(&HANGER_DECOR);
            if SHARD_HANGERS.iter().any(|anchor| anchored(at, *anchor)) {
                placed.push(&SHARD_DECOR);
            }
        }
        _ => {}
    }
    placed
}

#[derive(Component)]
pub struct ChristmasDecor;

pub(crate) struct DecorPlugin;

impl Plugin for DecorPlugin {
    fn build(&self, app: &mut App) {
        app.add_observer(decorate_prop)
            .add_observer(replace_plant_visual)
            .add_systems(
                Update,
                decorate_preloaded_props.run_if(resource_added::<ChristmasAssets>),
            );
    }
}

fn decor_light(module: &str) -> Option<impl Bundle> {
    let (height, color, intensity, range) = match module {
        CHRISTMAS_TREE => (1.98, Color::srgb(1.0, 0.75, 0.3), 9_000.0, 4.0),
        CHRISTMAS_TREE_SMALL => (0.554, Color::srgb(1.0, 0.75, 0.3), 1_500.0, 2.0),
        ADVENT_WREATH => (0.24, Color::srgb(1.0, 0.6, 0.2), 1_900.0, 2.5),
        _ => return None,
    };
    Some((
        Name::new("christmas light"),
        PointLight {
            color,
            intensity,
            range,
            radius: 0.04,
            shadow_maps_enabled: false,
            ..default()
        },
        Transform::from_xyz(0.0, height, 0.0),
    ))
}

fn decorate_preloaded_props(
    props: Query<(Entity, &Prop, &Transform, Option<&Children>)>,
    decorated: Query<(), With<ChristmasDecor>>,
    assets: Res<ChristmasAssets>,
    mut commands: Commands,
) {
    for (entity, prop, transform, children) in &props {
        if children.is_some_and(|children| children.iter().any(|child| decorated.contains(child))) {
            continue;
        }
        for decor in decor_for(prop.0, transform) {
            spawn_decor(&mut commands, entity, decor, &assets);
        }
    }
}

fn decorate_prop(
    added: On<Add<Prop>>,
    props: Query<(&Prop, &Transform)>,
    assets: Res<ChristmasAssets>,
    mut commands: Commands,
) {
    let Ok((prop, transform)) = props.get(added.entity) else {
        return;
    };
    for decor in decor_for(prop.0, transform) {
        spawn_decor(&mut commands, added.entity, decor, &assets);
    }
}

fn replace_plant_visual(
    added: On<Add<WorldAssetRoot>>,
    roots: Query<&ChildOf, With<WorldAssetRoot>>,
    props: Query<&Prop>,
    assets: Res<ChristmasAssets>,
    mut commands: Commands,
) {
    let Ok(parent) = roots.get(added.entity) else {
        return;
    };
    if props
        .get(parent.parent())
        .map_or(true, |prop| prop.0 != Module::PottedPlant)
    {
        return;
    }
    let mut visual = commands.entity(added.entity);
    visual.insert((
        Name::new(format!("christmas {CHRISTMAS_TREE}")),
        ChristmasDecor,
        WorldAssetRoot(assets.christmas_tree.clone()),
        Transform::from_scale(Vec3::splat(PLANT_TREE_SCALE)),
    ));
    if let Some(light) = decor_light(CHRISTMAS_TREE) {
        visual.with_child(light);
    }
}

pub fn spawn_decor(commands: &mut Commands, prop: Entity, decor: &Decor, assets: &ChristmasAssets) {
    let Some(module) = assets.module(decor.module) else {
        return;
    };
    let mut placed = commands.spawn((
        Name::new(format!("christmas {}", decor.module)),
        ChristmasDecor,
        Transform::from_translation(decor.offset)
            .with_rotation(Quat::from_rotation_y(decor.yaw))
            .with_scale(Vec3::splat(decor.scale)),
        Visibility::default(),
        ChildOf(prop),
    ));
    placed.with_child((WorldAssetRoot(module.clone()), Transform::IDENTITY));
    if let Some(light) = decor_light(decor.module) {
        placed.with_child(light);
    }
    match decor.module {
        HAND_BELL | SLEIGH_BELLS => {
            placed.insert(ChristmasBell::default());
        }
        BAUBLE_SHATTERED => {
            placed.insert(GlassPatch::default());
        }
        SNOW_GLOBE => {
            placed.insert(AmbientLoop {
                handle: assets.silent_night.clone(),
                volume: GLOBE_VOLUME,
            });
        }
        _ => {}
    }
}
