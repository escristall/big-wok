//! Keys become intentions here and nowhere else. Tracked hands would replace this file.
//!
//! Physical keys, so that the layout survives other keyboards. The map is in docs/controls.md.

use crate::{capture::Tempo, shift::Order};
use bevy::{
    input::mouse::AccumulatedMouseMotion,
    prelude::*,
    window::{CursorGrabMode, CursorOptions, PrimaryWindow},
};
use wok_sim::{Errand, Gaze, Intent, TICK, WokHand};

/// How far the head turns: sideways, down and up.
const TURN: f32 = 2.4;
const DOWN: f32 = -0.75;
const UP: f32 = 1.1;

const ERRANDS: [(KeyCode, Errand); 22] = [
    (KeyCode::Digit1, Errand::Ingredient(0)),
    (KeyCode::Digit2, Errand::Ingredient(1)),
    (KeyCode::Digit3, Errand::Ingredient(2)),
    (KeyCode::Digit4, Errand::Ingredient(3)),
    (KeyCode::Digit5, Errand::Ingredient(4)),
    (KeyCode::Digit6, Errand::Ingredient(5)),
    (KeyCode::Digit7, Errand::Ingredient(6)),
    (KeyCode::Digit8, Errand::Ingredient(7)),
    (KeyCode::KeyQ, Errand::Oil),
    (KeyCode::KeyW, Errand::Salt),
    (KeyCode::KeyE, Errand::Soy),
    (KeyCode::KeyA, Errand::TakeTicket),
    (KeyCode::KeyS, Errand::RaiseTicket),
    (KeyCode::KeyD, Errand::SpikeTicket),
    (KeyCode::KeyF, Errand::TakePlate),
    (KeyCode::KeyG, Errand::PassPlate),
    (KeyCode::KeyZ, Errand::TakeCigarette),
    (KeyCode::KeyX, Errand::ReturnCigarette),
    (KeyCode::KeyC, Errand::TapAsh),
    (KeyCode::KeyV, Errand::ThrowCigarette),
    (KeyCode::KeyB, Errand::NewCigarette),
    (KeyCode::KeyN, Errand::Light),
];

const PUSH: KeyCode = KeyCode::KeyI;
const PULL: KeyCode = KeyCode::KeyK;
const TOSS: KeyCode = KeyCode::KeyU;
const TILT: KeyCode = KeyCode::KeyJ;
const LIFT: KeyCode = KeyCode::KeyO;
const SWIRL: KeyCode = KeyCode::KeyL;
const MORE_GAS: KeyCode = KeyCode::KeyP;
const LESS_GAS: KeyCode = KeyCode::Semicolon;
const DRAG: KeyCode = KeyCode::Space;

/// What the keys amount to, kept from frame to frame.
#[derive(Resource, Default)]
pub struct Keys {
    pub gaze: Gaze,
    /// The mouse button went down since somebody last asked. Only the night before has a use for it:
    /// the hand does the obvious thing with whatever is being looked at.
    pub click: bool,
    /// Which left-hand key is down, and what it asks for.
    left: Option<(KeyCode, Errand)>,
    new_errand: bool,
    held: Held,
    /// Seconds for which the toss key has been down.
    winding: f32,
    flick: f32,
    dragging: f32,
    swirling: f32,
}

#[derive(Default, Clone, Copy)]
struct Held {
    push: bool,
    pull: bool,
    tilt: bool,
    lift: bool,
    swirl: bool,
    toss: bool,
    more: bool,
    less: bool,
    drag: bool,
}

impl Keys {
    /// Called once for each tick, because how long a key is held is what matters.
    pub fn intent(&mut self) -> Intent {
        let h = self.held;
        let mut reach = f32::from(h.push) - f32::from(h.pull);
        let mut lift = f32::from(h.lift);
        if h.toss {
            // Winding up: the wok dips toward the belly.
            self.winding += TICK;
            reach -= 0.25 * (self.winding * 3.0).min(1.0);
            lift += 0.08 * (self.winding * 3.0).min(1.0);
        } else if self.winding > 0.0 {
            // A tap barely moves it. About a third of a second is right. A second is too much.
            self.flick = 0.15 + 1.15 * (self.winding / 1.0).min(1.1);
            self.winding = 0.0;
        }
        self.dragging = if h.drag { self.dragging + TICK } else { 0.0 };
        self.swirling = if h.swirl { self.swirling + TICK } else { 0.0 };
        Intent {
            head: self.gaze,
            drag: if h.drag {
                (0.2 + self.dragging * 0.45).min(1.0)
            } else {
                0.0
            },
            wok: WokHand {
                reach,
                lift,
                tilt: f32::from(h.tilt),
                swirl: (self.swirling * 2.5).min(1.0),
                flick: std::mem::take(&mut self.flick),
            },
            knee: f32::from(h.more) - f32::from(h.less),
            left: std::mem::take(&mut self.new_errand)
                .then_some(self.left)
                .flatten()
                .map(|(_, e)| e),
            grip: self.left.is_some_and(|_| !self.new_errand),
        }
    }
}

pub fn plugin(app: &mut App) {
    app.init_resource::<Keys>()
        .add_systems(Update, (grab, read).chain().in_set(Order::Rules));
}

pub fn read(
    keyboard: Option<Res<ButtonInput<KeyCode>>>,
    mouse: Option<Res<AccumulatedMouseMotion>>,
    cursor: Option<Single<&CursorOptions, With<PrimaryWindow>>>,
    buttons: Option<Res<ButtonInput<MouseButton>>>,
    mut keys: ResMut<Keys>,
    mut held: Local<bool>,
    _: Res<Tempo>,
) {
    let (Some(keyboard), Some(mouse)) = (keyboard, mouse) else {
        return;
    };
    let grabbed = cursor.is_some_and(|c| c.grab_mode != CursorGrabMode::None);
    // The click that gives the mouse back to the game is not also meant for the hand.
    keys.click |= *held && buttons.is_some_and(|b| b.just_pressed(MouseButton::Left));
    *held = grabbed;
    if grabbed {
        let by = mouse.delta * 0.0022;
        keys.gaze.yaw = (keys.gaze.yaw + by.x).clamp(-TURN, TURN);
        keys.gaze.pitch = (keys.gaze.pitch - by.y).clamp(DOWN, UP);
    }
    let down = |k| keyboard.pressed(k);
    keys.held = Held {
        push: down(PUSH),
        pull: down(PULL),
        tilt: down(TILT),
        lift: down(LIFT),
        swirl: down(SWIRL),
        toss: down(TOSS),
        more: down(MORE_GAS),
        less: down(LESS_GAS),
        drag: down(DRAG),
    };
    if keyboard.just_released(TOSS) && keys.winding == 0.0 {
        // Pressed and let go within one frame.
        keys.winding = TICK;
    }
    if let Some(new) = ERRANDS.iter().find(|(k, _)| keyboard.just_pressed(*k)) {
        keys.left = Some(*new);
        keys.new_errand = true;
        info!("left hand: {:?}", new.1);
    } else if keys.left.is_some_and(|(k, _)| !down(k)) && !keys.new_errand {
        keys.left = None;
    }
}

/// The mouse belongs to the head until Escape.
fn grab(
    buttons: Option<Res<ButtonInput<MouseButton>>>,
    keyboard: Option<Res<ButtonInput<KeyCode>>>,
    cursor: Option<Single<&mut CursorOptions, With<PrimaryWindow>>>,
    mut started: Local<bool>,
    #[cfg(not(target_arch = "wasm32"))] mut exit: MessageWriter<AppExit>,
) {
    let (Some(buttons), Some(keyboard), Some(mut cursor)) = (buttons, keyboard, cursor) else {
        return;
    };
    if keyboard.just_pressed(KeyCode::Escape) {
        cursor.grab_mode = CursorGrabMode::None;
        cursor.visible = true;
        #[cfg(not(target_arch = "wasm32"))]
        exit.write(AppExit::Success);
        return;
    }
    if !*started || buttons.just_pressed(MouseButton::Left) {
        *started = true;
        cursor.grab_mode = CursorGrabMode::Locked;
        cursor.visible = false;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;
    use wok_content::{Content, Look};

    /// The books are the only way to learn the keys, so they have to be right.
    #[test]
    fn the_books_know_every_key() {
        let others = [
            (PUSH, "Push"),
            (PULL, "Pull"),
            (TOSS, "Toss"),
            (TILT, "Tilt"),
            (LIFT, "Lift"),
            (SWIRL, "Swirl"),
            (MORE_GAS, "MoreGas"),
            (LESS_GAS, "LessGas"),
            (DRAG, "Drag"),
        ];
        let cap = |key: KeyCode| match key {
            KeyCode::Space => " ".to_owned(),
            KeyCode::Semicolon => ";".to_owned(),
            other => {
                let name = format!("{other:?}");
                name.trim_start_matches("Key")
                    .trim_start_matches("Digit")
                    .to_owned()
            }
        };
        let real: BTreeMap<String, String> = others
            .into_iter()
            .map(|(k, does)| (cap(k), does.to_owned()))
            .chain(ERRANDS.iter().map(|(k, e)| (cap(*k), format!("{e:?}"))))
            .collect();
        let content = Content::bundled();
        let printed = |look: Look| -> Vec<(String, String)> {
            content.books[content.book(look)]
                .pages
                .iter()
                .flatten()
                .flat_map(|item| item.keys())
                .map(|(k, does)| (k.to_owned(), does.to_owned()))
                .collect()
        };
        let (cooking, paper) = (printed(Look::Cookbook), printed(Look::Newspaper));
        assert!(printed(Look::Primer).is_empty(), "the primer has no keys");
        assert_eq!(cooking.len() + paper.len(), real.len(), "each key once");
        let all: BTreeMap<_, _> = cooking.iter().chain(&paper).cloned().collect();
        assert_eq!(all, real);
        // The cookbook says nothing about smoking, and the paper nothing about cooking.
        let smoking =
            |does: &str| does.contains("Cigarette") || matches!(does, "Drag" | "Light" | "TapAsh");
        assert!(cooking.iter().all(|(_, does)| !smoking(does)));
        assert!(paper.iter().all(|(_, does)| smoking(does)));
    }
}
