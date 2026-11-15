use std::{fs, path::Path};

use game_christmas::{
    ADVENT_WREATH, CANDY_CANE_FUSE, CHRISTMAS_MODULES, CHRISTMAS_TREE, CHRISTMAS_TREE_SMALL,
    PEPPERMINT_FUSE,
};

fn assets() -> &'static Path {
    Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets"))
}

fn manifest(dir: &str) -> serde_json::Value {
    let path = assets().join(dir).join("modules.manifest.json");
    serde_json::from_slice(&fs::read(&path).expect("promoted manifest")).expect("valid manifest")
}

fn bounds(entry: &serde_json::Value, key: &str) -> Vec<f64> {
    entry["bounds_bevy"][key]
        .as_array()
        .unwrap()
        .iter()
        .map(|value| value.as_f64().unwrap())
        .collect()
}

#[test]
fn declared_christmas_scenes_match_promoted_manifest() {
    let manifest = manifest("christmas");
    let mut names: Vec<_> = manifest["modules"]
        .as_object()
        .unwrap()
        .keys()
        .map(String::as_str)
        .collect();
    names.sort_unstable();
    let mut declared = CHRISTMAS_MODULES.to_vec();
    declared.sort_unstable();
    assert_eq!(names, declared);
    for name in CHRISTMAS_MODULES {
        assert!(
            assets()
                .join("christmas")
                .join(format!("{name}.glb"))
                .is_file(),
            "{name}"
        );
    }
    for sound in ["bell-ding", "silent-night"] {
        assert!(
            assets()
                .join("sounds/christmas")
                .join(format!("{sound}.ogg"))
                .is_file(),
            "{sound}"
        );
    }
}

#[test]
fn sweet_fuses_fit_inside_the_base_fuse_outline() {
    let facility = manifest("facility/modules");
    let christmas = manifest("christmas");
    let fuse = &facility["modules"]["fuse_pickup"];
    for name in [CANDY_CANE_FUSE, PEPPERMINT_FUSE] {
        let sweet = &christmas["modules"][name];
        for axis in 0..3 {
            assert!(
                bounds(sweet, "min")[axis] >= bounds(fuse, "min")[axis] - 1e-4,
                "{name} axis {axis}"
            );
            assert!(
                bounds(sweet, "max")[axis] <= bounds(fuse, "max")[axis] + 1e-4,
                "{name} axis {axis}"
            );
        }
    }
}

#[test]
fn only_trees_and_the_advent_wreath_carry_light_anchors() {
    let christmas = manifest("christmas");
    for name in CHRISTMAS_MODULES {
        let lit = [CHRISTMAS_TREE, CHRISTMAS_TREE_SMALL, ADVENT_WREATH].contains(&name);
        assert_eq!(
            christmas["modules"][name]["light_anchor_bevy"].is_array(),
            lit,
            "{name}"
        );
    }
}
