// SPDX-License-Identifier: GPL-3.0-or-later

//! Bundled source preservation, distinct nozzle variants and editable setup.
#![allow(clippy::unwrap_used, clippy::expect_used, reason = "isolated material library fixtures")]
mod common;

use openlaser_core::LaserMode;
use openlaser_server::{Coordinator, coordinator::RecipeChange};

#[tokio::test]
async fn bundled_metals_preserve_source_values_and_setup_edits_survive_restart() {
    let shared = Coordinator::start(common::config(
        "bundled-metals",
        openlaser_controller::Config::machine(),
    ))
    .unwrap();
    let (config, edited_id, removed_id) = {
        let mut c = shared.lock().await;
        c.seed_defaults();
        let doc = c.document();
        let metals: Vec<_> =
            doc.library.recipes.iter().filter(|r| r.laser == LaserMode::Fiber).collect();
        assert_eq!(metals.len(), 88, "50 from the clean library, 38 from the machine");
        assert_eq!(doc.library.recipes.len(), 103);
        for recipe in &metals {
            assert!(recipe.photo.is_none(), "bundled recipes use the default material artwork");
            assert!(recipe.attributes.contains_key("OpenLaserNozzleDiameter"));
            assert!(recipe.attributes.contains_key("OpenLaserNozzleType"));
            assert!(recipe.attributes.contains_key("OpenLaserManualFocus"));
            let saved = c.library.recipe(&recipe.id).unwrap();
            let original = std::fs::read(
                c.config.data_dir.join("originals").join(saved.source_sha256.as_ref().unwrap()),
            )
            .unwrap();
            let source = openlaser_xml::layer_file::parse(&original).unwrap();
            for (key, value) in &source.attributes {
                assert_eq!(recipe.attributes.get(key), Some(value), "{}: {key}", recipe.name);
            }
        }
        let variants: Vec<_> = metals
            .iter()
            .filter(|r| {
                r.name == "Stainless Steel"
                    && (r.thickness_mm - 3.).abs() < f64::EPSILON
                    && r.gas == "N2"
            })
            .collect();
        assert_eq!(variants.len(), 3, "every nozzle variant and both libraries remain selectable");
        let chosen =
            variants.iter().find(|r| r.attributes["OpenLaserNozzleDiameter"] == "2.0").unwrap();
        assert_eq!(chosen.attributes["OpenLaserManualFocus"], "-5");
        assert_eq!(chosen.attributes["CutFocusPos"], "0");
        let id = chosen.id.clone();
        let removed = metals.iter().find(|r| r.id != id).unwrap().id.clone();
        c.update_recipe(
            &id,
            RecipeChange {
                attributes: [
                    ("OpenLaserNozzleDiameter".into(), "1.5".into()),
                    ("OpenLaserNozzleType".into(), "double".into()),
                    ("OpenLaserManualFocus".into(), "-4".into()),
                ]
                .into(),
                ..RecipeChange::default()
            },
        )
        .unwrap();
        c.remove_recipe(&removed).unwrap();
        c.seed_defaults();
        assert_eq!(c.document().library.recipes.len(), 102);
        (c.config.clone(), id, removed)
    };
    openlaser_server::shutdown(&shared).await.unwrap();
    let reopened = Coordinator::start(config).unwrap();
    {
        let mut c = reopened.lock().await;
        c.seed_defaults();
        let doc = c.document();
        let edited = doc.library.recipes.iter().find(|r| r.id == edited_id).unwrap();
        assert_eq!(edited.attributes["OpenLaserNozzleDiameter"], "1.5");
        assert_eq!(edited.attributes["OpenLaserNozzleType"], "double");
        assert_eq!(edited.attributes["OpenLaserManualFocus"], "-4");
        assert_eq!(edited.attributes["CutFocusPos"], "0");
        assert!(!doc.library.recipes.iter().any(|r| r.id == removed_id));
    }
    openlaser_server::shutdown(&reopened).await.unwrap();
}

/// The machine's own `MLaser` library sits beside the clean library: every
/// file kept byte for byte as the vendor's USB stick has it, tagged as the
/// machine's, with the nozzle and focus its names state.
#[tokio::test]
async fn the_machine_library_is_bundled_beside_the_clean_library() {
    let shared = Coordinator::start(common::config(
        "machine-library",
        openlaser_controller::Config::machine(),
    ))
    .unwrap();
    let mut c = shared.lock().await;
    c.seed_defaults();
    let doc = c.document();
    let machine: Vec<_> = doc
        .library
        .recipes
        .iter()
        .filter(|r| r.tags.iter().any(|t| t.ends_with("Machine")))
        .collect();
    assert_eq!(machine.len(), 52);
    assert_eq!(machine.iter().filter(|r| r.laser == LaserMode::Co2).count(), 14);
    let sources: serde_json::Value =
        serde_json::from_slice(include_bytes!("../defaults/machine/SOURCES.json")).unwrap();
    let sources = sources["sources"].as_array().unwrap();
    assert_eq!(sources.len(), 52);
    for recipe in &machine {
        let file_name = recipe.file_name.as_deref().unwrap();
        let source = sources.iter().find(|s| s["output_file"] == file_name).unwrap();
        let saved = c.library.recipe(&recipe.id).unwrap();
        assert_eq!(
            saved.source_sha256.as_deref(),
            source["sha256"].as_str(),
            "{file_name} matches the USB file"
        );
    }
    let steel = machine
        .iter()
        .find(|r| {
            r.name == "Carbon Steel" && (r.thickness_mm - 3.).abs() < f64::EPSILON && r.gas == "O2"
        })
        .unwrap();
    assert_eq!(steel.attributes["CutSpeed"], "46.666666666666664");
    assert_eq!(steel.attributes["OpenLaserNozzleDiameter"], "1.2");
    assert_eq!(steel.attributes["OpenLaserNozzleType"], "double");
    assert_eq!(steel.attributes["OpenLaserManualFocus"], "13");
    let stainless = machine
        .iter()
        .find(|r| {
            r.name == "Stainless Steel"
                && (r.thickness_mm - 2.).abs() < f64::EPSILON
                && r.gas == "Air"
        })
        .unwrap();
    assert_eq!(stainless.attributes["CutSpeed"], "166.66666666666669");
    assert_eq!(stainless.attributes["OpenLaserNozzleDiameter"], "1.5");
    assert_eq!(stainless.attributes["OpenLaserManualFocus"], "-3");
    drop(c);
    openlaser_server::shutdown(&shared).await.unwrap();
}
