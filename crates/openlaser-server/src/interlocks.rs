// SPDX-License-Identifier: GPL-3.0-or-later

//! The custom inputs, such as a door, that the operator lets jogging,
//! positioning, homing, head calibration, framing and a laser-off dry run see
//! past. A cut always needs every input clear. The choice belongs to the machine,
//! so every screen and the wireless remote follow it.

use crate::{Error, Result};
use openlaser_controller::alarms::MotionPermit;
use serde::{Deserialize, Serialize};
use std::path::Path;

const FILE: &str = "interlocks.json";
/// The vendor's custom input records.
const CUSTOM: std::ops::RangeInclusive<u32> = 1000..=1015;

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Saved {
    version: u32,
    motion: Vec<MotionPermit>,
}

/// Each permit names one custom input record, none of them twice.
pub fn validate(permits: &[MotionPermit]) -> Result<()> {
    for (i, permit) in permits.iter().enumerate() {
        if !CUSTOM.contains(&permit.id)
            || !(1..=24).contains(&permit.input)
            || permit.label.is_empty()
            || permit.label.len() > 200
        {
            return Err(Error::Request("only a custom alarm input can be permitted".into()));
        }
        if permits[..i].iter().any(|other| other.id == permit.id) {
            return Err(Error::Request("that input is already permitted".into()));
        }
    }
    Ok(())
}

/// The saved permits. A missing or unreadable file means none, so every
/// input blocks motion; an unreadable one is logged.
#[must_use]
pub fn open(root: &Path) -> Vec<MotionPermit> {
    let path = root.join(FILE);
    let bytes = match std::fs::read(&path) {
        Ok(bytes) => bytes,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Vec::new(),
        Err(error) => {
            tracing::warn!(%error, path = %path.display(), "interlock permits unreadable");
            return Vec::new();
        }
    };
    let loaded =
        serde_json::from_slice::<Saved>(&bytes).map_err(|e| e.to_string()).and_then(|saved| {
            if saved.version != 1 {
                return Err(format!("unsupported version {}", saved.version));
            }
            validate(&saved.motion).map_err(|e| e.to_string()).map(|()| saved.motion)
        });
    loaded.unwrap_or_else(|error| {
        tracing::warn!(%error, path = %path.display(), "interlock permits invalid");
        Vec::new()
    })
}

fn save(root: &Path, permits: &[MotionPermit]) -> Result<()> {
    let bytes = serde_json::to_vec_pretty(&Saved { version: 1, motion: permits.to_vec() })
        .map_err(|e| Error::Refused(e.to_string()))?;
    openlaser_library::atomic_write(&root.join(FILE), &bytes).map_err(Error::from)
}

impl crate::Coordinator {
    /// Replaces the permits for every screen, if nobody changed them since
    /// the caller read `expected`. A newly permitted input must be one the
    /// machine files bind now. Answers with the list for the controller task.
    pub fn save_motion_permits(
        &mut self,
        next: Vec<MotionPermit>,
        expected: &[MotionPermit],
    ) -> Result<Vec<MotionPermit>> {
        validate(&next)?;
        if expected != self.motion_permits.as_slice() {
            return Err(Error::Refused(
                "the safety inputs changed on another screen; review them again".into(),
            ));
        }
        let bound = |permit: &MotionPermit| {
            self.bound.as_ref().is_some_and(|bound| {
                bound.rules.iter().any(|rule| {
                    rule.id == permit.id && rule.input == permit.input && rule.label == permit.label
                })
            })
        };
        if next.iter().any(|permit| !self.motion_permits.contains(permit) && !bound(permit)) {
            return Err(Error::Refused(
                "that input is not in the machine files; connect and review it again".into(),
            ));
        }
        save(&self.config.data_dir, &next)?;
        self.motion_permits.clone_from(&next);
        self.publish();
        Ok(next)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scratch(name: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir()
            .join(format!("openlaser-interlocks-{name}-{}", std::process::id()));
        drop(std::fs::remove_dir_all(&dir));
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn door() -> MotionPermit {
        MotionPermit { id: 1000, input: 4, label: "Door alarm".into() }
    }

    #[test]
    fn permits_round_trip_and_bad_files_permit_nothing() {
        let root = scratch("round-trip");
        assert!(open(&root).is_empty());
        save(&root, &[door()]).unwrap();
        assert_eq!(open(&root), vec![door()]);
        for damaged in [
            &b"{"[..],
            br#"{"version":2,"motion":[]}"#,
            br#"{"version":1,"motion":[{"id":56,"input":3,"label":"Cooling-water alarm"}]}"#,
        ] {
            std::fs::write(root.join(FILE), damaged).unwrap();
            assert!(open(&root).is_empty());
        }
    }

    #[test]
    fn only_custom_inputs_can_be_permitted_and_only_once() {
        assert!(validate(&[door()]).is_ok());
        assert!(validate(&[door(), door()]).is_err());
        for (id, input) in [(56, 4), (60, 4), (150, 4), (999, 4), (1016, 4), (1000, 0), (1000, 25)]
        {
            assert!(validate(&[MotionPermit { id, input, ..door() }]).is_err(), "{id} {input}");
        }
        assert!(validate(&[MotionPermit { label: String::new(), ..door() }]).is_err());
    }
}
