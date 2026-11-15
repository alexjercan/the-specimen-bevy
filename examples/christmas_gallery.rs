use bevy::{asset::io::AssetSourceBuilder, prelude::*, world_serialization::WorldAssetRoot};
use game_christmas::SANTA_HAT_ON_HEAD;
use gameplay::monster::MONSTER_HEAD_JOINT;

mod gallery;

use gallery::{part, Exhibit, Gallery, GalleryPlugin};

const KIT: &str = "christmas";
const ART_DIR: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/art");

const MONSTER_SCALE: f32 = 0.42;
const MONSTER_LIFT: f32 = 1.93;
const MONSTER_EYES: Vec3 = Vec3::new(-0.018, 0.073, -0.111);

const fn kit(module: &'static str, x: f32, y: f32, z: f32, yaw: f32) -> gallery::Part {
    part(module, x, y, z, yaw, 1.0).in_dir(KIT)
}

struct Look {
    title: &'static str,
    focus: f32,
    light: Option<Vec3>,
}

const fn look(title: &'static str, focus: f32, light: Option<Vec3>) -> Look {
    Look {
        title,
        focus,
        light,
    }
}

const LOOKS: &[Look] = &[
    look("Candy cane fuse", 0.53, None),
    look("Peppermint fuse", 0.53, None),
    look("Fuse lineup", 0.53, None),
    look("Christmas tree", 1.0, Some(Vec3::new(0.0, 1.98, 0.0))),
    look("Tree with presents", 0.9, Some(Vec3::new(0.0, 1.98, 0.0))),
    look("Desk tree", 0.28, Some(Vec3::new(0.0, 0.55, 0.0))),
    look("Desk tree on drum", 1.1, Some(Vec3::new(0.0, 1.46, 0.0))),
    look("Small present", 0.12, None),
    look("Tall present", 0.25, None),
    look("Present stack", 0.35, None),
    look("Opened present", 0.15, None),
    look("Presents on crate", 0.8, None),
    look("Snow globe", 0.1, None),
    look("Bauble bowl", 0.08, None),
    look("Hanging bauble", 0.35, None),
    look("Shattered bauble", 0.05, None),
    look("Gingerbread man", 0.02, None),
    look("Candy cane", 0.03, None),
    look("Advent wreath", 0.15, Some(Vec3::new(0.0, 0.24, 0.0))),
    look("Hand bell", 0.12, None),
    look("Table setting", 0.9, Some(Vec3::new(-0.45, 1.04, 0.0))),
    look("Tinsel swag", 0.4, None),
    look("String lights", 0.4, None),
    look("Sign tinsel", 0.5, None),
    look("Wreath", 0.5, None),
    look("Stocking", 0.25, None),
    look("Mistletoe", 0.35, None),
    look("Sleigh bells", 0.5, None),
    look("Lab sign dressed up", 1.6, None),
    look("Wreath on door", 1.3, None),
    look("Stockings on pegboard", 1.1, None),
    look("Santa hat", 0.12, None),
    look(
        "Monster in a Santa hat",
        MONSTER_LIFT + MONSTER_EYES.y * MONSTER_SCALE,
        None,
    ),
    look("Sleigh bells: sleigh-bells-hit-selector", 0.5, None),
    look("Sleigh bells: sleigh-bells-ringtone-jsm1963", 0.5, None),
    look("Sleigh bells: jingle-belt-shake-wastefield", 0.5, None),
    look("Sleigh bells: sleigh-bells-patterns-zott820", 0.5, None),
    look("Hand bell: small-bell-ding", 0.12, None),
    look("Hand bell: pet-bell-ding-5ro4", 0.12, None),
    look("Hand bell: handbell-dikt", 0.12, None),
    look("Hand bell: tiny-bell-reitanna", 0.12, None),
    look("Tower bell: toll-bell-daytripper", 1.0, None),
    look("Tower bell: bell-with-crows-mkzing", 1.0, None),
    look("Tower bell: bells-distant-in-town-ivolipa", 1.0, None),
    look("Santa laugh: ho-ho-ho-1-canucklovingbrit", 0.12, None),
    look("Santa laugh: ho-ho-hooo-sovy", 0.12, None),
    look("Santa laugh: santa-ho-ho-ho-metaepitome", 0.12, None),
    look(
        "Sleigh passing: short-sleigh-ride-girlwithsoundrecorder",
        0.5,
        None,
    ),
    look("Sleigh passing: carriage-pass-blukotek", 0.5, None),
    look(
        "Sleigh passing: carriage-trotting-bells-kvgarlic",
        0.5,
        None,
    ),
    look("Wrapping paper: wrapping-paper-rustle-grayjoy", 0.15, None),
    look("Wrapping paper: unwrapping-2-vladikhuk", 0.15, None),
    look("Wrapping paper: opening-box-iamgiorgio", 0.15, None),
    look("Cracker: balloon-pop-cracker-breviceps", 0.12, None),
    look("Cracker: party-popper-streety", 0.12, None),
    look("Music box: silent-night-detuned", 0.1, None),
    look("Music box: we-wish-you-maestroalf", 0.1, None),
    look("Music box: jingle-bells-music-box-mjvgent", 0.1, None),
    look("Music box: silent-night-musicbox3-sandocho", 0.1, None),
    look("Music box: spring-wind-up-orbitalchiller", 0.1, None),
    look("Fireplace: fire-crackling-jmehlferber", 0.15, None),
    look("Fireplace: crackling-fire-samarobryn", 0.15, None),
    look("Fireplace: fire-crackles-florianreichelt", 0.15, None),
    look("Ornament: ornaments-tinkle-ravenwolfprods", 0.05, None),
    look("Ornament: glass-hit-martinimeniscus", 0.05, None),
    look("Ornament: shot-glass-breaking-joshs", 0.05, None),
];

const EXHIBITS: &[Exhibit] = &[
    Exhibit {
        group: "Fuses",
        title: "Candy cane fuse",
        parts: &[kit("candy_cane_fuse", 0.0, 0.5, 0.0, 0.0)],
        radius: 0.6,
    },
    Exhibit {
        group: "Fuses",
        title: "Peppermint fuse",
        parts: &[kit("peppermint_fuse", 0.0, 0.5, 0.0, 0.0)],
        radius: 0.6,
    },
    Exhibit {
        group: "Fuses",
        title: "Fuse lineup",
        parts: &[
            part("fuse_pickup", 0.0, 0.5, -0.09, 0.0, 1.0),
            kit("candy_cane_fuse", 0.0, 0.5, 0.0, 0.0),
            kit("peppermint_fuse", 0.0, 0.5, 0.09, 0.0),
        ],
        radius: 0.8,
    },
    Exhibit {
        group: "Trees",
        title: "Christmas tree",
        parts: &[kit("christmas_tree", 0.0, 0.0, 0.0, 0.0)],
        radius: 3.6,
    },
    Exhibit {
        group: "Trees",
        title: "Tree with presents",
        parts: &[
            kit("christmas_tree", 0.0, 0.0, 0.0, 0.0),
            kit("present_stack", 0.55, 0.0, -0.45, 0.4),
            kit("present_small", -0.45, 0.0, -0.6, -0.3),
            kit("present_tall", -0.75, 0.0, -0.1, 0.2),
            kit("present_open", 0.15, 0.0, -0.85, 0.1),
        ],
        radius: 4.0,
    },
    Exhibit {
        group: "Trees",
        title: "Desk tree",
        parts: &[kit("christmas_tree_small", 0.0, 0.0, 0.0, 0.0)],
        radius: 1.2,
    },
    Exhibit {
        group: "Trees",
        title: "Desk tree on drum",
        parts: &[
            part("steel_drum", 0.0, 0.0, 0.0, 0.0, 1.0),
            kit("christmas_tree_small", 0.0, 0.91, 0.0, 0.0),
        ],
        radius: 2.8,
    },
    Exhibit {
        group: "Presents",
        title: "Small present",
        parts: &[kit("present_small", 0.0, 0.0, 0.0, 0.0)],
        radius: 1.0,
    },
    Exhibit {
        group: "Presents",
        title: "Tall present",
        parts: &[kit("present_tall", 0.0, 0.0, 0.0, 0.0)],
        radius: 1.3,
    },
    Exhibit {
        group: "Presents",
        title: "Present stack",
        parts: &[kit("present_stack", 0.0, 0.0, 0.0, 0.0)],
        radius: 1.8,
    },
    Exhibit {
        group: "Presents",
        title: "Opened present",
        parts: &[kit("present_open", 0.0, 0.0, 0.0, 0.0)],
        radius: 1.4,
    },
    Exhibit {
        group: "Presents",
        title: "Presents on crate",
        parts: &[
            part("storage_crate", 0.0, 0.0, 0.0, 0.0, 1.0),
            kit("present_small", -0.2, 0.7, 0.05, 0.3),
            kit("present_tall", 0.22, 0.7, -0.05, -0.2),
        ],
        radius: 3.0,
    },
    Exhibit {
        group: "Ornaments",
        title: "Snow globe",
        parts: &[kit("snow_globe", 0.0, 0.0, 0.0, 0.0)],
        radius: 0.55,
    },
    Exhibit {
        group: "Ornaments",
        title: "Bauble bowl",
        parts: &[kit("bauble_set", 0.0, 0.0, 0.0, 0.0)],
        radius: 0.7,
    },
    Exhibit {
        group: "Ornaments",
        title: "Hanging bauble",
        parts: &[kit("bauble_hanging", 0.0, 0.6, 0.0, 0.0)],
        radius: 0.9,
    },
    Exhibit {
        group: "Ornaments",
        title: "Shattered bauble",
        parts: &[kit("bauble_shattered", 0.0, 0.0, 0.0, 0.0)],
        radius: 0.9,
    },
    Exhibit {
        group: "Tabletop",
        title: "Gingerbread man",
        parts: &[kit("gingerbread_man", 0.0, 0.0, 0.0, 0.0)],
        radius: 0.4,
    },
    Exhibit {
        group: "Tabletop",
        title: "Candy cane",
        parts: &[kit("candy_cane", 0.0, 0.0, 0.0, 0.0)],
        radius: 0.7,
    },
    Exhibit {
        group: "Tabletop",
        title: "Advent wreath",
        parts: &[kit("advent_wreath", 0.0, 0.0, 0.0, 0.0)],
        radius: 1.0,
    },
    Exhibit {
        group: "Tabletop",
        title: "Hand bell",
        parts: &[kit("hand_bell", 0.0, 0.0, 0.0, 0.0)],
        radius: 0.7,
    },
    Exhibit {
        group: "Tabletop",
        title: "Table setting",
        parts: &[
            part("concept_table", 0.0, 0.0, 0.0, 0.0, 1.0),
            kit("advent_wreath", -0.45, 0.8, 0.0, 0.0),
            kit("snow_globe", 0.15, 0.8, -0.15, 0.0),
            kit("gingerbread_man", 0.5, 0.8, -0.2, 0.4),
            kit("candy_cane", 0.45, 0.8, 0.15, 1.2),
            kit("hand_bell", 0.7, 0.8, 0.2, 0.0),
        ],
        radius: 3.0,
    },
    Exhibit {
        group: "Wall decor",
        title: "Tinsel swag",
        parts: &[kit("tinsel_swag", 0.0, 0.5, 0.0, 0.0)],
        radius: 2.6,
    },
    Exhibit {
        group: "Wall decor",
        title: "String lights",
        parts: &[kit("string_lights", 0.0, 0.5, 0.0, 0.0)],
        radius: 2.6,
    },
    Exhibit {
        group: "Wall decor",
        title: "Sign tinsel",
        parts: &[kit("sign_tinsel", 0.0, 0.5, 0.0, 0.0)],
        radius: 1.7,
    },
    Exhibit {
        group: "Wall decor",
        title: "Wreath",
        parts: &[kit("wreath", 0.0, 0.5, 0.0, 0.0)],
        radius: 1.2,
    },
    Exhibit {
        group: "Wall decor",
        title: "Stocking",
        parts: &[kit("stocking", 0.0, 0.5, 0.0, 0.0)],
        radius: 1.2,
    },
    Exhibit {
        group: "Wall decor",
        title: "Mistletoe",
        parts: &[kit("mistletoe", 0.0, 0.5, 0.0, 0.0)],
        radius: 0.9,
    },
    Exhibit {
        group: "Wall decor",
        title: "Sleigh bells",
        parts: &[kit("sleigh_bells", 0.0, 0.5, 0.0, 0.0)],
        radius: 1.3,
    },
    Exhibit {
        group: "Compositions",
        title: "Lab sign dressed up",
        parts: &[
            part("sign_label_lab", 0.0, 1.5, 0.0, 0.0, 1.0),
            kit("sign_tinsel", 0.0, 1.5, 0.0, 0.0),
            kit("string_lights", 0.0, 1.85, 0.0, 0.0),
            kit("mistletoe", 0.0, 1.85, 0.0, 0.0),
        ],
        radius: 3.0,
    },
    Exhibit {
        group: "Compositions",
        title: "Wreath on door",
        parts: &[
            part("door_panel", -0.59, 0.0, 0.0, 0.0, 1.0),
            kit("wreath", 0.0, 1.45, -0.065, 0.0),
        ],
        radius: 3.6,
    },
    Exhibit {
        group: "Compositions",
        title: "Stockings on pegboard",
        parts: &[
            part("tool_pegboard", 0.0, 1.3, 0.0, 0.0, 1.0),
            kit("stocking", -0.3, 0.95, -0.06, 0.0),
            kit("stocking", 0.25, 0.95, -0.06, 0.0),
        ],
        radius: 3.0,
    },
    Exhibit {
        group: "Monster",
        title: "Santa hat",
        parts: &[kit("santa_hat", 0.0, 0.0, 0.0, 0.0)],
        radius: 0.9,
    },
    Exhibit {
        group: "Monster",
        title: "Monster in a Santa hat",
        parts: &[part(
            "human_deer_animated",
            -MONSTER_EYES.x * MONSTER_SCALE,
            MONSTER_LIFT,
            -MONSTER_EYES.z * MONSTER_SCALE,
            0.0,
            MONSTER_SCALE,
        )
        .in_dir("monster")],
        radius: 1.6,
    },
    Exhibit {
        group: "Sounds",
        title: "Sleigh bells: sleigh-bells-hit-selector",
        parts: &[kit("sleigh_bells", 0.0, 0.5, 0.0, 0.0)],
        radius: 1.3,
    },
    Exhibit {
        group: "Sounds",
        title: "Sleigh bells: sleigh-bells-ringtone-jsm1963",
        parts: &[kit("sleigh_bells", 0.0, 0.5, 0.0, 0.0)],
        radius: 1.3,
    },
    Exhibit {
        group: "Sounds",
        title: "Sleigh bells: jingle-belt-shake-wastefield",
        parts: &[kit("sleigh_bells", 0.0, 0.5, 0.0, 0.0)],
        radius: 1.3,
    },
    Exhibit {
        group: "Sounds",
        title: "Sleigh bells: sleigh-bells-patterns-zott820",
        parts: &[kit("sleigh_bells", 0.0, 0.5, 0.0, 0.0)],
        radius: 1.3,
    },
    Exhibit {
        group: "Sounds",
        title: "Hand bell: small-bell-ding",
        parts: &[kit("hand_bell", 0.0, 0.0, 0.0, 0.0)],
        radius: 0.7,
    },
    Exhibit {
        group: "Sounds",
        title: "Hand bell: pet-bell-ding-5ro4",
        parts: &[kit("hand_bell", 0.0, 0.0, 0.0, 0.0)],
        radius: 0.7,
    },
    Exhibit {
        group: "Sounds",
        title: "Hand bell: handbell-dikt",
        parts: &[kit("hand_bell", 0.0, 0.0, 0.0, 0.0)],
        radius: 0.7,
    },
    Exhibit {
        group: "Sounds",
        title: "Hand bell: tiny-bell-reitanna",
        parts: &[kit("hand_bell", 0.0, 0.0, 0.0, 0.0)],
        radius: 0.7,
    },
    Exhibit {
        group: "Sounds",
        title: "Tower bell: toll-bell-daytripper",
        parts: &[kit("christmas_tree", 0.0, 0.0, 0.0, 0.0)],
        radius: 3.6,
    },
    Exhibit {
        group: "Sounds",
        title: "Tower bell: bell-with-crows-mkzing",
        parts: &[kit("christmas_tree", 0.0, 0.0, 0.0, 0.0)],
        radius: 3.6,
    },
    Exhibit {
        group: "Sounds",
        title: "Tower bell: bells-distant-in-town-ivolipa",
        parts: &[kit("christmas_tree", 0.0, 0.0, 0.0, 0.0)],
        radius: 3.6,
    },
    Exhibit {
        group: "Sounds",
        title: "Santa laugh: ho-ho-ho-1-canucklovingbrit",
        parts: &[kit("santa_hat", 0.0, 0.0, 0.0, 0.0)],
        radius: 0.9,
    },
    Exhibit {
        group: "Sounds",
        title: "Santa laugh: ho-ho-hooo-sovy",
        parts: &[kit("santa_hat", 0.0, 0.0, 0.0, 0.0)],
        radius: 0.9,
    },
    Exhibit {
        group: "Sounds",
        title: "Santa laugh: santa-ho-ho-ho-metaepitome",
        parts: &[kit("santa_hat", 0.0, 0.0, 0.0, 0.0)],
        radius: 0.9,
    },
    Exhibit {
        group: "Sounds",
        title: "Sleigh passing: short-sleigh-ride-girlwithsoundrecorder",
        parts: &[kit("sleigh_bells", 0.0, 0.5, 0.0, 0.0)],
        radius: 1.3,
    },
    Exhibit {
        group: "Sounds",
        title: "Sleigh passing: carriage-pass-blukotek",
        parts: &[kit("sleigh_bells", 0.0, 0.5, 0.0, 0.0)],
        radius: 1.3,
    },
    Exhibit {
        group: "Sounds",
        title: "Sleigh passing: carriage-trotting-bells-kvgarlic",
        parts: &[kit("sleigh_bells", 0.0, 0.5, 0.0, 0.0)],
        radius: 1.3,
    },
    Exhibit {
        group: "Sounds",
        title: "Wrapping paper: wrapping-paper-rustle-grayjoy",
        parts: &[kit("present_open", 0.0, 0.0, 0.0, 0.0)],
        radius: 1.4,
    },
    Exhibit {
        group: "Sounds",
        title: "Wrapping paper: unwrapping-2-vladikhuk",
        parts: &[kit("present_open", 0.0, 0.0, 0.0, 0.0)],
        radius: 1.4,
    },
    Exhibit {
        group: "Sounds",
        title: "Wrapping paper: opening-box-iamgiorgio",
        parts: &[kit("present_open", 0.0, 0.0, 0.0, 0.0)],
        radius: 1.4,
    },
    Exhibit {
        group: "Sounds",
        title: "Cracker: balloon-pop-cracker-breviceps",
        parts: &[kit("present_small", 0.0, 0.0, 0.0, 0.0)],
        radius: 1.0,
    },
    Exhibit {
        group: "Sounds",
        title: "Cracker: party-popper-streety",
        parts: &[kit("present_small", 0.0, 0.0, 0.0, 0.0)],
        radius: 1.0,
    },
    Exhibit {
        group: "Sounds",
        title: "Music box: silent-night-detuned",
        parts: &[kit("snow_globe", 0.0, 0.0, 0.0, 0.0)],
        radius: 0.55,
    },
    Exhibit {
        group: "Sounds",
        title: "Music box: we-wish-you-maestroalf",
        parts: &[kit("snow_globe", 0.0, 0.0, 0.0, 0.0)],
        radius: 0.55,
    },
    Exhibit {
        group: "Sounds",
        title: "Music box: jingle-bells-music-box-mjvgent",
        parts: &[kit("snow_globe", 0.0, 0.0, 0.0, 0.0)],
        radius: 0.55,
    },
    Exhibit {
        group: "Sounds",
        title: "Music box: silent-night-musicbox3-sandocho",
        parts: &[kit("snow_globe", 0.0, 0.0, 0.0, 0.0)],
        radius: 0.55,
    },
    Exhibit {
        group: "Sounds",
        title: "Music box: spring-wind-up-orbitalchiller",
        parts: &[kit("snow_globe", 0.0, 0.0, 0.0, 0.0)],
        radius: 0.55,
    },
    Exhibit {
        group: "Sounds",
        title: "Fireplace: fire-crackling-jmehlferber",
        parts: &[kit("advent_wreath", 0.0, 0.0, 0.0, 0.0)],
        radius: 1.0,
    },
    Exhibit {
        group: "Sounds",
        title: "Fireplace: crackling-fire-samarobryn",
        parts: &[kit("advent_wreath", 0.0, 0.0, 0.0, 0.0)],
        radius: 1.0,
    },
    Exhibit {
        group: "Sounds",
        title: "Fireplace: fire-crackles-florianreichelt",
        parts: &[kit("advent_wreath", 0.0, 0.0, 0.0, 0.0)],
        radius: 1.0,
    },
    Exhibit {
        group: "Sounds",
        title: "Ornament: ornaments-tinkle-ravenwolfprods",
        parts: &[kit("bauble_shattered", 0.0, 0.0, 0.0, 0.0)],
        radius: 0.9,
    },
    Exhibit {
        group: "Sounds",
        title: "Ornament: glass-hit-martinimeniscus",
        parts: &[kit("bauble_shattered", 0.0, 0.0, 0.0, 0.0)],
        radius: 0.9,
    },
    Exhibit {
        group: "Sounds",
        title: "Ornament: shot-glass-breaking-joshs",
        parts: &[kit("bauble_shattered", 0.0, 0.0, 0.0, 0.0)],
        radius: 0.9,
    },
];

const GALLERY: Gallery = Gallery {
    exhibits: EXHIBITS,
    env_var: "CHRISTMAS_GALLERY_EXHIBIT",
    focus_height,
    spawn_extra: Some(spawn_extra),
    min_radius: 0.3,
};

fn main() {
    App::new()
        .register_asset_source("art", AssetSourceBuilder::platform_default(ART_DIR, None))
        .add_plugins(GalleryPlugin(GALLERY))
        .add_systems(Update, (play_sounds, crown_monster))
        .run();
}

fn crown_monster(
    joints: Query<(Entity, &Name), Added<Name>>,
    assets: Res<AssetServer>,
    mut commands: Commands,
) {
    for (joint, name) in &joints {
        if name.as_str() == MONSTER_HEAD_JOINT {
            commands.spawn((
                WorldAssetRoot(assets.load(format!("{KIT}/santa_hat.glb#Scene0"))),
                SANTA_HAT_ON_HEAD,
                ChildOf(joint),
            ));
        }
    }
}

fn look_for(title: &str) -> Option<&'static Look> {
    LOOKS.iter().find(|look| look.title == title)
}

fn focus_height(exhibit: &Exhibit) -> f32 {
    look_for(exhibit.title).map_or(0.8, |look| look.focus)
}

#[derive(Component)]
struct SoundLoop {
    handle: Handle<AudioSource>,
    timer: Timer,
    due: bool,
}

fn spawn_extra(
    commands: &mut Commands,
    root: Entity,
    entry: &Exhibit,
    assets: &AssetServer,
    _meshes: &mut Assets<Mesh>,
    _materials: &mut Assets<StandardMaterial>,
) {
    if let Some(position) = look_for(entry.title).and_then(|look| look.light) {
        commands.entity(root).with_child((
            PointLight {
                color: Color::srgb(1.0, 0.7, 0.35),
                intensity: 3_000.0,
                range: 3.0,
                ..default()
            },
            Transform::from_translation(position),
        ));
    }
    if let Some(sound) = SOUNDS.iter().find(|sound| sound.title == entry.title) {
        commands.entity(root).with_child(SoundLoop {
            handle: assets.load(sound.path),
            timer: Timer::from_seconds(sound.every, TimerMode::Repeating),
            due: true,
        });
    }
}

fn play_sounds(
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    mut loops: Query<(Entity, &mut SoundLoop)>,
    mut commands: Commands,
) {
    for (entity, mut sound) in &mut loops {
        let finished = sound.timer.tick(time.delta()).just_finished();
        sound.due |= finished || keys.just_pressed(KeyCode::Space);
        if sound.due {
            sound.due = false;
            sound.timer.reset();
            commands.entity(entity).with_child((
                AudioPlayer::new(sound.handle.clone()),
                PlaybackSettings::DESPAWN,
            ));
        }
    }
}

struct Sound {
    title: &'static str,
    path: &'static str,
    every: f32,
}

const SOUNDS: &[Sound] = &[
    Sound {
        title: "Sleigh bells: sleigh-bells-hit-selector",
        path: "art://sounds/sources/freesound/christmas/sleigh-bells/sleigh-bells-hit-selector.ogg",
        every: 2.4,
    },
    Sound {
        title: "Sleigh bells: sleigh-bells-ringtone-jsm1963",
        path: "art://sounds/sources/freesound/christmas/sleigh-bells/sleigh-bells-ringtone-jsm1963.ogg",
        every: 5.9,
    },
    Sound {
        title: "Sleigh bells: jingle-belt-shake-wastefield",
        path: "art://sounds/sources/freesound/christmas/sleigh-bells/jingle-belt-shake-wastefield.ogg",
        every: 4.1,
    },
    Sound {
        title: "Sleigh bells: sleigh-bells-patterns-zott820",
        path: "art://sounds/sources/freesound/christmas/sleigh-bells/sleigh-bells-patterns-zott820.ogg",
        every: 25.1,
    },
    Sound {
        title: "Hand bell: small-bell-ding",
        path: "art://sounds/generated/candidates/christmas/hand-bell/small-bell-ding.wav",
        every: 3.0,
    },
    Sound {
        title: "Hand bell: pet-bell-ding-5ro4",
        path: "art://sounds/sources/freesound/christmas/hand-bell/pet-bell-ding-5ro4.ogg",
        every: 4.0,
    },
    Sound {
        title: "Hand bell: handbell-dikt",
        path: "art://sounds/sources/freesound/christmas/hand-bell/handbell-dikt.ogg",
        every: 8.4,
    },
    Sound {
        title: "Hand bell: tiny-bell-reitanna",
        path: "art://sounds/sources/freesound/christmas/hand-bell/tiny-bell-reitanna.ogg",
        every: 5.7,
    },
    Sound {
        title: "Tower bell: toll-bell-daytripper",
        path: "art://sounds/sources/freesound/christmas/tower-bell/toll-bell-daytripper.ogg",
        every: 9.4,
    },
    Sound {
        title: "Tower bell: bell-with-crows-mkzing",
        path: "art://sounds/sources/freesound/christmas/tower-bell/bell-with-crows-mkzing.ogg",
        every: 12.0,
    },
    Sound {
        title: "Tower bell: bells-distant-in-town-ivolipa",
        path: "art://sounds/sources/freesound/christmas/tower-bell/bells-distant-in-town-ivolipa.ogg",
        every: 26.9,
    },
    Sound {
        title: "Santa laugh: ho-ho-ho-1-canucklovingbrit",
        path: "art://sounds/sources/freesound/christmas/santa/ho-ho-ho-1-canucklovingbrit.ogg",
        every: 4.2,
    },
    Sound {
        title: "Santa laugh: ho-ho-hooo-sovy",
        path: "art://sounds/sources/freesound/christmas/santa/ho-ho-hooo-sovy.ogg",
        every: 5.1,
    },
    Sound {
        title: "Santa laugh: santa-ho-ho-ho-metaepitome",
        path: "art://sounds/sources/freesound/christmas/santa/santa-ho-ho-ho-metaepitome.ogg",
        every: 6.6,
    },
    Sound {
        title: "Sleigh passing: short-sleigh-ride-girlwithsoundrecorder",
        path: "art://sounds/sources/freesound/christmas/sleigh-pass/short-sleigh-ride-girlwithsoundrecorder.ogg",
        every: 8.8,
    },
    Sound {
        title: "Sleigh passing: carriage-pass-blukotek",
        path: "art://sounds/generated/candidates/christmas/sleigh-pass/carriage-pass-blukotek.wav",
        every: 21.5,
    },
    Sound {
        title: "Sleigh passing: carriage-trotting-bells-kvgarlic",
        path: "art://sounds/generated/candidates/christmas/sleigh-pass/carriage-trotting-bells-kvgarlic.wav",
        every: 16.5,
    },
    Sound {
        title: "Wrapping paper: wrapping-paper-rustle-grayjoy",
        path: "art://sounds/sources/freesound/christmas/wrapping/wrapping-paper-rustle-grayjoy.ogg",
        every: 21.1,
    },
    Sound {
        title: "Wrapping paper: unwrapping-2-vladikhuk",
        path: "art://sounds/sources/freesound/christmas/wrapping/unwrapping-2-vladikhuk.ogg",
        every: 4.8,
    },
    Sound {
        title: "Wrapping paper: opening-box-iamgiorgio",
        path: "art://sounds/sources/freesound/christmas/wrapping/opening-box-iamgiorgio.ogg",
        every: 5.3,
    },
    Sound {
        title: "Cracker: balloon-pop-cracker-breviceps",
        path: "art://sounds/sources/freesound/christmas/cracker/balloon-pop-cracker-breviceps.ogg",
        every: 1.9,
    },
    Sound {
        title: "Cracker: party-popper-streety",
        path: "art://sounds/sources/freesound/christmas/cracker/party-popper-streety.ogg",
        every: 2.1,
    },
    Sound {
        title: "Music box: silent-night-detuned",
        path: "art://sounds/generated/candidates/christmas/music-box/silent-night-detuned.wav",
        every: 13.1,
    },
    Sound {
        title: "Music box: we-wish-you-maestroalf",
        path: "art://sounds/sources/freesound/christmas/music-box/we-wish-you-maestroalf.ogg",
        every: 29.2,
    },
    Sound {
        title: "Music box: jingle-bells-music-box-mjvgent",
        path: "art://sounds/sources/freesound/christmas/music-box/jingle-bells-music-box-mjvgent.ogg",
        every: 49.1,
    },
    Sound {
        title: "Music box: silent-night-musicbox3-sandocho",
        path: "art://sounds/sources/freesound/christmas/music-box/silent-night-musicbox3-sandocho.ogg",
        every: 15.3,
    },
    Sound {
        title: "Music box: spring-wind-up-orbitalchiller",
        path: "art://sounds/sources/freesound/christmas/music-box/spring-wind-up-orbitalchiller.ogg",
        every: 15.0,
    },
    Sound {
        title: "Fireplace: fire-crackling-jmehlferber",
        path: "art://sounds/sources/freesound/christmas/fireplace/fire-crackling-jmehlferber.ogg",
        every: 26.0,
    },
    Sound {
        title: "Fireplace: crackling-fire-samarobryn",
        path: "art://sounds/sources/freesound/christmas/fireplace/crackling-fire-samarobryn.ogg",
        every: 61.5,
    },
    Sound {
        title: "Fireplace: fire-crackles-florianreichelt",
        path: "art://sounds/sources/freesound/christmas/fireplace/fire-crackles-florianreichelt.ogg",
        every: 52.4,
    },
    Sound {
        title: "Ornament: ornaments-tinkle-ravenwolfprods",
        path: "art://sounds/generated/candidates/christmas/ornament/ornaments-tinkle-ravenwolfprods.wav",
        every: 4.9,
    },
    Sound {
        title: "Ornament: glass-hit-martinimeniscus",
        path: "art://sounds/sources/freesound/christmas/ornament/glass-hit-martinimeniscus.ogg",
        every: 2.8,
    },
    Sound {
        title: "Ornament: shot-glass-breaking-joshs",
        path: "art://sounds/sources/freesound/christmas/ornament/shot-glass-breaking-joshs.ogg",
        every: 4.2,
    },
];

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    fn on_disk(dir: &str, file: &str) -> bool {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"));
        let dir = match dir.strip_prefix("art://") {
            Some(art) => root.join("art").join(art),
            None => root.join("assets").join(dir),
        };
        dir.join(file).is_file()
    }

    #[test]
    fn gallery_covers_christmas_modules_and_sounds() {
        for entry in EXHIBITS {
            assert!(look_for(entry.title).is_some(), "{}", entry.title);
            for part in entry.parts {
                assert!(
                    on_disk(part.dir, &format!("{}.glb", part.module)),
                    "{}",
                    part.module
                );
            }
        }
        for module in game_christmas::CHRISTMAS_MODULES {
            assert!(
                EXHIBITS
                    .iter()
                    .any(|entry| entry.parts.iter().any(|part| part.module == module)),
                "{module}"
            );
        }
        for sound in SOUNDS {
            assert!(
                EXHIBITS.iter().any(|entry| entry.title == sound.title),
                "{}",
                sound.title
            );
            let path = sound.path.strip_prefix("art://").expect("art source");
            assert!(on_disk("art://", path), "{}", sound.path);
        }
    }
}
