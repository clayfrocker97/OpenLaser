// SPDX-License-Identifier: GPL-3.0-or-later

//! How fast a held W/table jog moves, at the slow and fast paces. One setting
//! for the machine, so every screen and the wireless remote move the table
//! the same way.

use crate::machine::MAX_TABLE_SPEED_MM_S;
use crate::{Error, Result};
use serde::{Deserialize, Serialize};
use std::path::Path;

const FILE: &str = "table-jog.json";
/// Default slow table jog.
const DEFAULT_SLOW_MM_S: f64 = 20.;
/// Default fast table jog.
const DEFAULT_FAST_MM_S: f64 = 50.;

/// Table jog speeds in millimetres per second.
#[cfg_attr(feature = "typescript", derive(ts_rs::TS), ts(export))]
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TableSpeeds {
    /// The slow pace.
    pub slow_mm_s: f64,
    /// The fast pace, never slower than the slow one.
    pub fast_mm_s: f64,
}

impl Default for TableSpeeds {
    fn default() -> Self {
        Self { slow_mm_s: DEFAULT_SLOW_MM_S, fast_mm_s: DEFAULT_FAST_MM_S }
    }
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Saved {
    version: u32,
    slow_mm_s: f64,
    fast_mm_s: f64,
}

impl TableSpeeds {
    /// The speed for one pace.
    #[must_use]
    pub const fn speed(&self, fast: bool) -> f64 {
        if fast { self.fast_mm_s } else { self.slow_mm_s }
    }

    /// Both speeds above zero and at most [`MAX_TABLE_SPEED_MM_S`], fast no
    /// slower than slow.
    pub fn validate(&self) -> Result<()> {
        for speed in [self.slow_mm_s, self.fast_mm_s] {
            if !(speed.is_finite() && speed > 0. && speed <= MAX_TABLE_SPEED_MM_S) {
                return Err(Error::Request(format!(
                    "a table jog speed must be above 0 and at most {MAX_TABLE_SPEED_MM_S} mm/s"
                )));
            }
        }
        if self.fast_mm_s < self.slow_mm_s {
            return Err(Error::Request(
                "the fast table jog cannot be slower than the slow one".into(),
            ));
        }
        Ok(())
    }

    /// The saved speeds. A missing file means the defaults; so does an
    /// unreadable one, which is logged.
    #[must_use]
    pub fn open(root: &Path) -> Self {
        let path = root.join(FILE);
        let bytes = match std::fs::read(&path) {
            Ok(bytes) => bytes,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Self::default(),
            Err(error) => {
                tracing::warn!(%error, path = %path.display(), "table jog speeds unreadable; using defaults");
                return Self::default();
            }
        };
        let loaded =
            serde_json::from_slice::<Saved>(&bytes).map_err(|e| e.to_string()).and_then(|saved| {
                let speeds = Self { slow_mm_s: saved.slow_mm_s, fast_mm_s: saved.fast_mm_s };
                if saved.version != 1 {
                    return Err(format!("unsupported version {}", saved.version));
                }
                speeds.validate().map_err(|e| e.to_string()).map(|()| speeds)
            });
        loaded.unwrap_or_else(|error| {
            tracing::warn!(%error, path = %path.display(), "table jog speeds invalid; using defaults");
            Self::default()
        })
    }

    /// Writes the speeds, which take effect only once they are on disk.
    pub fn save(&self, root: &Path) -> Result<()> {
        self.validate()?;
        let saved = Saved { version: 1, slow_mm_s: self.slow_mm_s, fast_mm_s: self.fast_mm_s };
        let bytes = serde_json::to_vec_pretty(&saved).map_err(|e| Error::Refused(e.to_string()))?;
        openlaser_library::atomic_write(&root.join(FILE), &bytes).map_err(Error::from)
    }
}

impl crate::Coordinator {
    /// Replaces the table jog speeds for every screen and the remote, if
    /// nobody changed them since the caller read `expected`.
    pub fn save_table_speeds(&mut self, next: TableSpeeds, expected: TableSpeeds) -> Result<()> {
        next.validate()?;
        if expected != self.table_speeds {
            return Err(Error::Refused(
                "the table jog speeds changed on another screen; review them again".into(),
            ));
        }
        next.save(&self.config.data_dir)?;
        self.table_speeds = next;
        self.publish();
        Ok(())
    }
}

#[cfg(test)]
#[allow(clippy::float_cmp, reason = "saved speeds and pressures pass through unchanged")]
mod tests {
    use super::*;

    fn scratch(name: &str) -> std::path::PathBuf {
        let dir =
            std::env::temp_dir().join(format!("openlaser-table-jog-{name}-{}", std::process::id()));
        drop(std::fs::remove_dir_all(&dir));
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn speeds_round_trip_and_bad_files_fall_back_to_the_defaults() {
        let root = scratch("round-trip");
        assert_eq!(TableSpeeds::open(&root), TableSpeeds::default());
        let quicker = TableSpeeds { slow_mm_s: 30., fast_mm_s: 80. };
        quicker.save(&root).unwrap();
        assert_eq!(TableSpeeds::open(&root), quicker);
        for damaged in [
            &b"{"[..],
            br#"{"version":2,"slow_mm_s":30,"fast_mm_s":80}"#,
            br#"{"version":1,"slow_mm_s":0,"fast_mm_s":80}"#,
            br#"{"version":1,"slow_mm_s":30,"fast_mm_s":101}"#,
        ] {
            std::fs::write(root.join(FILE), damaged).unwrap();
            assert_eq!(TableSpeeds::open(&root), TableSpeeds::default());
        }
    }

    #[test]
    fn speeds_stay_in_range_and_in_order() {
        assert!(TableSpeeds::default().validate().is_ok());
        assert!(TableSpeeds { slow_mm_s: 1., fast_mm_s: MAX_TABLE_SPEED_MM_S }.validate().is_ok());
        for (slow_mm_s, fast_mm_s) in
            [(0., 20.), (-1., 20.), (20., 100.5), (f64::NAN, 20.), (30., 20.)]
        {
            assert!(
                TableSpeeds { slow_mm_s, fast_mm_s }.validate().is_err(),
                "{slow_mm_s} {fast_mm_s}"
            );
        }
        assert_eq!(TableSpeeds::default().speed(false), 20.);
        assert_eq!(TableSpeeds::default().speed(true), 50.);
    }
}
