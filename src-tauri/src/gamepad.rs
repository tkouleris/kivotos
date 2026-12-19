//! Controller input. A background thread reads every connected gamepad
//! with gilrs and emits `gamepad` events (an [`Action`]) to the UI.
//!
//! Input is ignored while a game is running or while the Kivotos window
//! isn't focused, so the controller never acts on Kivotos behind your back.

use crate::commands::launcher::Running;
use gilrs::{Axis, Button, EventType, Gilrs};
use serde::Serialize;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};
use tauri::{AppHandle, Emitter, Manager, State};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Action {
    Up,
    Down,
    Left,
    Right,
    Play,
    Back,
    Manual,
    PrevGroup,
    NextGroup,
}

/// Number of connected controllers, for the UI hint.
#[derive(Default)]
pub struct Connected(AtomicUsize);

#[tauri::command]
pub fn gamepad_count(connected: State<Connected>) -> usize {
    connected.0.load(Ordering::Relaxed)
}

/// A, B, Y and the bumpers. Directions are read from the pad's state instead.
fn button_action(button: Button) -> Option<Action> {
    Some(match button {
        Button::South => Action::Play,
        Button::East => Action::Back,
        Button::North => Action::Manual,
        Button::LeftTrigger => Action::PrevGroup,
        Button::RightTrigger => Action::NextGroup,
        _ => return None,
    })
}

const STICK_THRESHOLD: f32 = 0.5;

/// The direction pushed on the D-pad or left stick, if any.
/// `x` and `y` are in -1.0..=1.0 with up positive.
pub fn direction(dpad: [bool; 4], x: f32, y: f32) -> Option<Action> {
    let [up, down, left, right] = dpad;
    if up {
        return Some(Action::Up);
    }
    if down {
        return Some(Action::Down);
    }
    if left {
        return Some(Action::Left);
    }
    if right {
        return Some(Action::Right);
    }
    if x.abs().max(y.abs()) < STICK_THRESHOLD {
        None
    } else if y.abs() >= x.abs() {
        Some(if y > 0.0 { Action::Up } else { Action::Down })
    } else {
        Some(if x > 0.0 { Action::Right } else { Action::Left })
    }
}

const REPEAT_DELAY: Duration = Duration::from_millis(380);
const REPEAT_RATE: Duration = Duration::from_millis(110);
const IDLE_WAIT: Duration = Duration::from_millis(250);

/// Turns a held direction into one action, then repeats after a delay,
/// like a held key.
#[derive(Default)]
pub struct Repeater {
    held: Option<(Action, Instant)>,
}

impl Repeater {
    /// Call with the current direction; returns an action to emit, if any.
    pub fn update(&mut self, dir: Option<Action>, now: Instant) -> Option<Action> {
        match (dir, self.held) {
            (None, _) => {
                self.held = None;
                None
            }
            (Some(d), Some((h, next))) if d == h => {
                if now >= next {
                    self.held = Some((d, now + REPEAT_RATE));
                    Some(d)
                } else {
                    None
                }
            }
            (Some(d), _) => {
                self.held = Some((d, now + REPEAT_DELAY));
                Some(d)
            }
        }
    }

    /// Treat `dir` as already handled, so a direction held while input was
    /// ignored doesn't fire the moment it's allowed again.
    pub fn swallow(&mut self, dir: Option<Action>, now: Instant) {
        self.held = dir.map(|d| (d, now + Duration::from_secs(3600)));
    }

    /// How long the input loop may sleep.
    pub fn wait(&self, now: Instant) -> Duration {
        match self.held {
            Some((_, next)) => next.saturating_duration_since(now).min(IDLE_WAIT),
            None => IDLE_WAIT,
        }
    }
}

fn current_direction(gilrs: &Gilrs) -> Option<Action> {
    gilrs.gamepads().find_map(|(_, pad)| {
        let hat_x = pad.value(Axis::DPadX);
        let hat_y = pad.value(Axis::DPadY);
        let dpad = [
            pad.is_pressed(Button::DPadUp) || hat_y > 0.5,
            pad.is_pressed(Button::DPadDown) || hat_y < -0.5,
            pad.is_pressed(Button::DPadLeft) || hat_x < -0.5,
            pad.is_pressed(Button::DPadRight) || hat_x > 0.5,
        ];
        direction(dpad, pad.value(Axis::LeftStickX), pad.value(Axis::LeftStickY))
    })
}

/// Kivotos is focused and no game is running.
fn accepting_input(app: &AppHandle) -> bool {
    if app.state::<Running>().is_running() {
        return false;
    }
    app.get_webview_window("main")
        .and_then(|w| w.is_focused().ok())
        .unwrap_or(false)
}

/// Starts the input thread. Without controller support (no udev access,
/// for example) it logs the reason and Kivotos works as before.
pub fn spawn(app: AppHandle) {
    std::thread::spawn(move || {
        let mut gilrs = match Gilrs::new() {
            Ok(g) => g,
            Err(e) => {
                eprintln!("kivotos: controller support disabled: {e}");
                return;
            }
        };
        let connected = |gilrs: &Gilrs| gilrs.gamepads().count();
        app.state::<Connected>().0.store(connected(&gilrs), Ordering::Relaxed);

        let mut repeater = Repeater::default();
        loop {
            let event = gilrs.next_event_blocking(Some(repeater.wait(Instant::now())));
            let now = Instant::now();
            let accepting = accepting_input(&app);

            if let Some(ev) = event {
                match ev.event {
                    EventType::Connected | EventType::Disconnected => {
                        let n = connected(&gilrs);
                        app.state::<Connected>().0.store(n, Ordering::Relaxed);
                        let _ = app.emit("gamepad-count", n);
                    }
                    EventType::ButtonPressed(button, _) if accepting => {
                        if let Some(action) = button_action(button) {
                            let _ = app.emit("gamepad", action);
                        }
                    }
                    _ => {}
                }
            }

            let dir = current_direction(&gilrs);
            if !accepting {
                repeater.swallow(dir, now);
            } else if let Some(action) = repeater.update(dir, now) {
                let _ = app.emit("gamepad", action);
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    const NONE: [bool; 4] = [false; 4];

    #[test]
    fn direction_from_dpad_and_stick() {
        assert_eq!(direction([true, false, false, false], 0.0, 0.0), Some(Action::Up));
        assert_eq!(direction([false, false, false, true], 0.0, 0.0), Some(Action::Right));
        assert_eq!(direction(NONE, 0.3, -0.2), None, "dead zone");
        assert_eq!(direction(NONE, 0.1, -0.9), Some(Action::Down));
        assert_eq!(direction(NONE, -0.8, 0.6), Some(Action::Left));
    }

    #[test]
    fn repeats_after_delay() {
        let t0 = Instant::now();
        let mut r = Repeater::default();
        assert_eq!(r.update(Some(Action::Down), t0), Some(Action::Down));
        assert_eq!(r.update(Some(Action::Down), t0 + Duration::from_millis(100)), None);
        let t1 = t0 + REPEAT_DELAY;
        assert_eq!(r.update(Some(Action::Down), t1), Some(Action::Down));
        assert_eq!(r.update(Some(Action::Down), t1 + Duration::from_millis(50)), None);
        assert_eq!(r.update(Some(Action::Down), t1 + REPEAT_RATE), Some(Action::Down));
    }

    #[test]
    fn change_or_release_resets() {
        let t0 = Instant::now();
        let mut r = Repeater::default();
        r.update(Some(Action::Down), t0);
        assert_eq!(r.update(Some(Action::Left), t0), Some(Action::Left));
        assert_eq!(r.update(None, t0), None);
        assert_eq!(r.update(Some(Action::Left), t0), Some(Action::Left));
    }

    #[test]
    fn swallowed_direction_does_not_fire() {
        let t0 = Instant::now();
        let mut r = Repeater::default();
        r.swallow(Some(Action::Up), t0);
        assert_eq!(r.update(Some(Action::Up), t0 + Duration::from_secs(1)), None);
        assert_eq!(r.update(None, t0), None);
        assert_eq!(r.update(Some(Action::Up), t0), Some(Action::Up));
    }
}
