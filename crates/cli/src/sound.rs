//! Writes down what a day sounds like, and measures it, since whoever builds this may have no
//! ears.

use crate::{number, option};
use std::sync::{Arc, Mutex};
use wok_content::Content;
use wok_perception::Perception;
use wok_sim::{Phase, Sim, TICK, bot::*};
use wok_sound::{Bank, Desk, Mixer, RATE, Score};

pub fn write(content: &Arc<Content>, skill: Skill, args: &[String]) -> Result<(), String> {
    let file = args
        .iter()
        .find(|a| a.ends_with(".wav"))
        .ok_or("write to which FILE.wav?")?;
    let seed = number(args, "--seed", 1)?;
    let craving = option(args, "--craving")
        .map(|c| {
            c.parse::<f32>()
                .map_err(|_| "--craving is from 0 to 1".to_owned())
        })
        .transpose()?;
    let from = number(args, "--from", 0)? as f32;
    let to = number(args, "--to", 10_000)? as f32;

    let desk = Arc::new(Mutex::new(Desk::default()));
    let mut mixer = Mixer::new(Arc::new(Bank::new()), desk.clone());
    let mut score = Score::default();
    let mut sim = Sim::new(content.clone(), seed);
    let mut mind = Perception::new(seed);
    let mut bot = Bot::new(skill, seed);
    let mut out: Vec<f32> = Vec::new();
    let (mut now, mut held) = (0.0, 1.0f32);
    println!("  second   loudness   peak   (dB below full, each ten seconds)");
    while sim.phase != Phase::Over && now < to {
        if let Some(craving) = craving {
            sim.set_craving(craving);
        }
        let intent = bot.think(&sim);
        let events = sim.step(&intent);
        mind.step(&sim);
        now += TICK;
        if now < from {
            continue;
        }
        score.step(&mut desk.lock().expect("one thread"), &sim, &mind, &events);
        out.extend(mixer.by_ref().take((RATE as f32 * TICK) as usize * 2));
        held = held.min(mixer.held());
        let ten = RATE as usize * 20;
        if out.len() % ten < (RATE as f32 * TICK) as usize * 2 && out.len() >= ten {
            let (loud, peak) = measure(&out[out.len() - ten..]);
            println!("  {now:6.0}   {loud:8.1}   {peak:4.1}");
        }
    }
    let (loud, peak) = measure(&out);
    let full = out.iter().filter(|s| s.abs() >= 0.999).count();
    println!(
        "all of it: {loud:.1} dB, peak {peak:.1} dB, {full} samples at the limit, \
         turned down by at most {:.1} dB",
        20.0 * held.log10()
    );
    std::fs::write(file, wav(&out)).map_err(|e| format!("{file}: {e}"))?;
    println!("wrote {file}");
    Ok(())
}

fn measure(samples: &[f32]) -> (f32, f32) {
    let mean = samples.iter().map(|s| s * s).sum::<f32>() / samples.len().max(1) as f32;
    let peak = samples.iter().fold(0.0f32, |m, s| m.max(s.abs()));
    (
        10.0 * mean.max(1e-12).log10(),
        20.0 * peak.max(1e-6).log10(),
    )
}

/// Two channels of 16 bits.
fn wav(samples: &[f32]) -> Vec<u8> {
    let bytes = samples.len() as u32 * 2;
    let mut out = Vec::with_capacity(44 + bytes as usize);
    out.extend(b"RIFF");
    out.extend((36 + bytes).to_le_bytes());
    out.extend(b"WAVEfmt ");
    out.extend(16u32.to_le_bytes());
    out.extend(1u16.to_le_bytes());
    out.extend(2u16.to_le_bytes());
    out.extend(RATE.to_le_bytes());
    out.extend((RATE * 4).to_le_bytes());
    out.extend(4u16.to_le_bytes());
    out.extend(16u16.to_le_bytes());
    out.extend(b"data");
    out.extend(bytes.to_le_bytes());
    for s in samples {
        out.extend(((s.clamp(-1.0, 1.0) * 32767.0) as i16).to_le_bytes());
    }
    out
}
