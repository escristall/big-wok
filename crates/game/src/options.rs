use crate::shift::{Cook, Shift};
use bevy::prelude::*;
use std::sync::Arc;
use wok_content::Content;
use wok_perception::Break;
use wok_sim::{
    Event, Holding, Phase, Place, Tape,
    bot::{Bot, Skill},
};

const USAGE: &str = "\
usage: game [options]

  --scenario NAME     first_day, the only one
  --seed N            which run of luck (default 1)
  --cook WHO          keys (default), good, poor, masher, absent, cold or reckless
  --replay FILE       perform a recorded day
  --record FILE       write down what is done, when the game is closed
  --at MOMENT         begin at a moment. Implies --cook good unless told otherwise:
                        walk_in, lighting, work, ticket, taken, scoop, toss, pour, plated, passed,
                        cigarette, light_up, rush, flare, lighter, spiked, closing, till, payment,
                        t:SECONDS (of the working day). Or the night before, which is where
                        it begins without this: evening, read:BOOK:SPREAD, lights_out
  --after SECONDS     and then this much later
  --craving LEVEL     hold the craving at a level from 0 to 1
  --break NAME        scramble, backwards, wok_of_butts, brick_hatch, all_labels, she_smokes
                      or walk_in_again
  --look YAW,PITCH    turn the head, in degrees, right and up
  --screenshot FILE   write a picture and exit; needs no display
  --frames N          write N pictures, FILE_000.png and so on
  --every SECONDS     this far apart (default 0.04)
  --size WxH          size of the picture (default 1280x720)
  --shutter FILE      write the picture that the browser demo waits behind, and exit
  --debug             print the true state once a second. Not in release builds";

#[derive(Resource, Clone, Debug)]
pub struct Options {
    pub seed: u64,
    pub cook: Option<String>,
    pub replay: Option<String>,
    pub record: Option<String>,
    pub at: Option<String>,
    pub after: f32,
    pub craving: Option<f32>,
    pub broken: Option<Break>,
    pub look: Option<Vec2>,
    pub screenshot: Option<String>,
    pub frames: u32,
    pub every: f32,
    pub size: (u32, u32),
    pub debug: bool,
    pub shutter: Option<String>,
}

/// Seconds shown before the moment, so that smoke and limbs are where they should be.
const RUN_UP: f32 = 2.4;

impl Options {
    /// From the command line, or in a browser from the address (`?seed=7&at=rush`).
    pub fn read() -> Result<Self, String> {
        let mut o = Self {
            seed: 1,
            cook: None,
            replay: None,
            record: None,
            at: None,
            after: 0.0,
            craving: None,
            broken: None,
            look: None,
            screenshot: None,
            frames: 1,
            every: 0.04,
            size: (1280, 720),
            debug: false,
            shutter: None,
        };
        let mut args = arguments().into_iter();
        while let Some(name) = args.next() {
            if name == "--debug" && cfg!(debug_assertions) {
                o.debug = true;
                continue;
            }
            if name == "--help" {
                return Err(USAGE.into());
            }
            let Some(value) = args.next() else {
                return Err(format!(
                    "{name} needs a value, or is not an option\n\n{USAGE}"
                ));
            };
            fn number<T: std::str::FromStr>(name: &str, value: &str) -> Result<T, String> {
                value
                    .parse()
                    .map_err(|_| format!("{name}: {value} is not a number"))
            }
            match name.as_str() {
                "--scenario" if value == "first_day" => {}
                "--scenario" => return Err(format!("no scenario called {value}")),
                "--seed" => o.seed = number(&name, &value)?,
                "--cook" => o.cook = Some(value),
                "--replay" => o.replay = Some(value),
                "--record" => o.record = Some(value),
                "--at" => o.at = Some(value),
                "--after" => o.after = number(&name, &value)?,
                "--craving" => o.craving = Some(number(&name, &value)?),
                "--break" => {
                    o.broken =
                        Some(Break::named(&value).ok_or(format!("no break called {value}"))?);
                }
                "--look" => {
                    let (yaw, pitch) = value.split_once(',').ok_or("--look looks like -30,10")?;
                    let degrees = Vec2::new(number(&name, yaw)?, number(&name, pitch)?);
                    o.look = Some(degrees * std::f32::consts::PI / 180.0);
                }
                "--screenshot" => o.screenshot = Some(value),
                "--shutter" => o.shutter = Some(value),
                "--frames" => o.frames = number::<u32>(&name, &value)?.max(1),
                "--every" => o.every = number(&name, &value)?,
                "--size" => {
                    let (w, h) = value.split_once('x').ok_or("--size looks like 1280x720")?;
                    o.size = (number(&name, w)?, number(&name, h)?);
                }
                _ => return Err(format!("no option called {name}\n\n{USAGE}")),
            }
        }
        Ok(o)
    }

    /// Whether it begins the night before. A cook who was asked for goes straight to work.
    pub fn is_evening(&self) -> bool {
        match &self.at {
            None => self.replay.is_none() && matches!(self.cook.as_deref(), None | Some("keys")),
            Some(at) => at == "evening" || at == "lights_out" || self.reading().is_some(),
        }
    }

    /// `read:BOOK:SPREAD`
    pub fn reading(&self) -> Option<(&str, usize)> {
        let (book, spread) = self.at.as_deref()?.strip_prefix("read:")?.split_once(':')?;
        Some((book, spread.parse().ok()?))
    }

    /// How long the kitchen runs before the first picture.
    pub fn run_up(&self) -> f32 {
        // The very beginning has nothing before it.
        if self.at.is_none() {
            self.after
        } else if self.is_evening() {
            RUN_UP + self.after
        } else {
            RUN_UP
        }
    }

    fn cook(&self) -> Result<Cook, String> {
        if let Some(path) = &self.replay {
            let text = std::fs::read_to_string(path).map_err(|e| format!("{path}: {e}"))?;
            let tape: Tape = ron::from_str(&text).map_err(|e| format!("{path}: {e}"))?;
            return Ok(Cook::Tape(tape.player()));
        }
        let name = match (&self.cook, &self.at) {
            _ if self.is_evening() => "keys",
            (Some(name), _) => name.as_str(),
            (None, Some(_)) => "good",
            (None, None) => "keys",
        };
        if name == "keys" {
            return Ok(Cook::Keys);
        }
        let skill = Skill::named(name).ok_or(format!("nobody called {name} works here"))?;
        Ok(Cook::Bot(Box::new(Bot::new(skill, self.seed))))
    }

    /// The day, run forward to just before the moment asked for.
    pub fn begin(&self, content: Arc<Content>) -> Result<Shift, String> {
        let seed = match &self.replay {
            Some(path) => {
                let text = std::fs::read_to_string(path).map_err(|e| format!("{path}: {e}"))?;
                let tape: Tape = ron::from_str(&text).map_err(|e| format!("{path}: {e}"))?;
                tape.seed
            }
            None => self.seed,
        };
        let new = || -> Result<Shift, String> {
            let mut shift = Shift::new(content.clone(), seed, self.cook()?);
            shift.craving = self.craving;
            Ok(shift)
        };
        let mut shift = new()?;
        if let Some(moment) = self.at.as_ref().filter(|_| !self.is_evening()) {
            let mut ticks = 0u32;
            let mut state = 0.0;
            while !is_now(moment, &shift, &mut state)? {
                if shift.sim.phase == Phase::Over {
                    return Err(format!("{moment} never came"));
                }
                shift.fresh.clear();
                shift.tick(None);
                ticks += 1;
            }
            // Again, but not quite so far. The rest is shown.
            let more = ((self.after - RUN_UP) / wok_sim::TICK) as i64;
            shift = new()?;
            for _ in 0..(i64::from(ticks) + more).max(0) {
                shift.tick(None);
            }
            shift.fresh.clear();
        }
        if let Some(which) = self.broken {
            shift.mind.start(which, &shift.sim);
        }
        Ok(shift)
    }
}

fn is_now(moment: &str, shift: &Shift, state: &mut f32) -> Result<bool, String> {
    let sim = &shift.sim;
    let happened = |f: fn(&Event) -> bool| shift.fresh.iter().any(f);
    let working = sim.phase == Phase::Work;
    Ok(match moment {
        "walk_in" => sim.time() >= 3.5,
        "lighting" => sim.time() >= wok_sim::CATCHES + 0.12,
        "work" => working && sim.time() > 1.5,
        "ticket" => {
            working && sim.hand.to == Place::Face && sim.hand.travel >= 1.0 && {
                *state += wok_sim::TICK;
                *state > 0.5
            }
        }
        "taken" => happened(|e| matches!(e, Event::TookTicket { .. })),
        "scoop" => matches!(sim.hand.holding, Holding::Ingredient { .. }),
        // Food at the top of its flight.
        "toss" => sim
            .wok
            .toss
            .is_some_and(|t| t.time > t.length * 0.45 && sim.wok.food.amount() > 1.4),
        "pour" => sim.wok.tilt > 0.8 && sim.plate.as_ref().is_some_and(|p| p.amount() > 0.6),
        "plated" => {
            working
                && sim.wok.food.amount() == 0.0
                && sim.plate.as_ref().is_some_and(|p| p.amount() > 1.0)
        }
        "passed" => happened(|e| matches!(e, Event::Passed { .. })),
        "cigarette" => {
            sim.wok.food.amount() > 1.0
                && sim
                    .lips
                    .as_ref()
                    .is_some_and(|c| c.lit && c.ash > 0.05 && c.length > 0.4)
                && sim.hand.is_idle()
        }
        "light_up" => happened(|e| matches!(e, Event::CigaretteLit)),
        "rush" => working && sim.time() > 215.0 && sim.wok.food.amount() > 1.0,
        "flare" => sim.wok.flare.is_some_and(|t| t > 0.8),
        "lighter" => sim
            .worker
            .lighter
            .is_some_and(|t| t > wok_sim::LIGHTER_CATCHES - 0.4),
        "spiked" => happened(|e| matches!(e, Event::SpikedTicket { .. })),
        "closing" => sim.phase == Phase::Closing && sim.time() > 3.0,
        "till" => sim.phase == Phase::Closing && sim.time() > 8.5,
        "payment" => sim.phase == Phase::Closing && sim.time() > 17.0,
        other => match other.strip_prefix("t:").map(str::parse::<f32>) {
            Some(Ok(t)) => working && sim.time() >= t,
            _ => return Err(format!("no moment called {other}\n\n{USAGE}")),
        },
    })
}

#[cfg(not(target_arch = "wasm32"))]
fn arguments() -> Vec<String> {
    std::env::args().skip(1).collect()
}

#[cfg(target_arch = "wasm32")]
fn arguments() -> Vec<String> {
    let search = web_sys::window().and_then(|w| w.location().search().ok());
    let mut args = Vec::new();
    for pair in search
        .unwrap_or_default()
        .trim_start_matches('?')
        .split('&')
    {
        // Only what makes sense in a browser. Anything else a host adds is ignored.
        match pair.split_once('=') {
            Some((k @ ("seed" | "cook" | "at" | "after" | "craving" | "break"), v)) => {
                args.extend([format!("--{k}"), v.replace("%3A", ":")]);
            }
            _ => {}
        }
    }
    args
}
