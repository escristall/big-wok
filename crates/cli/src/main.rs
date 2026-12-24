//! The kitchen without graphics: checks content, plays whole days, and writes documents.

mod review;
mod sound;

use std::{collections::BTreeSet, path::Path, process::ExitCode, sync::Arc, time::Instant};
use wok_content::Content;
use wok_perception::Perception;
use wok_sim::{Event, Intent, Phase, Sim, TICK, bot::*};

const USAGE: &str = "\
usage: cli COMMAND

  validate                    check everything in content/
  day [--cook WHO] [--seed N] [--quiet]
                              play a day and say what happens
                              WHO: good (default), poor, masher, absent, cold, reckless
  replay FILE                 play intents recorded by the game
  random [--count N]          many days with random input: looks for panics and stuck states
  pay [--count N]             what each kind of cook earns
  sound [--cook WHO] [--seed N] [--craving LEVEL] [--from S] [--to S] FILE.wav
                              write down what a day sounds like, and measure it
  review                      write docs/chinese-review.md
  characters                  print every character the game uses, for scripts/fonts.sh
  spoken                      print the id and text of everything said aloud";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match run(&args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            ExitCode::FAILURE
        }
    }
}

fn option<'a>(args: &'a [String], name: &str) -> Option<&'a str> {
    let at = args.iter().position(|a| a == name)?;
    args.get(at + 1).map(String::as_str)
}

fn number(args: &[String], name: &str, otherwise: u64) -> Result<u64, String> {
    option(args, name).map_or(Ok(otherwise), |v| {
        v.parse()
            .map_err(|_| format!("{name}: {v} is not a number"))
    })
}

fn cook(args: &[String]) -> Result<Skill, String> {
    let name = option(args, "--cook").unwrap_or("good");
    Skill::named(name).ok_or(format!("nobody called {name} works here"))
}

fn run(args: &[String]) -> Result<(), String> {
    let dir = Path::new("content");
    let content = if dir.is_dir() {
        Content::from_dir(dir)?
    } else {
        Content::bundled()
    };
    let content = Arc::new(content);
    match args.first().map(String::as_str) {
        Some("validate") => {
            println!(
                "{} strings, {} dishes, {} tickets: no problems",
                content.order.len(),
                content.dishes.len(),
                content.day.tickets.len()
            );
            Ok(())
        }
        Some("day") => {
            let skill = cook(args)?;
            let seed = number(args, "--seed", 1)?;
            let mut bot = Bot::new(skill, seed);
            let quiet = args.iter().any(|a| a == "--quiet");
            tell(Sim::new(content, seed), quiet, |sim| bot.think(sim));
            Ok(())
        }
        Some("replay") => {
            let file = args.get(1).ok_or("replay which file?")?;
            let text = std::fs::read_to_string(file).map_err(|e| format!("{file}: {e}"))?;
            let tape: wok_sim::Tape = ron::from_str(&text).map_err(|e| format!("{file}: {e}"))?;
            let mut player = tape.player();
            tell(Sim::new(content, tape.seed), false, |sim| player.think(sim));
            Ok(())
        }
        Some("random") => random(&content, number(args, "--count", 1000)?),
        Some("pay") => {
            let count = number(args, "--count", 200)?;
            for skill in [Skill::Good, Skill::Poor, Skill::Masher, Skill::Absent] {
                let mut pay: Vec<u32> = (0..count)
                    .map(|seed| {
                        let mut sim = Sim::new(content.clone(), seed);
                        run_until(&mut sim, &mut Bot::new(skill, seed), |_, _| false);
                        sim.payslip.map_or(0, |p| p.total)
                    })
                    .collect();
                pay.sort_unstable();
                let at = |share: f32| pay[((pay.len() - 1) as f32 * share) as usize] as f32 / 10.0;
                println!(
                    "{:<8} lowest {:>5.1}   middle {:>5.1}   highest {:>5.1} yuan",
                    format!("{skill:?}"),
                    at(0.0),
                    at(0.5),
                    at(1.0)
                );
            }
            Ok(())
        }
        Some("sound") => sound::write(&content, cook(args)?, args),
        Some("review") => {
            let path = "docs/chinese-review.md";
            std::fs::write(path, review::write(&content)).map_err(|e| format!("{path}: {e}"))?;
            println!("wrote {path}");
            Ok(())
        }
        Some("characters") => {
            let used: BTreeSet<char> = content.all_phrases().flat_map(|p| p.text.chars()).collect();
            println!("{}", used.into_iter().collect::<String>());
            Ok(())
        }
        Some("spoken") => {
            for p in content.all_phrases().filter(|p| p.spoken) {
                println!("{}\t{}", p.id, p.text);
            }
            Ok(())
        }
        _ => Err(USAGE.into()),
    }
}

fn tell(mut sim: Sim, quiet: bool, mut think: impl FnMut(&Sim) -> Intent) {
    while sim.phase != Phase::Over {
        let intent = think(&sim);
        for e in sim.step(&intent) {
            let small = matches!(
                e,
                Event::Tossed { .. } | Event::Landed { .. } | Event::Tapped
            );
            if !quiet && !small {
                println!("{:?} {:7.2}  {e:?}", sim.phase, sim.time());
            }
        }
    }
    println!();
    for t in &sim.tickets {
        let dish = &sim.content().dishes[t.dish];
        let served: Vec<String> = t
            .served
            .iter()
            .map(|s| format!("{:?} {:.2} after {:.0} s", s.verdict, s.quality, s.waited))
            .collect();
        println!(
            "table {} at {:3.0} s: {} x{} {:?}: {}",
            t.table,
            t.came,
            dish.id,
            t.plates,
            t.note,
            if served.is_empty() {
                "never served".into()
            } else {
                served.join(", ")
            }
        );
    }
    println!("{:?}\n{:?}", sim.mishaps, sim.payslip);
}

/// Nobody can get stuck: whatever is pressed, the day ends on time, and is paid.
fn random(content: &Arc<Content>, count: u64) -> Result<(), String> {
    let started = Instant::now();
    let threads = std::thread::available_parallelism().map_or(1, |n| n.get()) as u64;
    let longest = (content.day.seconds + 60.0) / TICK;
    let results: Vec<Result<(u64, u64), String>> = std::thread::scope(|scope| {
        let each = (0..threads).map(|thread| {
            scope.spawn(move || {
                let (mut events, mut fires) = (0, 0);
                for seed in (thread..count).step_by(threads as usize) {
                    let mut sim = Sim::new(content.clone(), seed);
                    let mut mind = Perception::new(seed);
                    let mut bot = Bot::new(Skill::Masher, seed);
                    let (mut ticks, mut cold) = (0.0, 0.0f32);
                    while sim.phase != Phase::Over {
                        let intent = bot.think(&sim);
                        events += sim.step(&intent).len() as u64;
                        mind.step(&sim);
                        ticks += 1.0;
                        if ticks > longest {
                            return Err(format!("seed {seed}: the day does not end"));
                        }
                        cold = if sim.burner.lit || sim.phase != Phase::Work {
                            0.0
                        } else {
                            cold + TICK
                        };
                        // A cigarette may burn for two minutes first, and then she has to walk.
                        if cold > 170.0 {
                            return Err(format!("seed {seed}: nobody relights the burner"));
                        }
                        let f = &sim.wok.food;
                        let sums = [f.amount(), sim.wok.heat, sim.craving, f.ash, f.scorch()];
                        if sums.iter().any(|v| !v.is_finite() || *v < 0.0) {
                            return Err(format!("seed {seed}: impossible numbers {sums:?}"));
                        }
                    }
                    let pay = sim.payslip.as_ref().map_or(0, |p| p.total);
                    if pay < content.day.pay.least {
                        return Err(format!("seed {seed}: paid only {pay}"));
                    }
                    fires += u64::from(sim.mishaps.lighter);
                }
                Ok((events, fires))
            })
        });
        let each: Vec<_> = each.collect();
        each.into_iter()
            .map(|t| t.join().unwrap_or_else(|_| Err("panicked".into())))
            .collect()
    });
    let (mut events, mut fires) = (0, 0);
    for r in results {
        let (e, f) = r?;
        events += e;
        fires += f;
    }
    println!(
        "{count} days with random input: {events} events, {fires} visits with a lighter, \
         nobody stuck, everybody paid, in {:.1?}",
        started.elapsed()
    );
    Ok(())
}
