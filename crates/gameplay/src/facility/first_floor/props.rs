use std::f32::consts::{FRAC_PI_2, PI};

use crate::{
    facility::{builder::prop, module::Module},
    interaction::PickupKind,
};
use bevy::prelude::*;

pub(super) fn spawn_fixtures(commands: &mut Commands) {
    commands.spawn(prop(
        "wall_vent",
        Module::WallVent,
        Transform::from_xyz(-13.65, 0.45, -1.1).with_rotation(Quat::from_rotation_y(-FRAC_PI_2)),
    ));
    commands.spawn(prop(
        "wall_vent",
        Module::WallVent,
        Transform::from_xyz(-13.65, 1.9, -20.0).with_rotation(Quat::from_rotation_y(-FRAC_PI_2)),
    ));
    commands.spawn(prop(
        "wall_vent",
        Module::WallVent,
        Transform::from_xyz(13.65, 1.9, -21.25).with_rotation(Quat::from_rotation_y(FRAC_PI_2)),
    ));
    commands.spawn(prop(
        "sign_label_boiler_room",
        Module::SignLabelBoilerRoom,
        Transform::from_xyz(-6.10, 2.6, 0.0).with_rotation(Quat::from_rotation_y(-FRAC_PI_2)),
    ));
    commands.spawn(prop(
        "sign_label_storage",
        Module::SignLabelStorage,
        Transform::from_xyz(6.15, 2.6, -12.5).with_rotation(Quat::from_rotation_y(FRAC_PI_2)),
    ));
    commands.spawn(prop(
        "sign_label_maintenance",
        Module::SignLabelMaintenance,
        Transform::from_xyz(-1.15, 2.6, -20.0).with_rotation(Quat::from_rotation_y(-FRAC_PI_2)),
    ));
    commands.spawn(prop(
        "sign_label_utility",
        Module::SignLabelUtility,
        Transform::from_xyz(-6.15, 2.6, -10.0).with_rotation(Quat::from_rotation_y(-FRAC_PI_2)),
    ));
    commands.spawn(prop(
        "sign_label_office",
        Module::SignLabelOffice,
        Transform::from_xyz(1.15, 2.6, -17.5).with_rotation(Quat::from_rotation_y(FRAC_PI_2)),
    ));
    commands.spawn(prop(
        "sign_label_lab",
        Module::SignLabelLab,
        Transform::from_xyz(3.85, 2.6, 0.0).with_rotation(Quat::from_rotation_y(-FRAC_PI_2)),
    ));
    commands.spawn(prop(
        "sign_label_security",
        Module::SignLabelSecurity,
        Transform::from_xyz(8.65, 2.6, -27.5).with_rotation(Quat::from_rotation_y(FRAC_PI_2)),
    ));
    commands.spawn(prop(
        "sign_label_prep",
        Module::SignLabelPrep,
        Transform::from_xyz(6.15, 2.6, -5.0).with_rotation(Quat::from_rotation_y(FRAC_PI_2)),
    ));
    commands.spawn(prop(
        "pipe_manifold",
        Module::PipeManifold,
        Transform::from_xyz(-13.65, 1.6, 0.0).with_rotation(Quat::from_rotation_y(-FRAC_PI_2)),
    ));
    commands.spawn(prop(
        "tool_pegboard",
        Module::ToolPegboard,
        Transform::from_xyz(-13.64, 1.6, 2.3).with_rotation(Quat::from_rotation_y(-FRAC_PI_2)),
    ));
    spawn_crawl_vent(
        commands,
        Transform::from_xyz(-13.65, 0.55, 3.1).with_rotation(Quat::from_rotation_y(-FRAC_PI_2)),
        true,
    );
    spawn_crawl_vent(
        commands,
        Transform::from_xyz(-13.65, 0.55, -8.0).with_rotation(Quat::from_rotation_y(-FRAC_PI_2)),
        false,
    );
    spawn_crawl_vent(
        commands,
        Transform::from_xyz(13.65, 0.55, -4.5).with_rotation(Quat::from_rotation_y(FRAC_PI_2)),
        true,
    );
    commands.spawn(prop(
        "concept_crawl_vent",
        Module::ConceptCrawlVent,
        Transform::from_xyz(-13.65, 0.55, 17.0).with_rotation(Quat::from_rotation_y(-FRAC_PI_2)),
    ));
    commands.spawn(prop(
        "trace_claw_marks",
        Module::TraceClawMarks,
        Transform::from_xyz(-2.2, 1.6, -8.65).with_rotation(Quat::from_rotation_y(PI)),
    ));
    commands.spawn(prop(
        "trace_claw_marks",
        Module::TraceClawMarks,
        Transform::from_xyz(3.65, 1.55, -2.3).with_rotation(Quat::from_rotation_y(FRAC_PI_2)),
    ));
    commands.spawn(prop(
        "trace_claw_marks",
        Module::TraceClawMarks,
        Transform::from_xyz(-13.65, 1.6, -22.0).with_rotation(Quat::from_rotation_y(-FRAC_PI_2)),
    ));
    commands.spawn(prop(
        "trace_claw_marks",
        Module::TraceClawMarks,
        Transform::from_xyz(-3.85, 1.6, 13.5).with_rotation(Quat::from_rotation_y(FRAC_PI_2)),
    ));
    commands.spawn(prop(
        "trace_claw_marks",
        Module::TraceClawMarks,
        Transform::from_xyz(12.05, 1.5, 11.35).with_rotation(Quat::from_rotation_y(PI)),
    ));
    commands.spawn(prop(
        "tool_pegboard",
        Module::ToolPegboard,
        Transform::from_xyz(-13.64, 1.6, 8.0).with_rotation(Quat::from_rotation_y(-FRAC_PI_2)),
    ));
    commands.spawn(prop(
        "tool_pegboard",
        Module::ToolPegboard,
        Transform::from_xyz(-13.64, 1.6, 17.5).with_rotation(Quat::from_rotation_y(-FRAC_PI_2)),
    ));
    commands.spawn(prop(
        "trace_claw_marks",
        Module::TraceClawMarks,
        Transform::from_xyz(13.65, 1.5, 17.2).with_rotation(Quat::from_rotation_y(FRAC_PI_2)),
    ));
    commands.spawn(prop(
        "trace_claw_marks",
        Module::TraceClawMarks,
        Transform::from_xyz(-3.0, 1.6, 18.65).with_rotation(Quat::from_rotation_y(0.0)),
    ));
}

pub(super) fn spawn_furniture(commands: &mut Commands) {
    commands.spawn(prop(
        "workbench",
        Module::Workbench,
        Transform::from_xyz(-13.0, 0.0, -21.5).with_rotation(Quat::from_rotation_y(-FRAC_PI_2)),
    ));
    commands.spawn(prop(
        "storage_crate",
        Module::StorageCrate,
        Transform::from_xyz(-10.3, 0.0, -22.9).with_rotation(Quat::from_rotation_y(PI)),
    ));
    commands.spawn(prop(
        "steel_drum",
        Module::SteelDrum,
        Transform::from_xyz(-4.4, 0.0, -23.1).with_rotation(Quat::from_rotation_y(PI)),
    ));
    commands.spawn(prop(
        "shelf_unit",
        Module::ShelfUnit,
        Transform::from_xyz(13.35, 0.0, -18.75).with_rotation(Quat::from_rotation_y(FRAC_PI_2)),
    ));
    spawn_composition(
        commands,
        Module::ShelfUnitBins,
        Transform::from_xyz(8.1, 0.0, -17.5).with_rotation(Quat::from_rotation_y(-FRAC_PI_2)),
        &[(Module::ShelfBinContents, Transform::IDENTITY)],
    );
    commands.spawn(prop(
        "storage_crate",
        Module::StorageCrate,
        Transform::from_xyz(2.5, 0.0, -26.25).with_rotation(Quat::from_rotation_y(PI)),
    ));
    commands.spawn(prop(
        "shelf_unit_alt",
        Module::ShelfUnitAlt,
        Transform::from_xyz(10.75, 0.0, -12.5).with_rotation(Quat::from_rotation_y(FRAC_PI_2)),
    ));
    spawn_composition(
        commands,
        Module::ShelfUnitBins,
        Transform::from_xyz(10.75, 0.0, -14.8).with_rotation(Quat::from_rotation_y(-FRAC_PI_2)),
        &[(Module::ShelfBinContents, Transform::IDENTITY)],
    );
    commands.spawn(prop(
        "storage_crate",
        Module::StorageCrate,
        Transform::from_xyz(7.2, 0.0, -15.5).with_rotation(Quat::from_rotation_y(PI)),
    ));
    commands.spawn(prop(
        "shelf_unit_low",
        Module::ShelfUnitLow,
        Transform::from_xyz(8.3, 0.0, -23.5).with_rotation(Quat::from_rotation_y(FRAC_PI_2)),
    ));
    commands.spawn(prop(
        "storage_crate_open",
        Module::StorageCrateOpen,
        Transform::from_xyz(10.0, 0.0, -22.5).with_rotation(Quat::from_rotation_y(PI)),
    ));
    commands.spawn(prop(
        "workbench",
        Module::Workbench,
        Transform::from_xyz(10.0, 0.0, -30.65).with_rotation(Quat::from_rotation_y(PI)),
    ));
    commands.spawn(prop(
        "file_cabinet_open",
        Module::FileCabinetOpen,
        Transform::from_xyz(13.4, 0.0, -26.25).with_rotation(Quat::from_rotation_y(FRAC_PI_2)),
    ));
    commands.spawn(prop(
        "concept_locker",
        Module::ConceptLocker,
        Transform::from_xyz(10.5, 0.0, -24.15).with_rotation(Quat::from_rotation_y(0.0)),
    ));
    commands.spawn(prop(
        "storage_crate",
        Module::StorageCrate,
        Transform::from_xyz(12.5, 0.0, -30.0).with_rotation(Quat::from_rotation_y(PI)),
    ));
    commands.spawn(prop(
        "concept_locker",
        Module::ConceptLocker,
        Transform::from_xyz(9.5, 0.0, -9.15).with_rotation(Quat::from_rotation_y(0.0)),
    ));
    commands.spawn(prop(
        "concept_locker",
        Module::ConceptLocker,
        Transform::from_xyz(13.35, 0.0, -12.5).with_rotation(Quat::from_rotation_y(FRAC_PI_2)),
    ));
    commands.spawn(prop(
        "shelf_unit_low",
        Module::ShelfUnitLow,
        Transform::from_xyz(13.15, 0.0, -6.25).with_rotation(Quat::from_rotation_y(FRAC_PI_2)),
    ));
    commands.spawn(prop(
        "workbench",
        Module::Workbench,
        Transform::from_xyz(7.0, 0.0, -7.3).with_rotation(Quat::from_rotation_y(-FRAC_PI_2)),
    ));
    commands.spawn(prop(
        "storage_crate",
        Module::StorageCrate,
        Transform::from_xyz(12.0, 0.0, -8.0),
    ));
    commands.spawn(prop(
        "concept_locker",
        Module::ConceptLocker,
        Transform::from_xyz(13.35, 0.0, -2.2).with_rotation(Quat::from_rotation_y(FRAC_PI_2)),
    ));
    commands.spawn(prop(
        "concept_locker",
        Module::ConceptLocker,
        Transform::from_xyz(13.35, 0.0, 2.2).with_rotation(Quat::from_rotation_y(FRAC_PI_2)),
    ));
    commands.spawn(prop(
        "concept_table",
        Module::ConceptTable,
        Transform::from_xyz(9.0, 0.0, 0.0).with_rotation(Quat::from_rotation_y(PI)),
    ));
    commands.spawn(prop(
        "workbench",
        Module::Workbench,
        Transform::from_xyz(13.0, 0.0, 0.0).with_rotation(Quat::from_rotation_y(FRAC_PI_2)),
    ));
    commands.spawn(prop(
        "concept_table",
        Module::ConceptTable,
        Transform::from_xyz(-2.5, 0.0, -10.0).with_rotation(Quat::from_rotation_y(0.0)),
    ));
    commands.spawn(prop(
        "clutter_papers",
        Module::ClutterPapers,
        Transform::from_xyz(-2.5, 0.0, -10.0).with_rotation(Quat::from_rotation_y(0.0)),
    ));
    commands.spawn(prop(
        "chair_tipped",
        Module::ChairTipped,
        Transform::from_xyz(2.5, 0.0, -10.0).with_rotation(Quat::from_rotation_y(-FRAC_PI_2)),
    ));
    commands.spawn(prop(
        "shelf_unit_low",
        Module::ShelfUnitLow,
        Transform::from_xyz(-2.5, 0.0, -15.85),
    ));
    commands.spawn(prop(
        "shelf_unit_low",
        Module::ShelfUnitLow,
        Transform::from_xyz(2.5, 0.0, -15.85),
    ));
    commands.spawn(prop(
        "chair_tipped",
        Module::ChairTipped,
        Transform::from_xyz(-2.3, 0.0, -13.5).with_rotation(Quat::from_rotation_y(FRAC_PI_2)),
    ));
    commands.spawn(prop(
        "chair_tipped",
        Module::ChairTipped,
        Transform::from_xyz(2.3, 0.0, -13.5).with_rotation(Quat::from_rotation_y(-FRAC_PI_2)),
    ));
    commands.spawn(prop(
        "clutter_papers",
        Module::ClutterPapers,
        Transform::from_xyz(2.3, 0.0, -14.5).with_rotation(Quat::from_rotation_y(PI)),
    ));
    spawn_composition(
        commands,
        Module::ShelfUnitBins,
        Transform::from_xyz(-2.5, 0.0, -8.35),
        &[(Module::ShelfBinContents, Transform::IDENTITY)],
    );
    commands.spawn(prop(
        "shelf_unit_alt",
        Module::ShelfUnitAlt,
        Transform::from_xyz(2.5, 0.0, -8.35).with_rotation(Quat::from_rotation_y(PI)),
    ));
    spawn_composition(
        commands,
        Module::ShelfUnitBins,
        Transform::from_xyz(-9.5, 0.0, -7.0).with_rotation(Quat::from_rotation_y(PI)),
        &[(Module::ShelfBinContents, Transform::IDENTITY)],
    );
    commands.spawn(prop(
        "shelf_unit_low",
        Module::ShelfUnitLow,
        Transform::from_xyz(-13.3, 0.0, -13.2).with_rotation(Quat::from_rotation_y(-FRAC_PI_2)),
    ));
    commands.spawn(prop(
        "workbench",
        Module::Workbench,
        Transform::from_xyz(-10.0, 0.0, -15.5).with_rotation(Quat::from_rotation_y(PI)),
    ));
    commands.spawn(prop(
        "clutter_tools",
        Module::ClutterTools,
        Transform::from_xyz(-10.0, 0.0, -7.65).with_rotation(Quat::from_rotation_y(0.0)),
    ));
    commands.spawn(prop(
        "concept_locker",
        Module::ConceptLocker,
        Transform::from_xyz(-13.35, 0.0, -18.75).with_rotation(Quat::from_rotation_y(-FRAC_PI_2)),
    ));
    spawn_composition(
        commands,
        Module::ConceptTable,
        Transform::from_xyz(-7.5, 0.0, -22.9).with_rotation(Quat::from_rotation_y(PI)),
        &[(Module::Toolbox, Transform::from_xyz(-0.5, 0.8, 0.0))],
    );
    commands.spawn(prop(
        "shelf_unit_low",
        Module::ShelfUnitLow,
        Transform::from_xyz(-2.5, 0.0, -17.2).with_rotation(Quat::from_rotation_y(FRAC_PI_2)),
    ));
    spawn_composition(
        commands,
        Module::ConceptTable,
        Transform::from_xyz(3.75, 0.0, -18.75).with_rotation(Quat::from_rotation_y(PI)),
        &[(Module::Toolbox, Transform::from_xyz(0.46, 0.8, -0.14))],
    );
    commands.spawn(prop(
        "workbench",
        Module::Workbench,
        Transform::from_xyz(3.0, 0.0, -20.7).with_rotation(Quat::from_rotation_y(PI)),
    ));
    commands.spawn(prop(
        "work_island",
        Module::WorkIsland,
        Transform::from_xyz(-7.5, 0.0, -20.0).with_rotation(Quat::from_rotation_y(0.0)),
    ));
    commands.spawn(prop(
        "chair_tipped",
        Module::ChairTipped,
        Transform::from_xyz(-9.4, 0.0, -18.1).with_rotation(Quat::from_rotation_y(0.0)),
    ));
    commands.spawn(prop(
        "drum_spilled",
        Module::DrumSpilled,
        Transform::from_xyz(-5.6, 0.0, -22.0).with_rotation(Quat::from_rotation_y(0.0)),
    ));
    commands.spawn(prop(
        "clutter_tools",
        Module::ClutterTools,
        Transform::from_xyz(-9.9, 0.0, -21.8).with_rotation(Quat::from_rotation_y(0.0)),
    ));
    commands.spawn(prop(
        "clutter_papers",
        Module::ClutterPapers,
        Transform::from_xyz(-6.9, 0.0, -18.5).with_rotation(Quat::from_rotation_y(0.0)),
    ));
    commands.spawn(prop(
        "steel_drum",
        Module::SteelDrum,
        Transform::from_xyz(13.2, 0.0, -9.7).with_rotation(Quat::from_rotation_y(FRAC_PI_2)),
    ));
    commands.spawn(prop(
        "storage_crate",
        Module::StorageCrate,
        Transform::from_xyz(7.4, 0.0, -29.8).with_rotation(Quat::from_rotation_y(PI)),
    ));
    spawn_composition(
        commands,
        Module::ConceptTable,
        Transform::from_xyz(6.8, 0.0, -25.7).with_rotation(Quat::from_rotation_y(PI)),
        &[(Module::Toolbox, Transform::from_xyz(-0.5, 0.8, 0.0))],
    );
    commands.spawn(prop(
        "shelf_unit_alt",
        Module::ShelfUnitAlt,
        Transform::from_xyz(-10.8, 0.0, -17.55).with_rotation(Quat::from_rotation_y(FRAC_PI_2)),
    ));
    commands.spawn(prop(
        "lab_console",
        Module::LabConsole,
        Transform::from_xyz(-3.1, 0.0, -2.5).with_rotation(Quat::from_rotation_y(-FRAC_PI_2)),
    ));
    commands.spawn(prop(
        "storage_crate",
        Module::StorageCrate,
        Transform::from_xyz(2.8, 0.0, 2.6).with_rotation(Quat::from_rotation_y(PI)),
    ));
    commands.spawn(prop(
        "chair_tipped",
        Module::ChairTipped,
        Transform::from_xyz(0.2, 0.0, 2.5).with_rotation(Quat::from_rotation_y(0.0)),
    ));
    commands.spawn(prop(
        "clutter_papers",
        Module::ClutterPapers,
        Transform::from_xyz(-1.9, 0.0, -1.9).with_rotation(Quat::from_rotation_y(0.0)),
    ));
    commands.spawn(prop(
        "trace_drag_marks",
        Module::TraceDragMarks,
        Transform::from_xyz(2.5, 0.0, -2.5).with_rotation(Quat::from_rotation_y(-FRAC_PI_2)),
    ));
    commands.spawn(prop(
        "steel_drum",
        Module::SteelDrum,
        Transform::from_xyz(-12.5, 0.0, -2.5).with_rotation(Quat::from_rotation_y(PI)),
    ));
    commands.spawn(prop(
        "storage_crate",
        Module::StorageCrate,
        Transform::from_xyz(-7.4, 0.0, 2.6).with_rotation(Quat::from_rotation_y(PI)),
    ));
    commands.spawn(prop(
        "boiler_unit",
        Module::BoilerUnit,
        Transform::from_xyz(-10.0, 0.0, 0.0),
    ));
    commands.spawn(prop(
        "shelf_unit_low",
        Module::ShelfUnitLow,
        Transform::from_xyz(-12.8, 0.0, -3.75).with_rotation(Quat::from_rotation_y(FRAC_PI_2)),
    ));
    commands.spawn(prop(
        "shelf_unit_alt",
        Module::ShelfUnitAlt,
        Transform::from_xyz(-10.0, 0.0, -5.7).with_rotation(Quat::from_rotation_y(PI)),
    ));
    commands.spawn(prop(
        "shelf_unit_low",
        Module::ShelfUnitLow,
        Transform::from_xyz(-13.1, 0.0, -9.4).with_rotation(Quat::from_rotation_y(FRAC_PI_2)),
    ));
    commands.spawn(prop(
        "concept_containment_tank",
        Module::ConceptContainmentTank,
        Transform::from_xyz(0.0, 0.0, 0.0).with_rotation(Quat::from_rotation_y(-FRAC_PI_2)),
    ));
    commands.spawn(prop(
        "shelf_unit_low",
        Module::ShelfUnitLow,
        Transform::from_xyz(-2.0, 0.0, 3.35).with_rotation(Quat::from_rotation_y(PI)),
    ));
    commands.spawn(prop(
        "workbench",
        Module::Workbench,
        Transform::from_xyz(-13.0, 0.0, 6.0).with_rotation(Quat::from_rotation_y(-FRAC_PI_2)),
    ));
    commands.spawn(prop(
        "concept_locker",
        Module::ConceptLocker,
        Transform::from_xyz(-13.35, 0.0, 9.75).with_rotation(Quat::from_rotation_y(-FRAC_PI_2)),
    ));
    commands.spawn(prop(
        "work_island",
        Module::WorkIsland,
        Transform::from_xyz(-9.5, 0.0, 6.0).with_rotation(Quat::from_rotation_y(0.0)),
    ));
    commands.spawn(prop(
        "storage_crate",
        Module::StorageCrate,
        Transform::from_xyz(-7.0, 0.0, 4.4).with_rotation(Quat::from_rotation_y(0.0)),
    ));
    commands.spawn(prop(
        "clutter_tools",
        Module::ClutterTools,
        Transform::from_xyz(-9.0, 0.0, 9.0).with_rotation(Quat::from_rotation_y(0.6)),
    ));
    commands.spawn(prop(
        "workbench",
        Module::Workbench,
        Transform::from_xyz(-13.0, 0.0, 13.75).with_rotation(Quat::from_rotation_y(-FRAC_PI_2)),
    ));
    commands.spawn(prop(
        "concept_table",
        Module::ConceptTable,
        Transform::from_xyz(-7.5, 0.0, 13.75).with_rotation(Quat::from_rotation_y(FRAC_PI_2)),
    ));
    commands.spawn(prop(
        "shelf_unit",
        Module::ShelfUnit,
        Transform::from_xyz(-12.35, 0.0, 15.65).with_rotation(Quat::from_rotation_y(PI)),
    ));
    spawn_composition(
        commands,
        Module::ShelfUnitBins,
        Transform::from_xyz(-7.5, 0.0, 9.7).with_rotation(Quat::from_rotation_y(-FRAC_PI_2)),
        &[(Module::ShelfBinContents, Transform::IDENTITY)],
    );
    commands.spawn(prop(
        "clutter_papers",
        Module::ClutterPapers,
        Transform::from_xyz(-9.0, 0.0, 14.5).with_rotation(Quat::from_rotation_y(0.0)),
    ));
    commands.spawn(prop(
        "workbench",
        Module::Workbench,
        Transform::from_xyz(0.0, 0.0, 15.7).with_rotation(Quat::from_rotation_y(0.0)),
    ));
    commands.spawn(prop(
        "work_island",
        Module::WorkIsland,
        Transform::from_xyz(0.0, 0.0, 7.0).with_rotation(Quat::from_rotation_y(0.0)),
    ));
    commands.spawn(prop(
        "concept_table",
        Module::ConceptTable,
        Transform::from_xyz(-1.5, 0.0, 12.5).with_rotation(Quat::from_rotation_y(0.0)),
    ));
    commands.spawn(prop(
        "concept_locker",
        Module::ConceptLocker,
        Transform::from_xyz(3.35, 0.0, 13.75).with_rotation(Quat::from_rotation_y(FRAC_PI_2)),
    ));
    commands.spawn(prop(
        "chair_tipped",
        Module::ChairTipped,
        Transform::from_xyz(1.8, 0.0, 12.6).with_rotation(Quat::from_rotation_y(0.4)),
    ));
    commands.spawn(prop(
        "clutter_papers",
        Module::ClutterPapers,
        Transform::from_xyz(-1.2, 0.0, 9.0).with_rotation(Quat::from_rotation_y(0.0)),
    ));
    commands.spawn(prop(
        "workbench",
        Module::Workbench,
        Transform::from_xyz(13.0, 0.0, 6.0).with_rotation(Quat::from_rotation_y(FRAC_PI_2)),
    ));
    commands.spawn(prop(
        "concept_locker",
        Module::ConceptLocker,
        Transform::from_xyz(13.35, 0.0, 9.5).with_rotation(Quat::from_rotation_y(FRAC_PI_2)),
    ));
    commands.spawn(prop(
        "shelf_unit",
        Module::ShelfUnit,
        Transform::from_xyz(9.0, 0.0, 4.25).with_rotation(Quat::from_rotation_y(0.0)),
    ));
    commands.spawn(prop(
        "steel_drum",
        Module::SteelDrum,
        Transform::from_xyz(7.0, 0.0, 10.5).with_rotation(Quat::from_rotation_y(0.0)),
    ));
    commands.spawn(prop(
        "storage_crate",
        Module::StorageCrate,
        Transform::from_xyz(11.0, 0.0, 6.2).with_rotation(Quat::from_rotation_y(0.3)),
    ));
    commands.spawn(prop(
        "workbench",
        Module::Workbench,
        Transform::from_xyz(13.0, 0.0, 13.75).with_rotation(Quat::from_rotation_y(FRAC_PI_2)),
    ));
    spawn_composition(
        commands,
        Module::ShelfUnitBins,
        Transform::from_xyz(7.1, 0.0, 13.75).with_rotation(Quat::from_rotation_y(FRAC_PI_2)),
        &[(Module::ShelfBinContents, Transform::IDENTITY)],
    );
    commands.spawn(prop(
        "storage_crate",
        Module::StorageCrate,
        Transform::from_xyz(7.8, 0.0, 15.6).with_rotation(Quat::from_rotation_y(PI)),
    ));
    commands.spawn(prop(
        "steel_drum",
        Module::SteelDrum,
        Transform::from_xyz(12.6, 0.0, 11.8).with_rotation(Quat::from_rotation_y(0.0)),
    ));
    commands.spawn(prop(
        "steel_drum",
        Module::SteelDrum,
        Transform::from_xyz(-12.8, 0.0, 18.2).with_rotation(Quat::from_rotation_y(0.0)),
    ));
    commands.spawn(prop(
        "storage_crate",
        Module::StorageCrate,
        Transform::from_xyz(12.8, 0.0, 18.1).with_rotation(Quat::from_rotation_y(FRAC_PI_2)),
    ));
    commands.spawn(prop(
        "drum_spilled",
        Module::DrumSpilled,
        Transform::from_xyz(1.5, 0.0, 18.2).with_rotation(Quat::from_rotation_y(PI)),
    ));
    commands.spawn(prop(
        "trace_drag_marks",
        Module::TraceDragMarks,
        Transform::from_xyz(-2.5, 0.0, 17.5).with_rotation(Quat::from_rotation_y(FRAC_PI_2)),
    ));
    commands.spawn(prop(
        "vent_grille",
        Module::VentGrille,
        Transform::from_xyz(-12.6, 0.0, 17.0),
    ));
    commands.spawn(prop(
        "clutter_tools",
        Module::ClutterTools,
        Transform::from_xyz(12.3, 0.0, 17.0).with_rotation(Quat::from_rotation_y(0.8)),
    ));
    commands.spawn(prop(
        "shelf_unit_low",
        Module::ShelfUnitLow,
        Transform::from_xyz(-7.5, 0.0, 18.38).with_rotation(Quat::from_rotation_y(PI)),
    ));
    commands.spawn(prop(
        "shelf_unit_low",
        Module::ShelfUnitLow,
        Transform::from_xyz(7.5, 0.0, 18.38).with_rotation(Quat::from_rotation_y(PI)),
    ));
}

fn spawn_crawl_vent(commands: &mut Commands, transform: Transform, covered: bool) {
    let grille = if covered {
        Transform::from_xyz(0.0, 0.0, -0.085).with_rotation(Quat::from_rotation_x(-FRAC_PI_2))
    } else {
        Transform::from_xyz(0.0, -0.55, -0.72)
    };
    spawn_composition(
        commands,
        Module::ConceptCrawlVent,
        transform,
        &[(Module::VentGrille, grille)],
    );
}

fn spawn_composition(
    commands: &mut Commands,
    module: Module,
    transform: Transform,
    decorations: &[(Module, Transform)],
) {
    commands
        .spawn(prop(format!("{module:?}"), module, transform))
        .with_children(|children| {
            for &(decoration, local) in decorations {
                children.spawn(prop(format!("{decoration:?}"), decoration, local));
            }
        });
}

pub(super) fn spawn_dressing(commands: &mut Commands) {
    for (x, z, yaw) in [
        (-5.75, -14.7, 0.4),
        (5.75, -14.8, -0.2),
        (-5.7, -6.9, 1.0),
        (5.75, -6.8, 0.7),
        (-5.7, 2.8, -0.5),
        (5.7, 2.7, 0.3),
        (-5.7, 18.25, -0.4),
        (5.7, 18.25, 0.2),
    ] {
        commands.spawn(prop(
            "potted_plant",
            Module::PottedPlant,
            Transform::from_xyz(x, 0.0, z).with_rotation(Quat::from_rotation_y(yaw)),
        ));
    }
    for (x, z, yaw) in [
        (-5.0, -19.0, 0.2),
        (5.1, -11.4, -0.5),
        (-5.1, -3.7, 0.7),
        (5.0, -1.7, 1.3),
        (-5.0, 10.8, -0.4),
        (5.0, 17.1, 0.6),
    ] {
        commands.spawn(prop(
            "clutter_papers",
            Module::ClutterPapers,
            Transform::from_xyz(x, 0.0, z).with_rotation(Quat::from_rotation_y(yaw)),
        ));
    }
    for (x, y, z, yaw) in [
        (8.9, 0.802, -0.1, 0.4),
        (-7.5, 0.802, -22.9, 0.1),
        (6.8, 0.802, -25.7, -0.2),
        (-2.1, 0.802, -10.18, -0.3),
        (4.05, 0.802, -18.75, 0.25),
        (-7.5, 0.802, 13.6, -0.2),
        (-1.7, 0.802, 12.5, 0.7),
        (7.0, 0.902, -7.65, 0.1),
    ] {
        commands.spawn(prop(
            "clutter_papers",
            Module::ClutterPapers,
            Transform::from_xyz(x, y, z)
                .with_rotation(Quat::from_rotation_y(yaw))
                .with_scale(Vec3::splat(0.5)),
        ));
    }
    for (x, z, yaw) in [(-12.4, -11.5, 0.3), (12.3, -4.2, -0.4)] {
        commands.spawn(prop(
            "clutter_tools",
            Module::ClutterTools,
            Transform::from_xyz(x, 0.0, z)
                .with_rotation(Quat::from_rotation_y(yaw))
                .with_scale(Vec3::splat(0.6)),
        ));
    }
    for (x, z, yaw) in [
        (-5.0, -9.0, 0.3),
        (5.0, -6.5, -0.8),
        (-5.0, 7.5, 1.9),
        (-9.0, 17.5, -0.4),
    ] {
        commands.spawn(prop(
            "floor_glass",
            Module::FloorGlass,
            Transform::from_xyz(x, 0.0, z).with_rotation(Quat::from_rotation_y(yaw)),
        ));
    }
    for (x, y, z, yaw, scale) in [(7.0, 0.9, -7.12, 0.0, 0.65), (13.0, 0.9, -0.37, 0.0, 0.7)] {
        commands.spawn(prop(
            "clutter_tools",
            Module::ClutterTools,
            Transform::from_xyz(x, y, z)
                .with_rotation(Quat::from_rotation_y(yaw))
                .with_scale(Vec3::splat(scale)),
        ));
    }
}

pub(super) fn spawn_flashbang(commands: &mut Commands) {
    commands.spawn((
        Name::new("flashbang"),
        PickupKind::Flashbang,
        Transform::from_xyz(7.2, 0.7, -15.5).with_rotation(Quat::from_rotation_y(0.5)),
    ));
}

pub(super) fn spawn_detector(commands: &mut Commands) {
    commands.spawn((
        Name::new("detector"),
        PickupKind::Detector,
        Transform::from_xyz(-2.0, 1.005, 3.35).with_rotation(Quat::from_rotation_y(PI - 0.3)),
    ));
}
