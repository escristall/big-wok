//! Cooks who play by themselves: one who knows the job, one who half does, and one who leans
//! on the keyboard. They prove that the game can be played, and get it to any moment.

use crate::{Errand, Gaze, Holding, Intent, Phase, Place, Rng, Sim, TICK, TicketPlace, WokHand};
use serde::{Deserialize, Serialize};
use wok_content::{INGREDIENTS, Note, Seasoning};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Skill {
    /// Knows every dish and never lets either flame die.
    Good,
    /// Means well. Misreads tickets, forgets the ash, wanders off.
    Poor,
    /// Any key at any time.
    Masher,
    /// Stands there.
    Absent,
    /// Turns the gas off and lets the cigarette burn down.
    Cold,
    /// Leans on the gas and does nothing else.
    Reckless,
}

pub struct Bot {
    skill: Skill,
    rng: Rng,
    /// Being cooked: which ticket, and which dish the bot believes it says.
    order: Option<(usize, usize)>,
    /// Handfuls still to go in, slowest first.
    to_add: Vec<u8>,
    seasoned: bool,
    oiled: bool,
    pouring: bool,
    read: Vec<bool>,
    raised: f32,
    idle: f32,
    toss_in: f32,
    gaze: Gaze,
    drag: bool,
    /// Of the masher.
    mashing: Intent,
}

impl Skill {
    pub const ALL: [Self; 6] = [
        Self::Good,
        Self::Poor,
        Self::Masher,
        Self::Absent,
        Self::Cold,
        Self::Reckless,
    ];

    pub fn named(name: &str) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|s| format!("{s:?}").to_lowercase() == name)
    }
}

impl Bot {
    pub fn new(skill: Skill, seed: u64) -> Self {
        Self {
            skill,
            rng: Rng::new(seed ^ 0x00B0_B0B0),
            order: None,
            to_add: Vec::new(),
            seasoned: false,
            oiled: false,
            pouring: false,
            read: Vec::new(),
            raised: 0.0,
            idle: 0.0,
            toss_in: 1.5,
            gaze: Gaze::default(),
            drag: false,
            mashing: Intent::default(),
        }
    }

    pub fn think(&mut self, sim: &Sim) -> Intent {
        if sim.phase != Phase::Work {
            return Intent::default();
        }
        match self.skill {
            Skill::Good | Skill::Poor => self.cook(sim),
            Skill::Masher => self.mash(),
            Skill::Absent => Intent::default(),
            Skill::Cold => Intent {
                knee: -1.0,
                ..Intent::default()
            },
            Skill::Reckless => Intent {
                knee: 1.0,
                ..Intent::default()
            },
        }
    }

    fn mash(&mut self) -> Intent {
        let r = &mut self.rng;
        let m = &mut self.mashing;
        m.left = None;
        m.wok.flick = 0.0;
        if r.chance(0.06) {
            let i = r.below(8) as u8;
            m.left = Some(match r.below(22) {
                0..=7 => Errand::Ingredient(i),
                8 => Errand::Oil,
                9 => Errand::Salt,
                10 => Errand::Soy,
                11 => Errand::TakeTicket,
                12 => Errand::RaiseTicket,
                13 => Errand::SpikeTicket,
                14 => Errand::TakePlate,
                15 => Errand::PassPlate,
                16 => Errand::TakeCigarette,
                17 => Errand::ReturnCigarette,
                18 => Errand::TapAsh,
                19 => Errand::ThrowCigarette,
                20 => Errand::NewCigarette,
                _ => Errand::Light,
            });
        }
        if r.chance(0.04) {
            m.wok.flick = r.range(0.0, 1.4);
        }
        if r.chance(0.03) {
            match r.below(9) {
                0 => m.wok.reach = r.range(-1.0, 1.0),
                1 => m.wok.lift = r.range(-0.5, 1.0).max(0.0),
                2 => m.wok.tilt = r.range(-1.0, 1.0).max(0.0),
                3 => m.wok.swirl = r.range(-1.0, 1.0).max(0.0),
                4 => m.knee = r.range(-1.0, 1.0),
                5 => m.drag = r.range(-1.0, 1.0).max(0.0),
                6 => m.grip = !m.grip,
                7 => m.head.yaw = r.range(-2.0, 2.0),
                _ => m.head.pitch = r.range(-1.0, 0.6),
            }
        }
        *m
    }

    fn cook(&mut self, sim: &Sim) -> Intent {
        let good = self.skill == Skill::Good;
        let mut intent = Intent::default();
        self.read.resize(sim.tickets.len(), false);
        self.right_arm(sim, good, &mut intent);

        // Look away from the wok to smoke, so that the ash goes on the floor.
        let start = if good { 0.22 } else { 0.55 };
        let stop = if good { 0.04 } else { 0.3 };
        let alight = sim.lips.as_ref().is_some_and(|c| c.lit);
        if sim.craving > start {
            self.drag = true;
        }
        if sim.craving < stop || !alight {
            self.drag = false;
        }
        let away = good && self.drag;
        let reading = sim.hand.to == Place::Face;
        let want = if away { -0.85 } else { 0.0 };
        self.gaze.yaw += (want - self.gaze.yaw).clamp(-3.5 * TICK, 3.5 * TICK);
        self.gaze.pitch = 0.0;
        intent.head = self.gaze;
        if self.drag && (!good || self.gaze.yaw < -0.7) {
            intent.drag = if good { 0.4 } else { 0.8 };
        }

        // The left hand, one errand at a time.
        if reading {
            self.raised += TICK;
            intent.grip = self.raised < 1.1;
            if self.raised >= 1.1
                && let Holding::Ticket(n) = sim.hand.holding
            {
                self.read[n] = true;
            }
        } else {
            self.raised = 0.0;
            // A good handful takes a moment.
            intent.grip = sim.time().rem_euclid(1.0) < if good { 2.0 } else { 0.5 }
                && matches!(sim.hand.holding, Holding::Ingredient { amount, .. } if amount < 0.95);
        }
        if !sim.hand.is_idle() {
            self.idle = 0.0;
            return intent;
        }
        self.idle += TICK;
        let pause = if good { 0.08 } else { 0.5 };
        if self.idle >= pause {
            intent.left = self.next_errand(sim, good);
            if intent.left.is_some() {
                self.idle = 0.0;
                if !good && self.rng.chance(0.06) {
                    self.idle = -6.0;
                }
            }
        }
        intent
    }

    fn right_arm(&mut self, sim: &Sim, good: bool, intent: &mut Intent) {
        let food = &sim.wok.food;
        let some = food.amount() > 0.1;
        let all_in = self.to_add.is_empty() && self.seasoned;
        let enough = if good { 0.95 } else { 0.75 };
        if some && all_in && self.order.is_some() && food.rawest() >= enough {
            self.pouring = true;
        }
        let ready = sim.plate.is_some() && sim.wok.toss.is_none();
        let wok = &mut intent.wok;
        if self.pouring {
            // Off the fire, and out onto the plate if there is one.
            *wok = WokHand {
                reach: -0.4,
                lift: 0.7,
                ..WokHand::default()
            };
            if ready && sim.wok.lift > 0.5 {
                wok.tilt = 1.0;
            }
            if food.is_clean_and_empty() {
                self.pouring = false;
            }
            return;
        }
        if !some {
            // Never leave it empty over a high flame.
            let limit = if sim.wok.lift > 0.3 { 0.4 } else { 0.8 };
            wok.lift = if sim.wok.heat > limit { 0.6 } else { 0.0 };
            return;
        }
        intent.knee = 1.0;
        self.toss_in -= TICK;
        let rhythm = if good { 1.7 } else { 4.2 };
        // Forward on the beat before, back into the flick.
        wok.reach = match self.toss_in {
            t if t < 0.12 => -0.5,
            t if t < 0.45 => 0.55,
            _ => 0.0,
        };
        if self.toss_in <= 0.0 && sim.wok.toss.is_none() {
            self.toss_in = rhythm;
            wok.flick = if good {
                self.rng.range(0.45, 0.6)
            } else {
                self.rng.range(0.3, 0.95)
            };
        }
    }

    fn next_errand(&mut self, sim: &Sim, good: bool) -> Option<Errand> {
        let burner = sim.burner.lit;
        // Something in the hand that has to go somewhere first.
        match &sim.hand.holding {
            Holding::Cigarette(c) => {
                return Some(if c.is_spent() {
                    Errand::ThrowCigarette
                } else if c.ash > 0.05 && good {
                    Errand::TapAsh
                } else if c.lit != burner {
                    Errand::Light
                } else if c.lit || sim.lips.is_none() {
                    Errand::ReturnCigarette
                } else {
                    Errand::ThrowCigarette
                });
            }
            Holding::Ticket(n) => {
                return Some(if sim.tickets[*n].is_complete() {
                    Errand::SpikeTicket
                } else if !self.read[*n] {
                    Errand::RaiseTicket
                } else {
                    Errand::TakeTicket
                });
            }
            Holding::CleanPlate => return Some(Errand::TakePlate),
            Holding::Dish(_) => return Some(Errand::PassPlate),
            _ => {}
        }
        // Then the flames.
        let ash_limit = if good { 0.065 } else { 0.2 };
        match &sim.lips {
            Some(c) => {
                let unlit = !c.lit && burner;
                let rescue = !burner && c.lit;
                if c.is_spent() || c.ash > ash_limit || unlit || rescue {
                    return Some(Errand::TakeCigarette);
                }
            }
            None if burner => return Some(Errand::NewCigarette),
            None => {}
        }
        // A plate that is ready goes out before anything else.
        let on_plate = sim.plate.as_ref().is_some_and(|p| p.amount() > 0.3);
        if on_plate && !self.pouring {
            self.order = None;
            return Some(Errand::PassPlate);
        }
        if self.pouring {
            return sim.plate.is_none().then_some(Errand::TakePlate);
        }
        if self.order.is_some() {
            if sim.plate.is_none() {
                return Some(Errand::TakePlate);
            }
            if !self.oiled {
                self.oiled = true;
                return Some(Errand::Oil);
            }
            if let Some(i) = self.to_add.pop() {
                return Some(Errand::Ingredient(i));
            }
            if !self.seasoned {
                self.seasoned = true;
                let dish = self.order.map(|(_, d)| &sim.content().dishes[d]);
                return Some(match dish.map(|d| d.seasoning) {
                    Some(Seasoning::Soy) => Errand::Soy,
                    _ => Errand::Salt,
                });
            }
            return None;
        }
        // Finished tickets, new tickets, and then the next dish.
        let on_counter = || {
            let there = sim.tickets.iter().enumerate();
            there.filter(|(_, t)| t.place == TicketPlace::Counter)
        };
        if let Some((_, first)) = on_counter().min_by_key(|(_, t)| t.laid)
            && on_counter().any(|(_, t)| t.is_complete())
        {
            // Without looking, a hand takes the one laid down first.
            return Some(if first.is_complete() || (!good && self.rng.chance(0.3)) {
                Errand::SpikeTicket
            } else {
                Errand::RaiseTicket
            });
        }
        if sim.tickets.iter().any(|t| t.place == TicketPlace::Hatch) {
            return Some(Errand::TakeTicket);
        }
        self.begin_dish(sim, good);
        None
    }

    fn begin_dish(&mut self, sim: &Sim, good: bool) {
        let content = sim.content();
        let open = sim.tickets.iter().enumerate().filter(|(n, t)| {
            !t.is_complete() && t.place != TicketPlace::Spiked && self.read.get(*n) == Some(&true)
        });
        let next = open.min_by(|(_, a), (_, b)| {
            let due = |t: &crate::Ticket| {
                t.came
                    - if t.note == Some(Note::Hurry) {
                        25.0
                    } else {
                        0.0
                    }
            };
            due(a).total_cmp(&due(b))
        });
        let Some((n, ticket)) = next else { return };
        let mut dish = ticket.dish;
        if !good && self.rng.chance(0.12) {
            dish = self.rng.below(content.dishes.len() as u32) as usize;
        }
        let mut parts: Vec<usize> = Vec::new();
        for (id, _) in &content.dishes[dish].parts {
            if id == "scallion" && good && ticket.note == Some(Note::NoScallion) {
                continue;
            }
            parts.push(content.ingredient(id));
        }
        if !good && self.rng.chance(0.12) {
            parts[0] = self.rng.below(INGREDIENTS as u32) as usize;
        }
        // The last is taken first, so the slowest goes at the end.
        parts.sort_by(|a, b| {
            let seconds = |i: &usize| content.ingredients[*i].seconds;
            seconds(a).total_cmp(&seconds(b))
        });
        self.to_add = parts.into_iter().map(|i| i as u8).collect();
        self.order = Some((n, dish));
        self.seasoned = false;
        self.oiled = false;
        self.toss_in = 2.5;
    }
}

/// How far through the day a run has got, for whoever wants to stop somewhere.
pub fn run_until(
    sim: &mut Sim,
    bot: &mut Bot,
    mut done: impl FnMut(&Sim, &[crate::Event]) -> bool,
) -> bool {
    while sim.phase != Phase::Over {
        let intent = bot.think(sim);
        let events = sim.step(&intent);
        if done(sim, &events) {
            return true;
        }
    }
    false
}
