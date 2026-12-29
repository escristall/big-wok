//! Plays what the score asks for. How it sounds is in `wok-sound`.

use crate::options::Options;
use bevy::{
    audio::{AddAudioSource, ChannelCount, Decodable, SampleRate, Source},
    prelude::*,
};
use std::{
    sync::{Arc, Mutex},
    time::Duration,
};
use wok_perception::Perception;
use wok_sim::{Event, Sim};
use wok_sound::{Bank, Cue, Desk, Fx, Levels, Mixer, RATE, Score};

/// What the mixer is told. Not there when nobody is listening.
#[derive(Resource, Default)]
pub struct Ears {
    score: Score,
    desk: Arc<Mutex<Desk>>,
}

impl Ears {
    pub fn step(&mut self, sim: &Sim, mind: &Perception, events: &[Event]) {
        if let Ok(mut desk) = self.desk.lock() {
            // Without a sound card, or before the browser allows sound, nobody clears the desk.
            if desk.cues.len() > 60 {
                desk.cues.clear();
            }
            self.score.step(&mut desk, sim, mind, events);
        }
    }

    /// The night before, when nothing is cooking.
    pub fn evening(&mut self, tv: f32, sounds: &[(Fx, f32)]) {
        let Ok(mut desk) = self.desk.lock() else {
            return;
        };
        desk.levels = Levels {
            tv,
            ..Levels::default()
        };
        desk.cues.extend(sounds.iter().map(|&(fx, gain)| Cue::Fx {
            fx,
            gain,
            speed: 1.0,
            pan: -0.2,
            own: false,
        }));
    }
}

#[derive(Asset, TypePath)]
struct Kitchen {
    bank: Arc<Bank>,
    desk: Arc<Mutex<Desk>>,
}

struct Air(Mixer);

impl Iterator for Air {
    type Item = f32;

    fn next(&mut self) -> Option<f32> {
        self.0.next()
    }
}

impl Source for Air {
    fn current_span_len(&self) -> Option<usize> {
        None
    }

    fn channels(&self) -> ChannelCount {
        ChannelCount::new(2).expect("two is not zero")
    }

    fn sample_rate(&self) -> SampleRate {
        SampleRate::new(RATE).expect("not zero either")
    }

    fn total_duration(&self) -> Option<Duration> {
        None
    }
}

impl Decodable for Kitchen {
    type Decoder = Air;

    fn decoder(&self) -> Air {
        Air(Mixer::new(self.bank.clone(), self.desk.clone()))
    }
}

pub fn plugin(app: &mut App) {
    if app.world().resource::<Options>().screenshot.is_some() {
        return;
    }
    app.add_audio_source::<Kitchen>()
        .init_resource::<Ears>()
        .add_systems(Startup, listen);
}

fn listen(ears: Res<Ears>, mut kitchens: ResMut<Assets<Kitchen>>, mut commands: Commands) {
    let kitchen = kitchens.add(Kitchen {
        bank: Arc::new(Bank::new()),
        desk: ears.desk.clone(),
    });
    commands.spawn(AudioPlayer(kitchen));
}
