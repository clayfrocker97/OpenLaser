// SPDX-License-Identifier: GPL-3.0-or-later

//! The XHC USB wireless remote that ships with the machine `MLaser` drove.
//!
//! The receiver enumerates as HID vendor `0x10CE`, product `0xEBA0`: two
//! vendor-defined collections. `MLaser` talks to it through the 32-bit
//! `PHBX.dll`, which this 64-bit process cannot load, so the report layout
//! below is that DLL's. A button report is six bytes. Bytes 2 and 3 are key
//! codes (a second key is a chord); byte 5 is a checksum that mixes key 1
//! with the stamp the handset put in byte 1. Jog directions are
//! the codes `MLaser`'s handler passes to its axis move:
//! `0x11` X−, `0x13` X+, `0x12` Y−, `0x0F` Y+. FAST/STEP is `0x0D` while the
//! button is held. Each press cycles slow continuous, fast continuous, and
//! one step of the machine's step length. `0x10` and `0x0E` are Z+ and Z−,
//! which jog the head; with FN (`0x0B`) held in the other slot they jog the
//! W table instead. FN with Z-Calibration (`0x0C`) calibrates Z once per
//! press. Pause (`0x09`) holds a running job once per press and does not
//! resume; FN+Pause is not assigned. STOP (`0x0A`) stops the machine once
//! per press, with or without FN, and releases a jog this handset is
//! holding. Frame (`0x06`) frames the compiled job with the laser off once
//! per press, the same as the run panel's Frame; FN+Frame is not assigned.
//! `GoTo` Origin (`0x07`) moves to the job origin once per press, fast in the
//! fast mode; FN+`GoTo` Origin is not assigned. Blow Air (`0x05`) holds a gas
//! valve open while it is held, under a lease like a jog's, and closes it on
//! release or STOP: the compiled job's cut gas for the current laser mode, or
//! High Air without a job. FN+Blow Air is not assigned. Other codes are recognized
//! and logged.

#![cfg_attr(
    not(windows),
    allow(dead_code, reason = "only the Windows build opens the receiver; tests cover the rest")
)]

use crate::coordinator::Shared;
use crate::machine::{JogRequest, OutputRequest, TableRequest};
use crate::table_jog::TableSpeeds;
use openlaser_controller::lease::Lease;
use std::time::Duration;

/// Vendor and product of the receiver plugged into this machine.
const VENDOR: u16 = 0x10CE;
const PRODUCT: u16 = 0xEBA0;

/// How often a held jog renews its lease. The controller drops the move
/// after 350 ms without one.
const HEARTBEAT: Duration = Duration::from_millis(100);
/// How long a held move outlives the handset's last report. The handset
/// repeats its report while a key is down, so silence this long means it
/// dropped out (flat battery, out of range) and the move is released.
const SILENCE: Duration = Duration::from_secs(1);
/// How often the handset is told the UTC day it folds into key checksums.
const CLOCK: Duration = Duration::from_secs(2);

/// One accepted button report.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Report {
    /// Key codes in the two slots. Zero is released; `0xFF` is ignored.
    pub keys: [u8; 2],
}

/// A press edge. A continued hold is not an effect; the driver renews that
/// lease on its own timer.
#[derive(Clone, Debug)]
pub(crate) enum Effect {
    /// Begin a jog. A step has no lease; a continuous jog is held under one.
    Start(Motion, Option<Lease>),
    /// The continuous jog was released, or replaced by another move.
    End(Lease),
}

/// How the handset's arrows move, selected by FAST/STEP.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Pace {
    /// Held jog at the slow speed.
    #[default]
    Slow,
    /// Held jog at the fast speed.
    Fast,
    /// One step of the machine's step length, per press.
    Step,
}

impl Pace {
    const fn next(self) -> Self {
        match self {
            Self::Slow => Self::Fast,
            Self::Fast => Self::Step,
            Self::Step => Self::Slow,
        }
    }

    const fn held(self) -> bool {
        !matches!(self, Self::Step)
    }

    fn detail(self, step_mm: f64) -> String {
        match self {
            Self::Slow => "Wireless remote · Slow".to_owned(),
            Self::Fast => "Wireless remote · Fast".to_owned(),
            Self::Step => format!("Wireless remote · Step {step_mm} mm"),
        }
    }
}

/// The move a press starts.
#[derive(Clone, Debug)]
pub(crate) enum Motion {
    /// X, Y, or a diagonal.
    Xy(JogRequest),
    /// The head's Z drive, held.
    Head(OutputRequest),
    /// The W table, held.
    Table(TableRequest),
    /// A gas valve, held: the open job's cut gas, or air without one. The
    /// valve is chosen when the press starts.
    Blow,
}

/// FAST/STEP. While this handset's button is held the report is key `0x0D`.
const FAST_STEP: [u8; 1] = [0x0D];
/// FN, held in one slot while Z+ or Z− is in the other to move W instead.
const FN: u8 = 0x0B;
const Z_UP: u8 = 0x10;
const Z_DOWN: u8 = 0x0E;
/// Z-Calibration. With FN held it calibrates Z; alone it does nothing.
const Z_CALIBRATE: u8 = 0x0C;
/// Pause, like the run panel's Pause. FN+Pause is not assigned.
const PAUSE: u8 = 0x09;
/// STOP, with or without FN.
const STOP: u8 = 0x0A;
/// Frame, like the run panel's Frame · laser off. FN+Frame is not assigned.
const FRAME: u8 = 0x06;
/// `GoTo` Origin, like the run panel's Go origin. FN+`GoTo` Origin is not assigned.
const GO_ORIGIN: u8 = 0x07;
/// Blow Air, held. FN+Blow Air is not assigned.
const BLOW_AIR: u8 = 0x05;
/// Axis numbers for the head and the table; 0 and 1 are X and Y.
const HEAD: usize = 2;
const TABLE: usize = 3;
/// Blow rides the held-jog lease as a further axis.
const AIR: usize = 4;
/// Low Air's proportional pressure when no job is compiled and the machine
/// has no High Air valve: the default of the app's Manual outputs.
const LOW_AIR_BAR: f64 = 5.;

/// The machine's saved settings a jog is built from.
#[derive(Clone, Copy, Debug)]
struct Settings {
    /// One Step-pace move of X or Y, in millimetres.
    step_mm: f64,
    /// The W speeds every screen uses for the slow and fast paces.
    table: TableSpeeds,
}

/// The jog currently owned by the handset, if a direction is held.
#[derive(Default)]
#[allow(
    clippy::struct_excessive_bools,
    reason = "one independent latch per handset button, not a state machine"
)]
struct Hand {
    sequence: u64,
    active: Option<Jog>,
    pace: Pace,
    /// FAST/STEP was down on the previous report, so a hold does not cycle again.
    pace_down: bool,
    /// FN+Z-Calibration was down on the previous report.
    calibrate_down: bool,
    /// Pause was down on the previous report.
    pause_down: bool,
    /// STOP was down on the previous report.
    stop_down: bool,
    /// Frame was down on the previous report.
    frame_down: bool,
    /// `GoTo` Origin was down on the previous report.
    origin_down: bool,
    /// Every key that holds a move must come up before another move starts:
    /// set by STOP, a refused start, FN changing under a held Z or Blow Air
    /// key, and a handset that went silent.
    must_release: bool,
    /// FN was down on the previous report.
    fn_down: bool,
    /// Z+, Z− or Blow Air, which FN changes the meaning of, was down on the
    /// previous report.
    fn_keyed: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Jog {
    axis: usize,
    positive: bool,
    diagonal: Option<bool>,
    pace: Pace,
}

impl Jog {
    /// The head and the table only move while held; Step applies to X and Y.
    const fn held(self) -> bool {
        self.pace.held() || self.axis >= HEAD
    }
}

impl Hand {
    fn lease(&self) -> Lease {
        Lease { client: "handheld".to_owned(), sequence: self.sequence }
    }

    fn lease_for(&self, jog: Jog) -> Option<Lease> {
        jog.held().then(|| self.lease())
    }

    /// A new FAST/STEP press, not a hold of the same press.
    fn pace(&mut self, report: Report) -> bool {
        let down = report.keys.iter().any(|key| FAST_STEP.contains(key));
        let pressed = down && !self.pace_down;
        self.pace_down = down;
        if pressed {
            self.pace = self.pace.next();
        }
        pressed
    }

    /// A new FN+Z-Calibration press, not a hold of the same press.
    fn calibrate(&mut self, report: Report) -> bool {
        let down = report.keys.contains(&FN) && report.keys.contains(&Z_CALIBRATE);
        let pressed = down && !self.calibrate_down;
        self.calibrate_down = down;
        pressed
    }

    /// A new Pause press. FN+Pause is left unmapped, and releasing FN while
    /// Pause is still held is not another press. Pause takes no lease.
    fn pause(&mut self, report: Report) -> bool {
        let down = report.keys.contains(&PAUSE);
        let pressed = down && !self.pause_down && !report.keys.contains(&FN);
        self.pause_down = down;
        pressed
    }

    /// A new STOP press. FN in the other slot does not change it, and a hold
    /// does not stop again. STOP takes no lease of its own.
    fn stop(&mut self, report: Report) -> bool {
        let down = report.keys.contains(&STOP);
        let pressed = down && !self.stop_down;
        self.stop_down = down;
        pressed
    }

    /// A new Frame press. Like Pause, FN+Frame is left unmapped and letting
    /// FN go while Frame is held is not a press. Frame takes no lease: the
    /// frame is a program, and STOP ends it.
    fn frame(&mut self, report: Report) -> bool {
        let down = report.keys.contains(&FRAME);
        let pressed = down && !self.frame_down && !report.keys.contains(&FN);
        self.frame_down = down;
        pressed
    }

    /// A new `GoTo` Origin press. Like Frame, FN+`GoTo` Origin is unmapped and
    /// letting FN go while it is held is not a press. The move takes no
    /// lease: it runs to the origin, and STOP ends it.
    fn origin(&mut self, report: Report) -> bool {
        let down = report.keys.contains(&GO_ORIGIN);
        let pressed = down && !self.origin_down && !report.keys.contains(&FN);
        self.origin_down = down;
        pressed
    }

    /// The move `report` asks for now. It is [`jog_of`] until something ends
    /// the press: STOP, a refused start, or FN pressed or let go while Z+, Z−
    /// or Blow Air stays down (which would otherwise turn a table jog into a
    /// head jog). After that nothing starts until every holding key is up,
    /// so a key still held cannot move the machine again on its own.
    fn wanted(&mut self, report: Report) -> Option<Jog> {
        if !holding(report) {
            self.must_release = false;
        }
        let fn_down = report.keys.contains(&FN);
        let fn_keyed = report.keys.iter().any(|key| matches!(*key, Z_UP | Z_DOWN | BLOW_AIR));
        if fn_keyed && self.fn_keyed && fn_down != self.fn_down {
            self.must_release = true;
        }
        self.fn_down = fn_down;
        self.fn_keyed = fn_keyed;
        if report.keys.contains(&STOP) && (holding(report) || self.active.is_some()) {
            self.must_release = true;
        }
        if self.must_release { None } else { jog_of(report, self.pace) }
    }
}

/// Whether a key that holds a move is down: a direction, Z+, Z− or Blow Air.
fn holding(report: Report) -> bool {
    report
        .keys
        .iter()
        .any(|key| matches!(*key, 0x11 | 0x13 | 0x12 | 0x0F | Z_UP | Z_DOWN | BLOW_AIR))
}

/// Press and release edges. A continued hold produces nothing; the driver
/// renews a continuous jog's lease on its own timer. A step is one move per
/// press and is not cancelled when the button comes up.
fn transition(hand: &mut Hand, wanted: Option<Jog>, settings: Settings) -> Vec<Effect> {
    match (hand.active, wanted) {
        (Some(current), Some(next)) if current == next => Vec::new(),
        (Some(current), Some(next)) => {
            let end = current.held().then(|| hand.lease());
            hand.sequence += 1;
            hand.active = Some(next);
            let mut effects = Vec::new();
            effects.extend(end.map(Effect::End));
            effects.push(Effect::Start(request(next, settings), hand.lease_for(next)));
            effects
        }
        (None, Some(next)) => {
            hand.sequence += 1;
            hand.active = Some(next);
            vec![Effect::Start(request(next, settings), hand.lease_for(next))]
        }
        (Some(current), None) => {
            let end = current.held().then(|| hand.lease());
            hand.active = None;
            end.map(Effect::End).into_iter().collect()
        }
        (None, None) => Vec::new(),
    }
}

fn request(jog: Jog, settings: Settings) -> Motion {
    let fast = jog.pace == Pace::Fast;
    match jog.axis {
        HEAD => Motion::Head(OutputRequest::HeadJog { up: jog.positive, fast }),
        AIR => Motion::Blow,
        TABLE => Motion::Table(TableRequest {
            positive: jog.positive,
            speed_mm_s: settings.table.speed(fast),
        }),
        axis => Motion::Xy(JogRequest {
            axis,
            positive: jog.positive,
            step_mm: if jog.pace.held() { None } else { Some(settings.step_mm) },
            fast,
            diagonal: jog.diagonal,
        }),
    }
}

/// The held direction at `pace`, or nothing when the pad is released, STOP is
/// held, or the two directions of one axis contradict. FAST/STEP, FN and
/// Pause are not directions. STOP is not one either, with or without FN, so
/// the jog this handset was holding ends and its lease is released. X and Y
/// win over Z when both are held. Blow Air is a held press too, the air
/// valve standing in as one more axis; any direction wins over it.
fn jog_of(report: Report, pace: Pace) -> Option<Jog> {
    if report.keys.contains(&STOP) {
        return None;
    }
    let mut x = None;
    let mut y = None;
    let mut z = None;
    for key in report.keys {
        match key {
            0x11 => assign(&mut x, false),
            0x13 => assign(&mut x, true),
            0x12 => assign(&mut y, false),
            0x0F => assign(&mut y, true),
            Z_UP => assign(&mut z, true),
            Z_DOWN => assign(&mut z, false),
            _ => {}
        }
    }
    match (x, y) {
        (Some(positive), None) => Some(Jog { axis: 0, positive, diagonal: None, pace }),
        (None, Some(positive)) => Some(Jog { axis: 1, positive, diagonal: None, pace }),
        (Some(positive), Some(other)) => {
            Some(Jog { axis: 0, positive, diagonal: Some(other), pace })
        }
        (None, None) => z
            .map(|positive| {
                let axis = if report.keys.contains(&FN) { TABLE } else { HEAD };
                Jog { axis, positive, diagonal: None, pace }
            })
            .or_else(|| {
                // Air ignores the pace, so FAST/STEP does not reopen the valve.
                (report.keys.contains(&BLOW_AIR) && !report.keys.contains(&FN)).then_some(Jog {
                    axis: AIR,
                    positive: true,
                    diagonal: None,
                    pace: Pace::Slow,
                })
            }),
    }
}

/// The valve Blow opens. With a job compiled to cut it is that job's cut gas
/// and pressure, which the compiler already chose for the current laser mode (CO2
/// cuts with High Air). With none, or with only a dry run compiled, which
/// binds no gas, it is High Air, else Low Air at
/// [`LOW_AIR_BAR`]. `assigned` lists the valves bound in the current mode.
fn blow_request(
    assigned: [bool; 6],
    cut: Option<(u8, f64)>,
) -> std::result::Result<OutputRequest, &'static str> {
    match cut {
        Some((selector, pressure)) if assigned.get(usize::from(selector)) == Some(&true) => {
            Ok(OutputRequest::Gas { selector, pressure: pressure.clamp(0., 100.) })
        }
        Some(_) => Err("the job's gas valve is not assigned in this laser mode"),
        None if assigned[3] => Ok(OutputRequest::Gas { selector: 3, pressure: 0. }),
        None if assigned[0] => Ok(OutputRequest::Gas { selector: 0, pressure: LOW_AIR_BAR }),
        None => Err("no air valve is assigned"),
    }
}

/// First direction wins. The opposite direction on the same axis cancels it.
fn assign(slot: &mut Option<bool>, positive: bool) {
    match *slot {
        None => *slot = Some(positive),
        Some(current) if current != positive => *slot = None,
        Some(_) => {}
    }
}

/// Eight-byte output that tells the handset the UTC day used in [`decode`].
pub(crate) fn clock_report(day: u8) -> [u8; 8] {
    [0x06, 0xFE, 0xFD, day, 0, 0, 0, 0]
}

/// Accepts a six-byte button report.
///
/// Byte 5 is either byte 1 minus key 1, or `(key 1 + !byte 1) XOR !byte 1`.
/// This handset sends both: the first while its stored day covers byte 1,
/// and the second, which is `PHBX.dll`'s check for day 0, the rest of the
/// time. `0xFF` in a key slot is discarded, matching the DLL, which treats
/// it as no key.
pub(crate) fn decode(packet: &[u8]) -> Option<Report> {
    if packet.len() < 6 || packet[0] != 0x04 {
        return None;
    }
    let packet = &packet[..6];
    let stamp = packet[1];
    let key = packet[2];
    let sum = packet[5];
    let stored = stamp.wrapping_sub(key);
    let dayless = key.wrapping_add(!stamp) ^ !stamp;
    if sum != stored && sum != dayless {
        return None;
    }
    Some(Report { keys: [live(packet[2]), live(packet[3])] })
}

fn live(key: u8) -> u8 {
    if key == 0xFF { 0 } else { key }
}

/// Watches the receiver until the server closes. Only the Windows build
/// has a receiver to open.
pub(crate) fn start(shared: Shared) {
    #[cfg(windows)]
    tokio::spawn(windows::run(shared));
    #[cfg(not(windows))]
    drop(shared);
}

#[cfg(windows)]
mod windows {
    use super::{
        CLOCK, HEARTBEAT, Hand, Lease, PRODUCT, Report, SILENCE, VENDOR, clock_report, decode,
        transition,
    };
    use crate::coordinator::Shared;
    use crate::document::RemoteView;
    use std::sync::Arc;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::mpsc::{self, Receiver, TryRecvError};
    use std::time::{Duration, Instant};

    pub(super) async fn run(shared: Shared) {
        let mut shown = String::new();
        loop {
            if closed(&shared) {
                clear(&shared, &mut shown).await;
                return;
            }
            match listen(&shared, &mut shown).await {
                Outcome::Stopped => {
                    clear(&shared, &mut shown).await;
                    return;
                }
                Outcome::Absent => {
                    publish(&shared, &mut shown, String::new()).await;
                }
                Outcome::Busy => {
                    publish(
                        &shared,
                        &mut shown,
                        "Wireless remote is in use by another program".to_owned(),
                    )
                    .await;
                }
                Outcome::Lost(error) => {
                    tracing::warn!(%error, "wireless remote stopped");
                    publish(&shared, &mut shown, String::new()).await;
                }
            }
            if wait(&shared, Duration::from_secs(2)).await {
                clear(&shared, &mut shown).await;
                return;
            }
        }
    }

    enum Outcome {
        Stopped,
        Absent,
        Busy,
        Lost(String),
    }

    async fn listen(shared: &Shared, shown: &mut String) -> Outcome {
        let (events, stop) = match open_reader() {
            Ok(open) => open,
            Err(OpenError::Absent) => return Outcome::Absent,
            Err(OpenError::Busy) => return Outcome::Busy,
            Err(OpenError::Other(error)) => return Outcome::Lost(error),
        };
        let step_mm = step_length(shared).await;
        publish(shared, shown, super::Pace::Slow.detail(step_mm)).await;
        let _stop_reader = StopReader(Arc::clone(&stop));
        let mut hand = Hand::default();
        let mut last_beat = Instant::now();
        let mut last_report = Instant::now();
        let mut last_mismatch = None;
        loop {
            if closed(shared) {
                release(shared, &mut hand).await;
                stop.store(true, Ordering::Relaxed);
                return Outcome::Stopped;
            }
            match events.try_recv() {
                Ok(Event::Report(bytes)) => match decode(&bytes) {
                    Some(report) => {
                        last_report = Instant::now();
                        if report.keys != [0, 0] {
                            tracing::debug!(?report.keys, "wireless remote keys");
                        }
                        apply(shared, &mut hand, report).await;
                        let step_mm = step_length(shared).await;
                        publish(shared, shown, hand.pace.detail(step_mm)).await;
                    }
                    None => {
                        if last_mismatch.is_none_or(|at: Instant| at.elapsed() > CLOCK) {
                            tracing::info!(?bytes, "wireless remote report did not match");
                            last_mismatch = Some(Instant::now());
                        }
                    }
                },
                Ok(Event::Lost(error)) => {
                    release(shared, &mut hand).await;
                    return Outcome::Lost(error);
                }
                Err(TryRecvError::Empty) => {}
                Err(TryRecvError::Disconnected) => {
                    release(shared, &mut hand).await;
                    return Outcome::Lost("the remote reader stopped".to_owned());
                }
            }
            if hand.active.is_some_and(super::Jog::held) && last_report.elapsed() >= SILENCE {
                tracing::warn!("wireless remote went silent during a held move; releasing it");
                release(shared, &mut hand).await;
                hand.must_release = true;
            }
            if hand.active.is_some_and(super::Jog::held) && last_beat.elapsed() >= HEARTBEAT {
                let lease = hand.lease();
                if let Err(error) = crate::machine::heartbeat(shared, lease) {
                    tracing::debug!(%error, "wireless remote heartbeat");
                }
                last_beat = Instant::now();
            }
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
    }

    async fn apply(shared: &Shared, hand: &mut Hand, report: Report) {
        // One shot per press, with no lease. A refusal is logged the same
        // way as a jog the machine will not start. STOP ends a held jog
        // below, because `jog_of` treats it as no direction.
        if hand.stop(report) {
            match crate::machine::stop(shared).await {
                Ok(()) => tracing::info!("wireless remote stop"),
                Err(error) => tracing::info!(%error, "wireless remote"),
            }
        }
        if hand.pause(report) {
            match crate::machine::hold(shared).await {
                Ok(()) => tracing::info!("wireless remote pause"),
                Err(error) => tracing::info!(%error, "wireless remote"),
            }
        }
        if hand.pace(report) {
            tracing::info!(keys = ?report.keys, pace = ?hand.pace, "wireless remote pace");
        }
        // These prepare, compile or switch the laser mode before they start,
        // so each runs on its own task: STOP and a held move's heartbeat are
        // never kept waiting behind one.
        if hand.calibrate(report) {
            let shared = shared.clone();
            tokio::spawn(async move {
                match crate::machine::calibrate(&shared).await {
                    Ok(()) => tracing::info!("wireless remote calibrate Z"),
                    Err(error) => tracing::info!(%error, "wireless remote"),
                }
            });
        }
        if hand.frame(report) {
            let shared = shared.clone();
            tokio::spawn(async move {
                match crate::machine::frame(&shared).await {
                    Ok(()) => tracing::info!("wireless remote frame"),
                    Err(error) => tracing::info!(%error, "wireless remote"),
                }
            });
        }
        if hand.origin(report) {
            let fast = hand.pace == super::Pace::Fast;
            let shared = shared.clone();
            tokio::spawn(async move {
                match crate::machine::go_origin(&shared, fast).await {
                    Ok(()) => tracing::info!(fast, "wireless remote go origin"),
                    Err(error) => tracing::info!(%error, "wireless remote"),
                }
            });
        }
        let settings = super::Settings {
            step_mm: step_length(shared).await,
            table: shared.lock().await.table_speeds,
        };
        let wanted = hand.wanted(report);
        for effect in transition(hand, wanted, settings) {
            match effect {
                super::Effect::Start(motion, lease) => {
                    if let Err(error) = begin(shared, motion, lease.clone()).await {
                        // The run panel already says why a jog is refused.
                        // The press is spent: the key must come up first.
                        tracing::info!(%error, "wireless remote");
                        hand.active = None;
                        hand.must_release = true;
                        if let Some(lease) = lease {
                            let _ = crate::machine::release(shared, lease).await;
                        }
                    }
                }
                super::Effect::End(lease) => {
                    if let Err(error) = crate::machine::release(shared, lease).await {
                        tracing::info!(%error, "wireless remote");
                    }
                }
            }
        }
    }

    async fn begin(
        shared: &Shared,
        motion: super::Motion,
        lease: Option<Lease>,
    ) -> crate::Result<()> {
        let held = || {
            lease
                .clone()
                .ok_or_else(|| crate::Error::Request("a held move needs a press identity".into()))
        };
        match motion {
            super::Motion::Xy(request) => crate::machine::jog(shared, request, lease.clone()).await,
            super::Motion::Head(request) => crate::machine::outputs(shared, request, held()?).await,
            super::Motion::Table(request) => crate::machine::table(shared, request, held()?).await,
            super::Motion::Blow => {
                let (assigned, cut) = {
                    let coordinator = shared.lock().await;
                    let hardware = &coordinator.bound()?.outputs.hardware;
                    let assigned = std::array::from_fn(|selector| {
                        hardware.gas_enabled && hardware.gas_ports[selector].is_some()
                    });
                    // A dry run binds no gas; it must not stand in for the job's.
                    let cut = coordinator
                        .draft
                        .as_ref()
                        .and_then(|draft| draft.compiled.as_ref())
                        .filter(|compiled| !compiled.dry_run)
                        .map(|compiled| {
                            (compiled.job.settings.gas, compiled.job.settings.pressure)
                        });
                    (assigned, cut)
                };
                let request = super::blow_request(assigned, cut)
                    .map_err(|reason| crate::Error::Refused(reason.into()))?;
                tracing::info!(?request, "wireless remote blow");
                crate::machine::outputs(shared, request, held()?).await
            }
        }
    }

    /// `PECParam.EC.ECStepLength`, or 1 mm when the machine files do not say.
    async fn step_length(shared: &Shared) -> f64 {
        let coordinator = shared.lock().await;
        coordinator
            .bundle
            .as_ref()
            .and_then(|bundle| bundle.group("ECParam", "EC").ok())
            .and_then(|attributes| attributes.get("ECStepLength"))
            .and_then(|text| text.trim().parse::<f64>().ok())
            .filter(|length| length.is_finite() && *length > 0. && *length <= 1000.)
            .unwrap_or(1.)
    }

    async fn release(shared: &Shared, hand: &mut Hand) {
        apply(shared, hand, Report { keys: [0, 0] }).await;
    }

    async fn publish(shared: &Shared, shown: &mut String, detail: String) {
        if *shown == detail {
            return;
        }
        shown.clone_from(&detail);
        let mut coordinator = shared.lock().await;
        coordinator.set_remote(RemoteView { detail });
    }

    async fn clear(shared: &Shared, shown: &mut String) {
        publish(shared, shown, String::new()).await;
    }

    fn closed(shared: &Shared) -> bool {
        *shared.closing.borrow()
    }

    /// Sleeps, and reports whether the server asked to stop.
    async fn wait(shared: &Shared, duration: Duration) -> bool {
        let mut closing = shared.closing.subscribe();
        tokio::select! {
            () = tokio::time::sleep(duration) => false,
            changed = closing.wait_for(|closing| *closing) => changed.is_ok(),
        }
    }

    enum Event {
        Report(Vec<u8>),
        Lost(String),
    }

    struct StopReader(Arc<AtomicBool>);

    impl Drop for StopReader {
        fn drop(&mut self) {
            self.0.store(true, Ordering::Relaxed);
        }
    }

    fn open_reader() -> Result<(Receiver<Event>, Arc<AtomicBool>), OpenError> {
        let api = hidapi::HidApi::new().map_err(|error| OpenError::Other(error.to_string()))?;
        let paths: Vec<_> = api
            .device_list()
            .filter(|device| device.vendor_id() == VENDOR && device.product_id() == PRODUCT)
            .map(|device| device.path().to_owned())
            .collect();
        if paths.is_empty() {
            return Err(OpenError::Absent);
        }
        let mut devices = Vec::new();
        let mut denied = false;
        for path in &paths {
            match api.open_path(path) {
                Ok(device) => devices.push(device),
                Err(error) => {
                    let text = error.to_string();
                    tracing::debug!(%text, "wireless remote interface");
                    if denied_text(&text) {
                        denied = true;
                    }
                }
            }
        }
        if devices.is_empty() {
            return Err(if denied { OpenError::Busy } else { OpenError::Absent });
        }
        let (sender, events) = mpsc::channel();
        let stop = Arc::new(AtomicBool::new(false));
        let flag = Arc::clone(&stop);
        std::thread::Builder::new()
            .name("xhc-remote".to_owned())
            .spawn(move || read_loop(&devices, &sender, &flag))
            .map_err(|error| OpenError::Other(error.to_string()))?;
        Ok((events, stop))
    }

    fn denied_text(text: &str) -> bool {
        let lower = text.to_ascii_lowercase();
        lower.contains("access") || lower.contains("denied") || lower.contains("in use")
    }

    fn read_loop(devices: &[hidapi::HidDevice], sender: &mpsc::Sender<Event>, stop: &AtomicBool) {
        let mut last_clock = None;
        let mut buffer = [0u8; 64];
        while !stop.load(Ordering::Relaxed) {
            if last_clock.is_none_or(|at: Instant| at.elapsed() >= CLOCK) {
                let packet = clock_report(utc_day());
                for device in devices {
                    if let Err(error) = device.write(&packet) {
                        tracing::debug!(%error, "wireless remote clock");
                    }
                }
                last_clock = Some(Instant::now());
            }
            let mut failed = 0;
            for device in devices {
                if stop.load(Ordering::Relaxed) {
                    return;
                }
                match device.read_timeout(&mut buffer, 50) {
                    Ok(0) => {}
                    Ok(size) => {
                        if sender.send(Event::Report(buffer[..size].to_vec())).is_err() {
                            return;
                        }
                    }
                    Err(error) => {
                        failed += 1;
                        tracing::debug!(%error, "wireless remote read");
                    }
                }
            }
            if failed == devices.len() {
                let _ = sender.send(Event::Lost("the receiver stopped responding".to_owned()));
                return;
            }
        }
    }

    enum OpenError {
        Absent,
        Busy,
        Other(String),
    }

    /// UTC day of the month, which is what the receiver's checksum uses.
    #[allow(unsafe_code)]
    fn utc_day() -> u8 {
        #[repr(C)]
        struct SystemTime {
            year: u16,
            month: u16,
            day_of_week: u16,
            day: u16,
            hour: u16,
            minute: u16,
            second: u16,
            milliseconds: u16,
        }
        #[link(name = "kernel32")]
        unsafe extern "system" {
            fn GetSystemTime(time: *mut SystemTime);
        }
        let mut time = SystemTime {
            year: 0,
            month: 0,
            day_of_week: 0,
            day: 0,
            hour: 0,
            minute: 0,
            second: 0,
            milliseconds: 0,
        };
        // The vendor DLL reads the day with GetSystemTime and folds it into
        // the button checksum, so the same call is required here.
        unsafe {
            GetSystemTime(&raw mut time);
        }
        u8::try_from(time.day).unwrap_or(0)
    }
}

#[cfg(test)]
#[allow(clippy::float_cmp, reason = "saved speeds and pressures pass through unchanged")]
mod tests {
    use super::{
        AIR, BLOW_AIR, FAST_STEP, FN, FRAME, GO_ORIGIN, HEAD, Hand, Jog, LOW_AIR_BAR, Motion,
        PAUSE, Pace, Report, STOP, Settings, TABLE, blow_request, clock_report, decode, jog_of,
        transition,
    };
    use crate::machine::OutputRequest;
    use crate::table_jog::TableSpeeds;

    fn report(keys: [u8; 2]) -> Report {
        Report { keys }
    }

    fn settings() -> Settings {
        Settings { step_mm: 1., table: TableSpeeds { slow_mm_s: 12., fast_mm_s: 34. } }
    }

    fn packet(stamp: u8, keys: [u8; 2]) -> [u8; 6] {
        [0x04, stamp, keys[0], keys[1], 0, stamp.wrapping_sub(keys[0])]
    }

    #[test]
    fn captured_presses_decode_to_their_directions() {
        // Reports from this machine's receiver, each rejected by the old day check.
        assert_eq!(decode(&[4, 16, 0x13, 0, 0, 253]), Some(report([0x13, 0])));
        assert_eq!(decode(&[4, 16, 0x0F, 0, 0, 1]), Some(report([0x0F, 0])));
        assert_eq!(decode(&[4, 16, 0x11, 0, 0, 255]), Some(report([0x11, 0])));
        assert_eq!(decode(&[4, 16, 0, 0, 0, 16]), Some(report([0, 0])));
        assert_eq!(decode(&[4, 16, 13, 0, 0, 3]), Some(report([0x0D, 0])));
        assert_eq!(jog_of(decode(&[4, 16, 0x13, 0, 0, 253]).unwrap(), Pace::Slow).unwrap().axis, 0);
    }

    #[test]
    fn a_matching_report_keeps_both_keys() {
        let bytes = packet(0x10, [0x11, 0x0F]);
        assert_eq!(decode(&bytes), Some(report([0x11, 0x0F])));
    }

    #[test]
    fn a_bad_checksum_or_a_short_packet_is_refused() {
        let mut bytes = packet(0x10, [0x13, 0]);
        bytes[5] ^= 1;
        assert_eq!(decode(&bytes), None);
        assert_eq!(decode(&bytes[..5]), None);
        bytes[0] = 0;
        bytes[5] ^= 1;
        assert_eq!(decode(&bytes), None);
    }

    #[test]
    fn a_blank_key_slot_is_not_a_direction() {
        let bytes = packet(0x10, [0xFF, 0x00]);
        assert_eq!(decode(&bytes), Some(report([0, 0])));
        assert_eq!(jog_of(report([0, 0]), Pace::Slow), None);
    }

    fn moved(axis: usize, positive: bool, pace: Pace) -> Jog {
        Jog { axis, positive, diagonal: None, pace }
    }

    #[test]
    fn directions_follow_the_handset_codes() {
        assert_eq!(jog_of(report([0x13, 0]), Pace::Slow), Some(moved(0, true, Pace::Slow)));
        assert_eq!(jog_of(report([0, 0x11]), Pace::Fast), Some(moved(0, false, Pace::Fast)));
        assert_eq!(jog_of(report([0x0F, 0]), Pace::Slow), Some(moved(1, true, Pace::Slow)));
        assert_eq!(jog_of(report([0x12, 0]), Pace::Slow), Some(moved(1, false, Pace::Slow)));
        assert_eq!(
            jog_of(report([0x13, 0x0F]), Pace::Slow),
            Some(Jog { axis: 0, positive: true, diagonal: Some(true), pace: Pace::Slow })
        );
        assert_eq!(jog_of(report([0x11, 0x13]), Pace::Slow), None);
        assert_eq!(jog_of(report([FAST_STEP[0], 0]), Pace::Fast), None);
        assert_eq!(
            jog_of(report([0x13, FAST_STEP[0]]), Pace::Fast),
            Some(moved(0, true, Pace::Fast))
        );
    }

    #[test]
    fn fast_step_cycles_and_a_step_is_not_cancelled_on_release() {
        let mut hand = Hand::default();
        assert!(hand.pace(report([FAST_STEP[0], 0])));
        assert_eq!(hand.pace, Pace::Fast);
        assert!(!hand.pace(report([FAST_STEP[0], 0])), "holding the button does not cycle again");
        assert!(!hand.pace(report([0, 0])));
        assert!(hand.pace(report([0, FAST_STEP[0]])));
        assert_eq!(hand.pace, Pace::Step);
        let pace = hand.pace;
        let started = transition(&mut hand, jog_of(report([0x13, 0]), pace), settings());
        let super::Effect::Start(Motion::Xy(request), lease) = &started[0] else {
            panic!("one step")
        };
        assert_eq!((request.step_mm, request.fast, lease.is_none()), (Some(1.), false, true));
        assert!(
            transition(&mut hand, None, settings()).is_empty(),
            "releasing a step does not stop it"
        );
        assert!(!hand.pace(report([0, 0])));
        assert!(hand.pace(report([FAST_STEP[0], 0])));
        assert_eq!(hand.pace, Pace::Slow);
    }

    #[test]
    fn holding_renews_nothing_until_the_direction_changes() {
        let mut hand = Hand::default();
        let right = Some(moved(0, true, Pace::Slow));
        let started = transition(&mut hand, right, settings());
        assert!(matches!(started.as_slice(), [super::Effect::Start(_, Some(_))]));
        assert!(transition(&mut hand, right, settings()).is_empty());
        let ended = transition(&mut hand, None, settings());
        assert!(matches!(ended.as_slice(), [super::Effect::End(_)]));
        assert!(hand.active.is_none());
    }

    #[test]
    fn changing_direction_releases_the_old_press_first() {
        let mut hand = Hand::default();
        transition(&mut hand, Some(moved(0, true, Pace::Slow)), settings());
        let effects = transition(&mut hand, Some(moved(1, false, Pace::Fast)), settings());
        assert!(matches!(effects.as_slice(), [super::Effect::End(_), super::Effect::Start(_, _)]));
        let super::Effect::End(released) = &effects[0] else { panic!("release first") };
        let super::Effect::Start(Motion::Xy(request), Some(started)) = &effects[1] else {
            panic!("then start")
        };
        assert!(request.fast);
        assert!(started.sequence > released.sequence);
    }

    #[test]
    fn z_moves_the_head_and_fn_with_z_moves_the_table() {
        // Captured from this handset: Z+, Z−, FN held, FN+Z+, FN+Z−.
        let z_up = decode(&[4, 16, 16, 0, 0, 0]).unwrap();
        let z_down = decode(&[4, 16, 14, 0, 0, 2]).unwrap();
        let fn_alone = decode(&[4, 16, 11, 0, 0, 5]).unwrap();
        let w_up = decode(&[4, 16, 11, 16, 0, 5]).unwrap();
        let w_down = decode(&[4, 16, 11, 14, 0, 5]).unwrap();
        assert_eq!(jog_of(z_up, Pace::Slow), Some(moved(HEAD, true, Pace::Slow)));
        assert_eq!(jog_of(z_down, Pace::Slow), Some(moved(HEAD, false, Pace::Slow)));
        assert_eq!(jog_of(fn_alone, Pace::Slow), None);
        assert_eq!(jog_of(w_up, Pace::Slow), Some(moved(TABLE, true, Pace::Slow)));
        assert_eq!(jog_of(w_down, Pace::Slow), Some(moved(TABLE, false, Pace::Slow)));

        let mut hand = Hand::default();
        assert!(!hand.pace(fn_alone), "FN is not FAST/STEP");
        assert!(!hand.pace(w_up));
    }

    #[test]
    fn the_head_and_table_are_held_even_in_step_pace() {
        let mut hand = Hand::default();
        let started = transition(&mut hand, Some(moved(HEAD, true, Pace::Fast)), settings());
        let [super::Effect::Start(Motion::Head(OutputRequest::HeadJog { up, fast }), Some(_))] =
            started.as_slice()
        else {
            panic!("a held head jog")
        };
        assert!(*up && *fast);
        let swapped = transition(&mut hand, Some(moved(TABLE, false, Pace::Step)), settings());
        let [super::Effect::End(_), super::Effect::Start(Motion::Table(table), Some(_))] =
            swapped.as_slice()
        else {
            panic!("the head is released before the table starts")
        };
        assert!(!table.positive);
        assert_eq!(table.speed_mm_s, 12., "Step pace moves the table at the saved slow speed");
        let ended = transition(&mut hand, None, settings());
        assert!(matches!(ended.as_slice(), [super::Effect::End(_)]), "releasing stops the table");
    }

    #[test]
    fn the_table_follows_the_saved_speeds() {
        for (pace, speed) in [(Pace::Slow, 12.), (Pace::Fast, 34.)] {
            let mut hand = Hand::default();
            let started = transition(&mut hand, Some(moved(TABLE, true, pace)), settings());
            let [super::Effect::Start(Motion::Table(table), Some(_))] = started.as_slice() else {
                panic!("a held table jog")
            };
            assert_eq!(table.speed_mm_s, speed, "{pace:?}");
        }
    }

    #[test]
    fn fn_with_z_calibration_calibrates_once_per_press() {
        // Captured from this handset: FN held, FN+Z-Calibration, Z-Calibration alone, released.
        let fn_alone = decode(&[4, 16, 11, 0, 0, 21]).unwrap();
        let calibrate = decode(&[4, 16, 11, 12, 0, 21]).unwrap();
        let without_fn = decode(&[4, 16, 12, 0, 0, 20]).unwrap();
        let released = decode(&[4, 16, 0, 0, 0, 0]).unwrap();
        assert_eq!(calibrate, report([0x0B, 0x0C]));
        assert_eq!(jog_of(calibrate, Pace::Slow), None, "Z-Calibration is not a jog");

        let mut hand = Hand::default();
        assert!(!hand.calibrate(fn_alone));
        assert!(hand.calibrate(calibrate));
        assert!(!hand.calibrate(calibrate), "holding does not calibrate again");
        assert!(!hand.calibrate(fn_alone));
        assert!(hand.calibrate(calibrate), "a second press calibrates again");
        assert!(!hand.calibrate(released));
        assert!(!hand.calibrate(without_fn), "Z-Calibration needs FN");
        assert!(!hand.pace(calibrate), "nor is it FAST/STEP");
    }

    #[test]
    fn the_clock_packet_carries_the_day_after_the_vendor_prefix() {
        assert_eq!(clock_report(9), [0x06, 0xFE, 0xFD, 9, 0, 0, 0, 0]);
    }

    #[test]
    fn pause_and_stop_follow_the_captured_keys() {
        // Pause is 0x09. FN+Pause is [0x0B, 0x09] and is not assigned.
        // STOP is 0x0A. FN+STOP is [0x0B, 0x0A] and still stops.
        let pause = decode(&packet(0x10, [PAUSE, 0])).unwrap();
        let fn_pause = decode(&packet(0x10, [FN, PAUSE])).unwrap();
        let stop = decode(&packet(0x10, [STOP, 0])).unwrap();
        let fn_stop = decode(&packet(0x10, [FN, STOP])).unwrap();
        let released = report([0, 0]);
        assert_eq!(
            (pause, fn_pause, stop, fn_stop),
            (report([0x09, 0]), report([0x0B, 0x09]), report([0x0A, 0]), report([0x0B, 0x0A]))
        );
        for keys in [pause, fn_pause, stop, fn_stop] {
            assert_eq!(jog_of(keys, Pace::Slow), None, "{keys:?} is not a jog");
        }

        let mut hand = Hand::default();
        assert!(hand.pause(pause));
        assert!(!hand.pause(pause), "holding Pause does not pause again");
        assert!(!hand.pause(released));
        assert!(hand.pause(pause), "a second press pauses again");
        assert!(!hand.pause(released));
        assert!(!hand.pause(fn_pause), "FN+Pause is unmapped");
        assert!(!hand.pause(pause), "letting FN go while Pause is held is not a new press");
        assert!(!hand.pause(released));
        assert!(hand.pause(pause), "Pause works again after it is released");
        assert_eq!(hand.sequence, 0, "Pause takes no lease");
        assert!(hand.active.is_none());

        assert!(hand.stop(stop));
        assert!(!hand.stop(stop), "holding STOP does not stop again");
        assert!(!hand.stop(released));
        assert!(hand.stop(fn_stop), "STOP fires with FN held");
        assert!(!hand.stop(fn_stop), "holding FN+STOP does not stop again");
        assert!(!hand.stop(stop), "letting FN go while STOP is held is not a new press");
        assert!(!hand.stop(released));
        assert!(hand.stop(stop), "STOP works again after it is released");
        assert_eq!(hand.sequence, 0, "STOP takes no lease");

        assert!(!hand.pace(pause) && !hand.pace(fn_pause));
        assert!(!hand.pace(stop) && !hand.pace(fn_stop));
        assert!(!hand.calibrate(fn_pause) && !hand.calibrate(fn_stop));
        assert!(!hand.pause(stop) && !hand.stop(pause));
    }

    #[test]
    fn go_origin_follows_the_captured_key_once_per_press() {
        // Captured from this handset: GoTo Origin is 0x07, repeated while held.
        let origin = decode(&packet(0x10, [GO_ORIGIN, 0])).unwrap();
        let fn_origin = decode(&packet(0x10, [FN, GO_ORIGIN])).unwrap();
        let released = report([0, 0]);
        assert_eq!(origin, report([0x07, 0]));
        assert_eq!(jog_of(origin, Pace::Fast), None, "GoTo Origin is not a jog");

        let mut hand = Hand::default();
        assert!(hand.origin(origin));
        assert!(!hand.origin(origin), "holding GoTo Origin does not move again");
        assert!(!hand.origin(released));
        assert!(hand.origin(origin), "a second press moves again");
        assert!(!hand.origin(released));
        assert!(!hand.origin(fn_origin), "FN+GoTo Origin is unmapped");
        assert!(!hand.origin(origin), "letting FN go while it is held is not a new press");
        assert_eq!(hand.sequence, 0, "GoTo Origin takes no lease");
        assert!(!hand.frame(origin) && !hand.pause(origin) && !hand.stop(origin));
        assert!(!hand.origin(report([FRAME, 0])));
    }

    #[test]
    fn blow_air_holds_the_valve_like_a_jog() {
        // Captured from this handset: Blow Air is 0x05, repeated while held.
        let air = decode(&packet(0x10, [BLOW_AIR, 0])).unwrap();
        assert_eq!(air, report([0x05, 0]));
        let held = jog_of(air, Pace::Slow).expect("Blow Air is held");
        assert_eq!((held.axis, held.diagonal), (AIR, None));
        assert!(held.held());
        assert_eq!(jog_of(air, Pace::Step), Some(held), "the pace does not change the valve");
        assert_eq!(jog_of(report([FN, BLOW_AIR]), Pace::Slow), None, "FN+Blow Air is unmapped");
        assert_eq!(jog_of(report([BLOW_AIR, STOP]), Pace::Slow), None, "STOP closes it");
        assert_eq!(jog_of(report([BLOW_AIR, 0x13]), Pace::Slow).map(|jog| jog.axis), Some(0));

        let mut hand = Hand::default();
        let opened = transition(&mut hand, jog_of(air, Pace::Slow), settings());
        let [super::Effect::Start(Motion::Blow, Some(lease))] = opened.as_slice() else {
            panic!("a held air valve: {opened:?}")
        };
        let lease = lease.clone();
        assert!(transition(&mut hand, jog_of(air, Pace::Fast), settings()).is_empty());
        let closed = transition(&mut hand, jog_of(report([0, 0]), Pace::Fast), settings());
        assert!(
            matches!(closed.as_slice(), [super::Effect::End(ended)] if *ended == lease),
            "releasing closes the valve under the same lease"
        );
    }

    #[test]
    fn blow_uses_the_job_gas_then_air() {
        // This machine in fiber mode: Low O₂, High Air and High N₂ are bound.
        let fiber = [false, true, false, true, false, true];
        assert!(
            matches!(
                blow_request(fiber, Some((5, 0.85))),
                Ok(OutputRequest::Gas { selector: 5, pressure }) if pressure == 0.85
            ),
            "the job's High N₂"
        );
        assert!(
            matches!(
                blow_request(fiber, Some((1, 3.))),
                Ok(OutputRequest::Gas { selector: 1, pressure }) if pressure == 3.
            ),
            "the job's Low O₂ at its pressure"
        );
        assert!(blow_request(fiber, Some((4, 1.))).is_err(), "High O₂ is not bound");
        assert!(blow_request(fiber, Some((9, 1.))).is_err(), "no such selector");
        assert!(
            matches!(
                blow_request(fiber, None),
                Ok(OutputRequest::Gas { selector: 3, pressure }) if pressure == 0.
            ),
            "High Air without a job"
        );
        let low = [true, false, false, false, false, false];
        assert!(matches!(
            blow_request(low, None),
            Ok(OutputRequest::Gas { selector: 0, pressure }) if pressure == LOW_AIR_BAR
        ));
        assert!(blow_request([false, true, true, false, true, true], None).is_err(), "no air");
    }

    #[test]
    fn frame_follows_the_captured_key_once_per_press() {
        // Captured from this handset: Frame is 0x06, repeated while held.
        let frame = decode(&packet(0x10, [FRAME, 0])).unwrap();
        let fn_frame = decode(&packet(0x10, [FN, FRAME])).unwrap();
        let released = report([0, 0]);
        assert_eq!(frame, report([0x06, 0]));
        assert_eq!(jog_of(frame, Pace::Slow), None, "Frame is not a jog");

        let mut hand = Hand::default();
        assert!(hand.frame(frame));
        assert!(!hand.frame(frame), "holding Frame does not frame again");
        assert!(!hand.frame(released));
        assert!(hand.frame(frame), "a second press frames again");
        assert!(!hand.frame(released));
        assert!(!hand.frame(fn_frame), "FN+Frame is unmapped");
        assert!(!hand.frame(frame), "letting FN go while Frame is held is not a new press");
        assert!(!hand.frame(released));
        assert_eq!(hand.sequence, 0, "Frame takes no lease");
        assert!(hand.active.is_none());

        assert!(!hand.pace(frame) && !hand.calibrate(frame));
        assert!(!hand.pause(frame) && !hand.stop(frame));
        assert!(!hand.frame(report([PAUSE, 0])) && !hand.frame(report([STOP, 0])));
    }

    #[test]
    fn a_key_still_held_after_stop_does_not_move_again() {
        let mut hand = Hand::default();
        let up = report([0x0F, 0]);
        let wanted = hand.wanted(up);
        assert!(wanted.is_some());
        transition(&mut hand, wanted, settings());
        let wanted = hand.wanted(report([0x0F, STOP]));
        assert_eq!(wanted, None);
        assert!(matches!(
            transition(&mut hand, wanted, settings()).as_slice(),
            [super::Effect::End(_)]
        ));
        assert_eq!(hand.wanted(up), None, "STOP let go with Y+ still down");
        assert_eq!(hand.wanted(report([0x13, 0x0F])), None, "nor does another key start one");
        assert_eq!(hand.wanted(report([0, 0])), None);
        assert!(hand.wanted(up).is_some(), "a new press jogs again");

        // STOP reported alone while a jog is held still spends the press.
        let wanted = hand.wanted(up);
        transition(&mut hand, wanted, settings());
        assert_eq!(hand.wanted(report([STOP, 0])), None);
        transition(&mut hand, None, settings());
        assert_eq!(hand.wanted(up), None);

        // STOP with nothing held does not block the next press.
        let mut idle = Hand::default();
        assert_eq!(idle.wanted(report([STOP, 0])), None);
        assert!(idle.wanted(up).is_some());

        // A refused start, or a handset that went silent, sets the same latch.
        let mut refused = Hand { must_release: true, ..Hand::default() };
        assert_eq!(refused.wanted(up), None);
        assert_eq!(refused.wanted(report([0, 0])), None);
        assert!(refused.wanted(up).is_some());
    }

    #[test]
    fn fn_changing_under_a_held_key_ends_the_press() {
        // FN let go before Z−: the table jog must not become a head jog.
        let mut hand = Hand::default();
        assert_eq!(hand.wanted(report([FN, 0])), None);
        assert_eq!(hand.wanted(report([FN, 0x0E])), Some(moved(TABLE, false, Pace::Slow)));
        assert_eq!(hand.wanted(report([0x0E, 0])), None);
        assert_eq!(hand.wanted(report([FN, 0x0E])), None, "nor back to the table");
        assert_eq!(hand.wanted(report([0, 0])), None);
        assert_eq!(hand.wanted(report([0x0E, 0])), Some(moved(HEAD, false, Pace::Slow)));

        // FN pressed during a head jog does not start the table.
        assert_eq!(hand.wanted(report([0x0E, FN])), None);
        assert_eq!(hand.wanted(report([FN, 0])), None);
        assert_eq!(hand.wanted(report([FN, 0x10])), Some(moved(TABLE, true, Pace::Slow)));
        assert_eq!(hand.wanted(report([0, 0])), None);

        // FN let go under Blow Air does not open the valve.
        assert_eq!(hand.wanted(report([FN, BLOW_AIR])), None);
        assert_eq!(hand.wanted(report([BLOW_AIR, 0])), None);
        assert_eq!(hand.wanted(report([0, 0])), None);
        assert_eq!(hand.wanted(report([BLOW_AIR, 0])).map(|jog| jog.axis), Some(AIR));

        // FN does not change X or Y, so it does not end those.
        let mut xy = Hand::default();
        assert!(xy.wanted(report([0x13, 0])).is_some());
        assert!(xy.wanted(report([0x13, FN])).is_some());
        assert!(xy.wanted(report([0x13, 0])).is_some());
    }

    #[test]
    fn stop_releases_a_held_jog_and_pause_does_not() {
        let stop = decode(&packet(0x10, [STOP, 0])).unwrap();
        let fn_stop = decode(&packet(0x10, [FN, STOP])).unwrap();
        let mut hand = Hand::default();
        let started = transition(&mut hand, Some(moved(0, true, Pace::Slow)), settings());
        let super::Effect::Start(_, Some(lease)) = &started[0] else { panic!("a held jog") };
        let sequence = lease.sequence;
        let pace = hand.pace;
        let ended = transition(&mut hand, jog_of(stop, pace), settings());
        let super::Effect::End(released) = &ended[0] else { panic!("STOP releases the jog lease") };
        assert_eq!((released.sequence, released.client.as_str()), (sequence, "handheld"));
        assert!(hand.active.is_none());
        assert!(
            transition(&mut hand, jog_of(stop, pace), settings()).is_empty(),
            "holding STOP does not release again"
        );

        let started = transition(&mut hand, Some(moved(HEAD, false, Pace::Fast)), settings());
        assert!(matches!(
            started.as_slice(),
            [super::Effect::Start(
                Motion::Head(OutputRequest::HeadJog { up: false, fast: true }),
                Some(_)
            )]
        ));
        let ended = transition(&mut hand, jog_of(fn_stop, Pace::Fast), settings());
        assert!(
            matches!(ended.as_slice(), [super::Effect::End(_)]),
            "FN+STOP releases the head jog"
        );

        // A direction still held in the other slot does not keep the lease.
        transition(&mut hand, Some(moved(1, true, Pace::Slow)), settings());
        let ended = transition(&mut hand, jog_of(report([STOP, 0x0F]), Pace::Slow), settings());
        assert!(matches!(ended.as_slice(), [super::Effect::End(_)]));

        let started = transition(&mut hand, Some(moved(0, true, Pace::Step)), settings());
        assert!(
            matches!(started.as_slice(), [super::Effect::Start(_, None)]),
            "a step has no lease"
        );
        assert!(
            transition(&mut hand, jog_of(stop, Pace::Step), settings()).is_empty(),
            "STOP has no step lease to release"
        );
        assert!(hand.active.is_none());

        transition(&mut hand, Some(moved(0, false, Pace::Slow)), settings());
        let before = hand.sequence;
        assert!(hand.pause(decode(&packet(0x10, [PAUSE, 0])).unwrap()));
        assert!(hand.active.is_some(), "Pause does not drop the jog");
        assert_eq!(hand.sequence, before, "Pause takes no lease");
    }
}
