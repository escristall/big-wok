//! The working day as the rest of the game sees it: the sim, what the cook makes of it, and
//! everything that happened since the last frame.

#[cfg(any(debug_assertions, not(target_arch = "wasm32")))]
use crate::options::Options;
use crate::{capture::Tempo, evening::Evening, input::Keys, sound::Ears};
use bevy::prelude::*;
use std::sync::Arc;
use wok_content::Content;
use wok_perception::{Perception, Senses};
use wok_sim::{Event, Intent, Phase, Player, Sim, TICK, Tape, bot::Bot};

/// Who is holding the wok.
pub enum Cook {
    Keys,
    Bot(Box<Bot>),
    Tape(Player),
}

#[derive(Resource)]
pub struct Shift {
    pub sim: Sim,
    pub mind: Perception,
    pub senses: Senses,
    pub cook: Cook,
    pub intent: Intent,
    /// What happened since the last frame.
    pub fresh: Vec<Event>,
    /// Counts up with every new day, for whoever has to start afresh.
    pub day: u32,
    /// Seconds since the program started, as the kitchen counts them.
    pub seconds: f32,
    /// Seconds that passed in this frame.
    pub delta: f32,
    /// Seconds since the burner last caught.
    pub caught: f32,
    pub tape: Tape,
    /// A craving that does not go away, for pictures.
    pub craving: Option<f32>,
    ticks: u32,
    owed: f32,
}

#[derive(SystemSet, Clone, Debug, PartialEq, Eq, Hash)]
pub enum Order {
    /// Input is read and the sim moves on.
    Rules,
    /// Everything visible catches up.
    Show,
}

impl Shift {
    pub fn new(content: Arc<Content>, seed: u64, cook: Cook) -> Self {
        Self {
            sim: Sim::new(content, seed),
            mind: Perception::new(seed),
            senses: Senses::default(),
            cook,
            intent: Intent::default(),
            fresh: Vec::new(),
            day: 0,
            seconds: 0.0,
            delta: 0.0,
            caught: 100.0,
            tape: Tape::new(seed),
            craving: None,
            ticks: 0,
            owed: 0.0,
        }
    }

    pub fn tick(&mut self, keys: Option<&mut Keys>) {
        if let Some(craving) = self.craving
            && self.sim.phase == Phase::Work
        {
            self.sim.set_craving(craving);
        }
        let intent = match (&mut self.cook, keys) {
            (Cook::Bot(bot), _) => bot.think(&self.sim),
            (Cook::Tape(player), _) => player.think(&self.sim),
            (Cook::Keys, Some(keys)) => keys.intent(),
            (Cook::Keys, None) => Intent::default(),
        };
        self.tape.record(self.ticks, &intent);
        self.ticks += 1;
        self.intent = intent;
        let events = self.sim.step(&intent);
        self.caught += TICK;
        if events.iter().any(|e| matches!(e, Event::BurnerLit { .. })) {
            self.caught = 0.0;
        }
        self.note(&events);
        self.fresh.extend(events);
        self.mind.step(&self.sim);
    }

    /// For whoever reads the log, and for `scripts/web_smoke.cjs`.
    fn note(&self, events: &[Event]) {
        if !matches!(self.cook, Cook::Keys) {
            return;
        }
        for event in events {
            match event {
                Event::BurnerLit { .. } => info!("the burner is lit"),
                Event::Tossed { power, amount } => info!("tossed {amount:.1} at {power:.2}"),
                Event::Paid { jiao } => info!("paid {jiao}"),
                _ => {}
            }
        }
    }

    /// Tomorrow is like today, with other orders.
    fn next_day(&mut self) {
        let seed = self.sim.seed.wrapping_add(1);
        self.sim = Sim::new(self.sim.content().clone(), seed);
        self.mind = Perception::new(seed);
        self.tape = Tape::new(seed);
        self.ticks = 0;
        self.day += 1;
        info!("day {} begins", self.day + 1);
    }
}

pub fn plugin(app: &mut App) {
    app.configure_sets(Update, (Order::Rules, Order::Show).chain())
        .add_systems(
            Update,
            pass_time.in_set(Order::Rules).after(crate::input::read),
        );
    #[cfg(debug_assertions)]
    app.add_systems(Update, tell_truth.after(Order::Rules));
    #[cfg(not(target_arch = "wasm32"))]
    app.add_systems(Update, watch).add_systems(Last, keep_tape);
}

fn pass_time(
    mut shift: ResMut<Shift>,
    tempo: Res<Tempo>,
    mut keys: ResMut<Keys>,
    mut ears: Option<ResMut<Ears>>,
    evening: Res<Evening>,
) {
    let shift = &mut *shift;
    shift.fresh.clear();
    shift.delta = tempo.delta;
    shift.seconds += tempo.delta;
    if evening.on {
        // The day has not begun.
        return;
    }
    shift.owed += tempo.delta;
    while shift.owed >= TICK {
        shift.owed -= TICK;
        let before = shift.fresh.len();
        shift.tick(Some(&mut keys));
        if let Some(ears) = &mut ears {
            ears.step(&shift.sim, &shift.mind, &shift.fresh[before..]);
        }
        if shift.sim.phase == Phase::Over {
            shift.next_day();
        }
    }
    shift.senses = shift.mind.senses();
}

/// With `--debug`, what is really going on, for whoever works on the game. Never on screen.
#[cfg(debug_assertions)]
fn tell_truth(shift: Res<Shift>, options: Res<Options>, mut second: Local<i32>) {
    let now = shift.seconds as i32;
    if !options.debug || now == *second {
        return;
    }
    *second = now;
    let sim = &shift.sim;
    let (wok, food) = (&sim.wok, &sim.wok.food);
    println!(
        "{:?} {:.0}  gas {:.2} lit {}  heat {:.2}  food {:.1} done {:.2} scorch {:.2} ash {:.2}  \
         craving {:.2} {:?}  lips {:?}  hand {:?} {:?}  tickets {}",
        sim.phase,
        sim.time(),
        sim.burner.gas,
        sim.burner.lit,
        wok.heat,
        food.amount(),
        food.done(),
        food.scorch(),
        food.ash,
        sim.craving,
        shift.mind.breaking(),
        sim.lips,
        sim.hand.errand,
        sim.hand.holding,
        sim.tickets.iter().filter(|t| !t.is_complete()).count(),
    );
}

/// Saved content applies at once, to the same second of the same day.
#[cfg(not(target_arch = "wasm32"))]
fn watch(
    mut shift: ResMut<Shift>,
    time: Res<Time<Real>>,
    mut state: Local<(f32, Option<std::time::SystemTime>)>,
) {
    if !cfg!(debug_assertions) {
        return;
    }
    state.0 += time.delta_secs();
    if state.0 < 0.5 {
        return;
    }
    state.0 = 0.0;
    let dir = std::path::Path::new("content");
    let changed = |name: &&str| {
        std::fs::metadata(dir.join(name))
            .and_then(|m| m.modified())
            .ok()
    };
    let newest = wok_content::FILES.iter().filter_map(changed).max();
    let before = std::mem::replace(&mut state.1, newest);
    if before.is_none() || before == newest {
        return;
    }
    match Content::from_dir(dir) {
        Ok(content) => {
            let mut sim = Sim::new(Arc::new(content), shift.sim.seed);
            let mut player = shift.tape.player();
            for _ in 0..shift.ticks {
                let intent = player.think(&sim);
                sim.step(&intent);
            }
            shift.sim = sim;
            info!("content reloaded");
        }
        Err(e) => error!("content not reloaded:\n{e}"),
    }
}

/// With `--record`, the day so far is written down when the game closes.
#[cfg(not(target_arch = "wasm32"))]
fn keep_tape(mut exits: MessageReader<AppExit>, shift: Res<Shift>, options: Res<Options>) {
    if let Some(path) = &options.record
        && exits.read().next().is_some()
    {
        let text = ron::to_string(&shift.tape).expect("a tape is plain data");
        match std::fs::write(path, text) {
            Ok(()) => println!("wrote {path}"),
            Err(e) => error!("{path}: {e}"),
        }
    }
}
