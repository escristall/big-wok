//! Nobody was there to listen, so these measure instead.

use std::{
    f32::consts::TAU,
    sync::{Arc, Mutex},
};
use wok_content::Content;
use wok_perception::Perception;
use wok_sim::{Event, Phase, Sim, bot::*};
use wok_sound::*;

/// What comes out of the mixer with these levels and cues, after it has settled. One channel.
fn hear(levels: Levels, cues: Vec<Cue>, seconds: f32) -> Vec<f32> {
    let desk = Arc::new(Mutex::new(Desk {
        levels,
        ..Desk::default()
    }));
    let mut mixer = Mixer::new(Arc::new(Bank::new()), desk.clone());
    mixer.by_ref().take(RATE as usize / 2).for_each(drop);
    desk.lock().unwrap().cues = cues;
    let count = (seconds * RATE as f32) as usize * 2;
    mixer.take(count).step_by(2).collect()
}

fn loud(samples: &[f32]) -> f32 {
    let mean = samples.iter().map(|s| s * s).sum::<f32>() / samples.len() as f32;
    10.0 * mean.max(1e-12).log10()
}

fn peak(samples: &[f32]) -> f32 {
    samples.iter().fold(0.0, |m, s| m.max(s.abs()))
}

/// Loudness of a single frequency, in dB.
fn at(samples: &[f32], hz: f32) -> f32 {
    let (mut a, mut b) = (0.0f64, 0.0f64);
    for (i, s) in samples.iter().enumerate() {
        let angle = f64::from(TAU * hz) * i as f64 / f64::from(RATE);
        a += f64::from(*s) * angle.cos();
        b += f64::from(*s) * angle.sin();
    }
    let n = samples.len() as f64;
    (10.0 * ((a * a + b * b) / (n * n)).max(1e-18).log10()) as f32
}

/// How high a sound is on the whole: how often it crosses zero in a second.
fn height(samples: &[f32]) -> f32 {
    let crossed = samples.windows(2).filter(|w| w[0] * w[1] < 0.0).count();
    crossed as f32 * RATE as f32 / samples.len() as f32 / 2.0
}

fn cue(fx: Fx) -> Cue {
    Cue::Fx {
        fx,
        gain: 1.0,
        speed: 1.0,
        pan: 0.0,
        own: false,
    }
}

const RUSH: Levels = Levels {
    roar: 0.6,
    gas: 0.0,
    blaze: 0.0,
    sizzle: 0.9,
    dry: 0.6,
    spit: 0.0,
    ping: 0.0,
    hum: 1.0,
    drag: 0.0,
    breath: 0.0,
    murmur: 0.8,
    tv: 0.0,
    dull: 0.0,
    away: 0.0,
    stove: 0.1,
    hatch: -0.5,
};

#[test]
fn every_sound_is_there_and_ends_quietly() {
    let bank = Bank::new();
    let lines: Vec<_> = bank.spoken().collect();
    let fx = Fx::ALL
        .into_iter()
        .map(|f| (format!("{f:?}"), bank.fx(f).to_vec()));
    let speech = lines
        .iter()
        .map(|id| ((*id).to_owned(), bank.speech(id).to_vec()));
    for (name, samples) in fx.chain(speech) {
        let top = peak(&samples);
        assert!((0.05..=0.85).contains(&top), "{name}: peak {top}");
        let last = samples.last().copied().unwrap();
        assert!(last.abs() < 0.02, "{name} ends with a click: {last}");
        let mean = samples.iter().sum::<f32>() / samples.len() as f32;
        assert!(mean.abs() < 0.02, "{name} is off centre by {mean}");
        // The television is meant to go round and round.
        let long = if name == "Television" { 30 } else { 6 };
        assert!(
            samples.len() < RATE as usize * long,
            "{name} goes on for ever"
        );
    }
}

#[test]
fn every_line_has_a_clip() {
    let bank = Bank::new();
    for line in Content::bundled().all_phrases().filter(|p| p.spoken) {
        assert!(!bank.speech(&line.id).is_empty(), "{}", line.id);
    }
}

#[test]
fn everything_at_once_does_not_clip() {
    let all = Levels {
        roar: 1.0,
        gas: 1.0,
        blaze: 1.0,
        sizzle: 1.3,
        dry: 1.0,
        spit: 1.0,
        ping: 1.0,
        hum: 1.0,
        drag: 1.0,
        breath: 1.0,
        murmur: 1.0,
        ..Levels::default()
    };
    let cues = Fx::ALL.into_iter().map(cue).collect();
    let out = hear(all, cues, 2.0);
    assert!(peak(&out) <= 0.95, "{}", peak(&out));
    assert!(out.iter().all(|s| s.is_finite()));
}

#[test]
fn sizzling_tells_how_hot_and_how_done() {
    let wok = |sizzle, dry| {
        let levels = Levels {
            sizzle,
            dry,
            ..Levels::default()
        };
        hear(levels, vec![], 1.5)
    };
    assert!(loud(&wok(1.0, 0.2)) > loud(&wok(0.3, 0.2)) + 6.0);
    let (raw, done) = (height(&wok(0.8, 0.0)), height(&wok(0.8, 1.0)));
    assert!(done > raw * 1.4, "{raw:.0} Hz raw, {done:.0} Hz done");
}

#[test]
fn orders_are_heard_over_the_rush() {
    let quiet = hear(RUSH, vec![], 0.5);
    let bell = hear(RUSH, vec![cue(Fx::Bell)], 0.5);
    let above = at(&bell, 2097.0) - at(&quiet, 2097.0);
    assert!(above > 12.0, "the bell is only {above:.1} dB above the wok");
    let voice = hear(RUSH, vec![Cue::Say("say_egg_rice_2".into())], 1.0);
    let above = loud(&voice) - loud(&hear(RUSH, vec![], 1.0));
    assert!(above > 3.0, "the voice adds only {above:.1} dB");
}

#[test]
fn a_dead_burner_sounds_different() {
    let lit = hear(
        Levels {
            roar: 0.25,
            ..Levels::default()
        },
        vec![],
        1.0,
    );
    let gas = hear(
        Levels {
            gas: 0.4,
            ..Levels::default()
        },
        vec![],
        1.0,
    );
    assert!(height(&gas) > height(&lit) * 5.0);
    assert!(loud(&gas) > -60.0 && loud(&lit) > -50.0);
}

#[test]
fn craving_dulls_everything_but_the_cook() {
    let dull = Levels { dull: 1.0, ..RUSH };
    assert!(height(&hear(dull, vec![], 1.0)) < height(&hear(RUSH, vec![], 1.0)) * 0.5);
    let own = Cue::Fx {
        fx: Fx::Lit,
        gain: 1.0,
        speed: 1.0,
        pan: 0.0,
        own: true,
    };
    let only = Levels {
        dull: 1.0,
        ..Levels::default()
    };
    assert!(height(&hear(only, vec![own], 0.3)) > 1500.0);
}

/// Every event has its sound, and the wok falls silent while the food is in the air.
#[test]
fn a_day_is_scored() {
    let content = Arc::new(Content::bundled());
    let mut sim = Sim::new(content, 3);
    let mind = Perception::new(3);
    let mut bot = Bot::new(Skill::Good, 3);
    let mut score = Score::default();
    let (mut bells, mut came, mut silences) = (0, 0, 0);
    while sim.phase != Phase::Over {
        let intent = bot.think(&sim);
        let events = sim.step(&intent);
        let mut desk = Desk::default();
        score.step(&mut desk, &sim, &mind, &events);
        came += events
            .iter()
            .filter(|e| matches!(e, Event::TicketCame { .. }))
            .count();
        bells += desk
            .cues
            .iter()
            .filter(|c| matches!(c, Cue::Fx { fx: Fx::Bell, .. }))
            .count();
        if sim.wok.toss.is_some() {
            assert!(desk.levels.sizzle < 0.1);
            silences += 1;
        }
    }
    assert_eq!(bells, came);
    assert!(came >= 10 && silences > 100);
}

/// The television is in the room, but nobody has to shout over it, and it stops when it is off.
#[test]
fn the_television_can_be_heard_and_turned_off() {
    let on = hear(
        Levels {
            tv: 1.0,
            ..Levels::default()
        },
        Vec::new(),
        20.0,
    );
    assert!(peak(&on) < 0.3, "peak {}", peak(&on));
    let level = loud(&on);
    assert!((-45.0..-22.0).contains(&level), "{level} dB");
    let off = hear(Levels::default(), Vec::new(), 2.0);
    assert!(loud(&off) < -80.0);
}
