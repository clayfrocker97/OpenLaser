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
//! `0x11` X−, `0x13` X+, `0x12` Y−, `0x0F` Y+. Other codes are recognized and
//! logged; they are not acted on until each one is tied to a machine action.

use crate::coordinator::Shared;
use crate::machine::JogRequest;
use openlaser_controller::lease::Lease;
use std::time::Duration;

/// Vendor and product of the receiver plugged into this machine.
const VENDOR: u16 = 0x10CE;
const PRODUCT: u16 = 0xEBA0;

/// How often a held jog renews its lease. The controller drops the move
/// after 350 ms without one.
const HEARTBEAT: Duration = Duration::from_millis(100);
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
    /// Begin a held jog under this press.
    Start(JogRequest, Lease),
    /// The jog button was released, or replaced by another direction.
    End(Lease),
}

/// The jog currently owned by the handset, if a direction is held.
#[derive(Default)]
struct Hand {
    sequence: u64,
    active: Option<Jog>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Jog {
    axis: usize,
    positive: bool,
    diagonal: Option<bool>,
}

impl Hand {
    fn lease(&self) -> Lease {
        Lease { client: "handheld".to_owned(), sequence: self.sequence }
    }
}

/// Press and release edges. A continued hold produces nothing; the driver
/// renews the lease on its own timer.
fn transition(hand: &mut Hand, wanted: Option<Jog>) -> Vec<Effect> {
    match (hand.active, wanted) {
        (Some(current), Some(next)) if current == next => Vec::new(),
        (Some(_), Some(next)) => {
            let end = hand.lease();
            hand.sequence += 1;
            hand.active = Some(next);
            vec![Effect::End(end), Effect::Start(request(next), hand.lease())]
        }
        (None, Some(next)) => {
            hand.sequence += 1;
            hand.active = Some(next);
            vec![Effect::Start(request(next), hand.lease())]
        }
        (Some(_), None) => {
            let end = hand.lease();
            hand.active = None;
            vec![Effect::End(end)]
        }
        (None, None) => Vec::new(),
    }
}

fn request(jog: Jog) -> JogRequest {
    JogRequest {
        axis: jog.axis,
        positive: jog.positive,
        step_mm: None,
        fast: false,
        diagonal: jog.diagonal,
    }
}

/// The held direction, or nothing when the pad is released or the two
/// directions of one axis contradict.
fn jog_of(report: Report) -> Option<Jog> {
    let mut x = None;
    let mut y = None;
    for key in report.keys {
        match key {
            0x11 => assign(&mut x, false),
            0x13 => assign(&mut x, true),
            0x12 => assign(&mut y, false),
            0x0F => assign(&mut y, true),
            _ => {}
        }
    }
    match (x, y) {
        (Some(positive), None) => Some(Jog { axis: 0, positive, diagonal: None }),
        (None, Some(positive)) => Some(Jog { axis: 1, positive, diagonal: None }),
        (Some(positive), Some(other)) => Some(Jog { axis: 0, positive, diagonal: Some(other) }),
        (None, None) => None,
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
/// Byte 5 is byte 1 minus key 1, wrapping. That is what this receiver sends,
/// and it is `PHBX.dll`'s first check when the stamp mixed with the key is
/// byte 1 itself: `(key1 + !byte1) ^ 0xFF`. The UTC day the host writes is
/// not in these reports. `0xFF` in a key slot is discarded, matching the DLL,
/// which treats it as no key.
pub(crate) fn decode(packet: &[u8]) -> Option<Report> {
    if packet.len() < 6 || packet[0] != 0x04 {
        return None;
    }
    let packet = &packet[..6];
    if packet[1].wrapping_sub(packet[2]) != packet[5] {
        return None;
    }
    Some(Report { keys: [live(packet[2]), live(packet[3])] })
}

fn live(key: u8) -> u8 {
    if key == 0xFF { 0 } else { key }
}

/// Watches the receiver until the server closes.
pub(crate) fn start(shared: Shared) {
    tokio::spawn(async move {
        drive(shared).await;
    });
}

async fn drive(shared: Shared) {
    #[cfg(windows)]
    {
        windows::run(shared).await;
    }
    #[cfg(not(windows))]
    {
        let _ = shared;
    }
}

#[cfg(windows)]
mod windows {
    use super::{
        CLOCK, HEARTBEAT, Hand, PRODUCT, Report, VENDOR, clock_report, decode, transition,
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
        publish(shared, shown, "Wireless remote connected".to_owned()).await;
        let _stop_reader = StopReader(Arc::clone(&stop));
        let mut hand = Hand::default();
        let mut last_beat = Instant::now();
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
                        if report.keys != [0, 0] {
                            tracing::debug!(?report.keys, "wireless remote keys");
                        }
                        apply(shared, &mut hand, report).await;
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
            if hand.active.is_some() && last_beat.elapsed() >= HEARTBEAT {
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
        let wanted = super::jog_of(report);
        for effect in transition(hand, wanted) {
            match effect {
                super::Effect::Start(request, lease) => {
                    if let Err(error) =
                        crate::machine::jog(shared, request, Some(lease.clone())).await
                    {
                        // The run panel already says why a jog is refused.
                        tracing::info!(%error, "wireless remote");
                        hand.active = None;
                        let _ = crate::machine::release(shared, lease).await;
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
mod tests {
    use super::{Hand, Jog, Report, clock_report, decode, jog_of, transition};

    fn report(keys: [u8; 2]) -> Report {
        Report { keys }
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
        assert_eq!(jog_of(decode(&[4, 16, 0x13, 0, 0, 253]).unwrap()).unwrap().axis, 0);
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
        assert_eq!(jog_of(report([0, 0])), None);
    }

    #[test]
    fn directions_follow_the_handset_codes() {
        assert_eq!(
            jog_of(report([0x13, 0])),
            Some(Jog { axis: 0, positive: true, diagonal: None })
        );
        assert_eq!(
            jog_of(report([0, 0x11])),
            Some(Jog { axis: 0, positive: false, diagonal: None })
        );
        assert_eq!(
            jog_of(report([0x0F, 0])),
            Some(Jog { axis: 1, positive: true, diagonal: None })
        );
        assert_eq!(
            jog_of(report([0x12, 0])),
            Some(Jog { axis: 1, positive: false, diagonal: None })
        );
        assert_eq!(
            jog_of(report([0x13, 0x0F])),
            Some(Jog { axis: 0, positive: true, diagonal: Some(true) })
        );
        assert_eq!(jog_of(report([0x11, 0x13])), None);
    }

    #[test]
    fn holding_renews_nothing_until_the_direction_changes() {
        let mut hand = Hand::default();
        let right = Some(Jog { axis: 0, positive: true, diagonal: None });
        let started = transition(&mut hand, right);
        assert!(matches!(started.as_slice(), [super::Effect::Start(_, _)]));
        assert!(transition(&mut hand, right).is_empty());
        let ended = transition(&mut hand, None);
        assert!(matches!(ended.as_slice(), [super::Effect::End(_)]));
        assert!(hand.active.is_none());
    }

    #[test]
    fn changing_direction_releases_the_old_press_first() {
        let mut hand = Hand::default();
        transition(&mut hand, Some(Jog { axis: 0, positive: true, diagonal: None }));
        let effects = transition(&mut hand, Some(Jog { axis: 1, positive: false, diagonal: None }));
        assert!(matches!(effects.as_slice(), [super::Effect::End(_), super::Effect::Start(_, _)]));
        let super::Effect::End(released) = &effects[0] else { panic!("release first") };
        let super::Effect::Start(_, started) = &effects[1] else { panic!("then start") };
        assert!(started.sequence > released.sequence);
    }

    #[test]
    fn the_clock_packet_carries_the_day_after_the_vendor_prefix() {
        assert_eq!(clock_report(9), [0x06, 0xFE, 0xFD, 9, 0, 0, 0, 0]);
    }
}
