use crate::{
    Burner, Errand, Food, Gaze, Intent, Payslip, Rng, Verdict, Wok,
    pay::{change, note_falls},
    stove::Poured,
};
use std::{collections::VecDeque, sync::Arc};
use wok_content::{Content, Note};

/// The day passes in steps of this many seconds.
pub const TICK: f32 = 0.02;
/// Seconds from the yard to having two free hands.
pub const WALK_IN: f32 = 10.0;
/// Moments in the walk in, for whoever draws it and whoever makes it heard.
pub const DOOR_OPENS: f32 = 1.0;
pub const SWITCH: f32 = 3.6;
/// The burner catches from the cigarette.
pub const CATCHES: f32 = 9.1;
/// Seconds from closing time to black.
pub const CLOSING: f32 = 22.0;
/// The moment in it when the counting starts, and the time for each note.
pub const COUNTING: f32 = 11.3;
pub const PER_NOTE: f32 = 0.5;
/// Food that fits on a plate, in handfuls. The rest slides off.
const PLATEFUL: f32 = 3.4;
/// Ash longer than this may fall on its own.
const LOOSE_ASH: f32 = 0.1;
/// From losing both flames to the front-of-house worker sighing.
const NOTICE: f32 = 3.0;
/// Her errand with the lighter, and the moment in it when the burner catches.
pub const LIGHTER_ERRAND: f32 = 16.0;
pub const LIGHTER_CATCHES: f32 = 9.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    /// The cook walks in and lights the burner. Intents do nothing.
    WalkIn,
    Work,
    /// To the till, and paid. Intents do nothing.
    Closing,
    Over,
}

/// Where the left hand is, or is going.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Place {
    Rest,
    Rack(u8),
    /// Oil, salt, soy.
    Pot(u8),
    Wok,
    Flame,
    Hatch,
    Counter,
    Face,
    Spike,
    PlateStack,
    PlateSpot,
    Lips,
    Pack,
    Ashtray,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Cigarette {
    pub lit: bool,
    /// 1 is new, 0 is down to the filter.
    pub length: f32,
    /// Burnt but still hanging on, in the same measure.
    pub ash: f32,
}

impl Cigarette {
    fn new() -> Self {
        Self {
            lit: false,
            length: 1.0,
            ash: 0.0,
        }
    }

    pub fn is_spent(&self) -> bool {
        self.length <= 0.0
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub enum Holding {
    #[default]
    Nothing,
    Ingredient {
        which: u8,
        amount: f32,
    },
    /// Oil, salt or soy.
    Dose(u8),
    /// By its number.
    Ticket(usize),
    CleanPlate,
    Dish(Food),
    Cigarette(Cigarette),
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Step {
    Go(Place),
    /// Stay here while the grip lasts, between these many seconds.
    Stay(f32, f32),
    Do(Deed),
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Deed {
    Scoop(u8),
    Dose(u8),
    LetGo,
    TakeTicket,
    PutDownTicket,
    Spike,
    TakePlate,
    SetPlate,
    LiftDish,
    Pass,
    FromLips,
    ToLips,
    Tap,
    Throw,
    NewCigarette,
    Light,
}

#[derive(Clone, Debug, PartialEq)]
pub struct LeftHand {
    pub from: Place,
    pub to: Place,
    /// 0 to 1 on the way from one to the other.
    pub travel: f32,
    pub holding: Holding,
    /// The errand being run, for whoever draws it.
    pub errand: Option<Errand>,
    steps: VecDeque<Step>,
    stayed: f32,
}

impl LeftHand {
    /// The nearest place.
    pub fn at(&self) -> Place {
        if self.travel < 0.5 {
            self.from
        } else {
            self.to
        }
    }

    pub fn is_idle(&self) -> bool {
        self.steps.is_empty()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TicketPlace {
    Hatch,
    Hand,
    Counter,
    Spiked,
    /// Burnt or trodden on. The table still wants its food.
    Lost,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Serving {
    pub quality: f32,
    pub verdict: Verdict,
    /// Seconds since the order was called.
    pub waited: f32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Ticket {
    pub table: u32,
    pub dish: usize,
    pub plates: u32,
    pub note: Option<Note>,
    /// Second of the working day.
    pub came: f32,
    pub place: TicketPlace,
    pub served: Vec<Serving>,
    /// When it was laid on the counter, compared with the others.
    pub laid: u32,
    chased: bool,
}

impl Ticket {
    pub fn is_complete(&self) -> bool {
        self.served.len() as u32 >= self.plates
    }
}

#[derive(Clone, Debug, PartialEq)]
struct Coming {
    at: f32,
    ticket: Ticket,
}

/// What the front-of-house worker's face says.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mood {
    Tired,
    Content,
    Puzzled,
    Disgusted,
    Alarmed,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Worker {
    pub mood: Mood,
    /// Seconds since the mood changed.
    pub mood_age: f32,
    /// Seconds for which she stays at the hatch.
    pub at_hatch: f32,
    /// Seconds into the errand with the lighter.
    pub lighter: Option<f32>,
}

/// Counted against the cook.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Mishaps {
    pub wrong: u32,
    pub plates: u32,
    pub lighter: u32,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Event {
    BurnerLit {
        by_cook: bool,
    },
    BurnerOut,
    Flare,
    WokDown,
    Tossed {
        power: f32,
        amount: f32,
    },
    Landed {
        power: f32,
        missed: bool,
    },
    Spilled {
        amount: f32,
    },
    Added {
        which: u8,
        amount: f32,
    },
    Seasoned {
        which: u8,
    },
    /// Something went where it should not have.
    Dropped {
        what: Litter,
        place: Landing,
    },
    CigaretteLit,
    CigaretteOut,
    AshFell {
        amount: f32,
        place: Landing,
    },
    Tapped,
    Coughed,
    Threw,
    NewCigarette,
    /// The hand went into the fire with nothing to light.
    BurntHand,
    TicketCame {
        ticket: usize,
    },
    TookTicket {
        ticket: usize,
    },
    SpikedTicket {
        ticket: usize,
        complete: bool,
    },
    SpikedNothing,
    PlateSet,
    PlateBroke,
    Passed {
        verdict: Verdict,
        quality: f32,
        ticket: Option<usize>,
    },
    Knocked,
    Chased {
        ticket: usize,
    },
    LighterFetched,
    Closed,
    NoteLaid {
        jiao: u32,
    },
    Paid {
        jiao: u32,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Litter {
    Food,
    Cigarette,
    Ticket,
    Dose,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Landing {
    Wok,
    Floor,
    Counter,
}

#[derive(Clone, Debug)]
pub struct Sim {
    content: Arc<Content>,
    pub seed: u64,
    rng: Rng,
    pub phase: Phase,
    /// Ticks since the phase began.
    ticks: u32,
    pub burner: Burner,
    pub wok: Wok,
    pub hand: LeftHand,
    pub lips: Option<Cigarette>,
    /// How hard the cook is dragging, once the lungs have had their say.
    pub drag: f32,
    pub gaze: Gaze,
    lungs: f32,
    coughing: f32,
    /// 0 content, 1 unbearable.
    pub craving: f32,
    pub tickets: Vec<Ticket>,
    coming: VecDeque<Coming>,
    pub plate: Option<Food>,
    pub worker: Worker,
    flameless: f32,
    pub mishaps: Mishaps,
    pub payslip: Option<Payslip>,
    events: Vec<Event>,
}

impl Sim {
    pub fn new(content: Arc<Content>, seed: u64) -> Self {
        let mut rng = Rng::new(seed);
        let mut coming: Vec<Coming> = Vec::new();
        for order in &content.day.tickets {
            let at = rng.range(order.at.0, order.at.1);
            let dish = &order.dish[rng.below(order.dish.len() as u32) as usize];
            let last = coming.last().map(|c| c.ticket.table);
            let mut table = rng.between(1, content.day.tables);
            if last == Some(table) {
                table = table % content.day.tables + 1;
            }
            coming.push(Coming {
                at,
                ticket: Ticket {
                    table,
                    dish: content.dish(dish),
                    plates: rng.between(order.plates.0, order.plates.1),
                    note: order.note,
                    came: 0.0,
                    place: TicketPlace::Hatch,
                    served: Vec::new(),
                    laid: 0,
                    chased: false,
                },
            });
        }
        coming.sort_by(|a, b| a.at.total_cmp(&b.at));
        Self {
            seed,
            rng,
            phase: Phase::WalkIn,
            ticks: 0,
            burner: Burner {
                lit: false,
                gas: 0.0,
            },
            wok: Wok::new(),
            hand: LeftHand {
                from: Place::Rest,
                to: Place::Rest,
                travel: 1.0,
                holding: Holding::Nothing,
                errand: None,
                steps: VecDeque::new(),
                stayed: 0.0,
            },
            lips: Some(Cigarette {
                lit: true,
                length: 0.8,
                ash: 0.02,
            }),
            drag: 0.0,
            gaze: Gaze::default(),
            lungs: 0.0,
            coughing: 0.0,
            craving: 0.05,
            tickets: Vec::new(),
            coming: coming.into(),
            plate: None,
            worker: Worker {
                mood: Mood::Tired,
                mood_age: 0.0,
                at_hatch: 0.0,
                lighter: None,
            },
            flameless: 0.0,
            mishaps: Mishaps::default(),
            payslip: None,
            events: Vec::new(),
            content,
        }
    }

    pub fn content(&self) -> &Arc<Content> {
        &self.content
    }

    /// Seconds since the phase began.
    pub fn time(&self) -> f32 {
        self.ticks as f32 * TICK
    }

    /// How much of the working day has gone, 0 to 1. The wall clock shows this.
    pub fn progress(&self) -> f32 {
        match self.phase {
            Phase::WalkIn => 0.0,
            Phase::Work => (self.time() / self.content.day.seconds).min(1.0),
            Phase::Closing | Phase::Over => 1.0,
        }
    }

    /// Leaning over the stove, so that whatever falls from the lips falls into the wok.
    pub fn over_wok(&self) -> bool {
        self.gaze.yaw.abs() < 0.45 && self.gaze.pitch < 0.25
    }

    /// A number that changes if anything at all does.
    pub fn fingerprint(&self) -> u64 {
        use std::fmt::Write;
        struct Fnv(u64);
        impl Write for Fnv {
            fn write_str(&mut self, s: &str) -> std::fmt::Result {
                for b in s.bytes() {
                    self.0 = (self.0 ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3);
                }
                Ok(())
            }
        }
        let mut hash = Fnv(0xcbf2_9ce4_8422_2325);
        let _ = write!(
            hash,
            "{:?}",
            (
                (&self.rng, self.phase, self.ticks, &self.burner, &self.wok),
                (&self.hand, &self.lips, self.drag, self.lungs, self.coughing),
                (self.craving, &self.tickets, &self.coming, &self.plate),
                (&self.worker, self.flameless, self.mishaps, &self.payslip),
            )
        );
        hash.0
    }

    /// Lets one tick pass, and says what happened in it.
    pub fn step(&mut self, intent: &Intent) -> Vec<Event> {
        self.ticks += 1;
        self.worker.mood_age += TICK;
        match self.phase {
            Phase::WalkIn => {
                self.smolder(0.0);
                if self.time() >= CATCHES && !self.burner.lit {
                    self.burner.lit = true;
                    self.burner.gas = crate::IDLE;
                    self.events.push(Event::BurnerLit { by_cook: true });
                }
                if self.time() >= WALK_IN {
                    self.enter(Phase::Work);
                }
            }
            Phase::Work => {
                self.work(intent);
                if self.time() >= self.content.day.seconds {
                    self.events.push(Event::Closed);
                    self.payslip = Some(Payslip::work_out(self));
                    self.enter(Phase::Closing);
                }
            }
            Phase::Closing => {
                let (before, now) = (self.time() - TICK, self.time());
                let total = self.payslip.as_ref().map_or(0, |p| p.total);
                let notes = change(total);
                let last = notes.len();
                for (n, jiao) in notes.into_iter().enumerate() {
                    if before < note_falls(n) && now >= note_falls(n) {
                        self.events.push(Event::NoteLaid { jiao });
                        if n + 1 == last {
                            self.events.push(Event::Paid { jiao: total });
                        }
                    }
                }
                if self.time() >= CLOSING {
                    self.enter(Phase::Over);
                }
            }
            Phase::Over => {}
        }
        std::mem::take(&mut self.events)
    }

    fn enter(&mut self, phase: Phase) {
        self.phase = phase;
        self.ticks = 0;
    }

    fn work(&mut self, intent: &Intent) {
        let turned = (intent.head.yaw - self.gaze.yaw).abs() / TICK;
        self.gaze = intent.head;
        self.burner.step(intent.knee, &mut self.events);

        let content = self.content.clone();
        let poured = self.wok.step(
            &content,
            &intent.wok,
            &mut self.burner,
            &mut self.rng,
            &mut self.events,
        );
        self.catch_pour(poured);
        let jolt = self.events.iter().fold(0.0f32, |j, e| match e {
            Event::Tossed { power, .. } if *power > 0.2 => j.max(*power),
            _ => j,
        });
        if self.wok.flare == Some(0.0)
            && self.over_wok()
            && let Some(c) = &mut self.lips
            && !c.lit
            && !c.is_spent()
        {
            // One way of doing it.
            c.lit = true;
            self.events.push(Event::CigaretteLit);
        }

        self.smoke(intent.drag);
        self.smolder(jolt + if turned > 6.0 { 0.3 } else { 0.0 });

        if let Some(errand) = intent.left {
            self.begin(errand);
        }
        self.move_hand(intent.grip);
        self.front_of_house();
    }

    // --- Smoking ---------------------------------------------------------------------------

    fn smoke(&mut self, drag: f32) {
        self.coughing = (self.coughing - TICK).max(0.0);
        let alight = self.lips.as_ref().is_some_and(|c| c.lit);
        self.drag = if alight && self.coughing <= 0.0 {
            drag.clamp(0.0, 1.0)
        } else {
            0.0
        };
        if self.drag > 0.0 {
            self.lungs += self.drag * TICK;
            self.craving -= (0.05 + 0.27 * self.drag) * TICK;
        } else {
            self.lungs = (self.lungs - 0.8 * TICK).max(0.0);
            let in_hand = matches!(&self.hand.holding, Holding::Cigarette(c) if c.lit);
            self.craving += TICK
                / if alight {
                    260.0
                } else if in_hand {
                    130.0
                } else {
                    75.0
                };
        }
        self.craving = self.craving.clamp(0.0, 1.0);
        if self.lungs > 2.0 {
            // More than anybody's lungs will take at once.
            self.lungs = 0.0;
            self.coughing = 1.4;
            self.drag = 0.0;
            self.events.push(Event::Coughed);
            if let Some(c) = &mut self.lips {
                let ash = std::mem::take(&mut c.ash);
                let place = self.under(Place::Lips);
                self.ash_falls(ash, place);
            }
        }
    }

    /// Cigarettes burn down wherever they are, and drop what they no longer need.
    fn smolder(&mut self, jolt: f32) {
        let drag = self.drag;
        let mut fell = Vec::new();
        let held = match &mut self.hand.holding {
            Holding::Cigarette(c) => Some((c, false)),
            _ => None,
        };
        for (c, in_lips) in self.lips.iter_mut().map(|c| (c, true)).chain(held) {
            if !c.lit {
                continue;
            }
            let drag = if in_lips { drag } else { 0.0 };
            let burnt = TICK / 120.0 * (1.0 + 5.0 * drag);
            c.length -= burnt;
            c.ash += burnt;
            if c.length <= 0.0 {
                c.length = 0.0;
                c.lit = false;
                self.events.push(Event::CigaretteOut);
            }
            let loose = (c.ash - LOOSE_ASH).max(0.0);
            let mut chance = loose * 0.9 * TICK;
            if in_lips {
                chance += (drag - 0.55).max(0.0) * c.ash * 9.0 * TICK;
                chance += jolt * (c.ash - 0.04).max(0.0) * 2.2;
            }
            if c.ash > 0.02 && self.rng.chance(chance) {
                fell.push((std::mem::take(&mut c.ash), in_lips));
            }
        }
        for (ash, in_lips) in fell {
            let from = if in_lips { Place::Lips } else { self.hand.at() };
            let place = self.under(from);
            self.ash_falls(ash, place);
        }
    }

    fn ash_falls(&mut self, amount: f32, place: Landing) {
        if amount > 0.0 {
            if place == Landing::Wok {
                self.wok.food.ash += amount;
            }
            self.events.push(Event::AshFell { amount, place });
        }
    }

    /// Where something ends up when it is let go of.
    fn under(&self, place: Place) -> Landing {
        match place {
            Place::Wok | Place::Flame => Landing::Wok,
            Place::Lips | Place::Face if self.over_wok() => Landing::Wok,
            Place::Lips | Place::Face | Place::Pack => Landing::Floor,
            _ => Landing::Counter,
        }
    }

    // --- The left hand -----------------------------------------------------------------------

    /// Whatever the hand was doing, it now does this, with whatever consequences.
    fn begin(&mut self, errand: Errand) {
        use Errand as E;
        let keeps = matches!(
            (&self.hand.holding, errand),
            (Holding::Nothing, _)
                | (
                    Holding::Cigarette(_),
                    E::ReturnCigarette
                        | E::TapAsh
                        | E::ThrowCigarette
                        | E::Light
                        | E::TakeCigarette,
                )
                | (
                    Holding::Ticket(_),
                    E::TakeTicket | E::RaiseTicket | E::SpikeTicket
                )
                | (Holding::Dish(_), E::PassPlate)
                | (Holding::CleanPlate, E::TakePlate)
        );
        if !keeps {
            self.let_go();
        }
        let holding = &self.hand.holding;
        let steps: Vec<Step> = match errand {
            E::Ingredient(i) => {
                let i = i.min(7);
                vec![
                    Step::Go(Place::Rack(i)),
                    Step::Do(Deed::Scoop(i)),
                    Step::Stay(0.06, 1.2),
                    Step::Go(Place::Wok),
                    Step::Do(Deed::LetGo),
                    Step::Go(Place::Rest),
                ]
            }
            E::Oil | E::Salt | E::Soy => {
                let i = match errand {
                    E::Oil => 0,
                    E::Salt => 1,
                    _ => 2,
                };
                vec![
                    Step::Go(Place::Pot(i)),
                    Step::Do(Deed::Dose(i)),
                    Step::Stay(0.05, 0.05),
                    Step::Go(Place::Wok),
                    Step::Do(Deed::LetGo),
                    Step::Go(Place::Rest),
                ]
            }
            E::TakeTicket if matches!(holding, Holding::Ticket(_)) => vec![
                Step::Go(Place::Counter),
                Step::Do(Deed::PutDownTicket),
                Step::Go(Place::Rest),
            ],
            E::TakeTicket => {
                vec![
                    Step::Go(self.ticket_from(TicketPlace::Hatch)),
                    Step::Do(Deed::TakeTicket),
                    Step::Go(Place::Rest),
                ]
            }
            E::RaiseTicket => {
                let mut steps = Vec::new();
                if !matches!(holding, Holding::Ticket(_)) {
                    let from = self.ticket_from(TicketPlace::Counter);
                    steps = vec![Step::Go(from), Step::Do(Deed::TakeTicket)];
                }
                steps.extend([
                    Step::Go(Place::Face),
                    Step::Stay(0.4, 60.0),
                    Step::Go(Place::Rest),
                ]);
                steps
            }
            E::SpikeTicket => {
                let mut steps = Vec::new();
                if !matches!(holding, Holding::Ticket(_)) {
                    let from = self.ticket_from(TicketPlace::Counter);
                    steps = vec![Step::Go(from), Step::Do(Deed::TakeTicket)];
                }
                steps.extend([
                    Step::Go(Place::Spike),
                    Step::Do(Deed::Spike),
                    Step::Go(Place::Rest),
                ]);
                steps
            }
            E::TakePlate => vec![
                Step::Go(Place::PlateStack),
                Step::Do(Deed::TakePlate),
                Step::Go(Place::PlateSpot),
                Step::Do(Deed::SetPlate),
                Step::Go(Place::Rest),
            ],
            E::PassPlate => vec![
                Step::Go(Place::PlateSpot),
                Step::Do(Deed::LiftDish),
                Step::Go(Place::Hatch),
                Step::Do(Deed::Pass),
                Step::Go(Place::Rest),
            ],
            E::TakeCigarette if matches!(holding, Holding::Cigarette(_)) => {
                vec![Step::Go(Place::Rest)]
            }
            E::TakeCigarette => vec![
                Step::Go(Place::Lips),
                Step::Do(Deed::FromLips),
                Step::Go(Place::Rest),
            ],
            E::ReturnCigarette => vec![
                Step::Go(Place::Lips),
                Step::Do(Deed::ToLips),
                Step::Go(Place::Rest),
            ],
            // With nothing in the hand, it is the one between the lips that gets flicked.
            E::TapAsh if matches!(holding, Holding::Cigarette(_)) => {
                vec![Step::Go(Place::Ashtray), Step::Do(Deed::Tap)]
            }
            E::TapAsh => vec![
                Step::Go(Place::Lips),
                Step::Do(Deed::Tap),
                Step::Go(Place::Rest),
            ],
            E::ThrowCigarette => vec![
                Step::Go(Place::Rest),
                Step::Stay(0.05, 0.05),
                Step::Do(Deed::Throw),
            ],
            E::NewCigarette => vec![
                Step::Go(Place::Pack),
                Step::Do(Deed::NewCigarette),
                Step::Stay(0.2, 0.2),
                Step::Go(Place::Rest),
            ],
            E::Light => vec![
                Step::Go(Place::Flame),
                Step::Stay(0.35, 0.35),
                Step::Do(Deed::Light),
                Step::Go(Place::Rest),
            ],
        };
        // The hand sets off from where it is, or as near as makes no difference.
        self.hand.from = self.hand.at();
        self.hand.to = self.hand.from;
        self.hand.travel = 1.0;
        self.hand.steps = steps.into();
        self.hand.stayed = 0.0;
        self.hand.errand = Some(errand);
    }

    fn move_hand(&mut self, grip: bool) {
        let Some(step) = self.hand.steps.front().copied() else {
            self.hand.errand = None;
            return;
        };
        match step {
            Step::Go(place) => {
                if self.hand.to != place {
                    self.hand.from = self.hand.at();
                    self.hand.to = place;
                    self.hand.travel = 0.0;
                }
                self.hand.travel += TICK / journey(self.hand.from, place);
                if self.hand.travel >= 1.0 {
                    self.hand.travel = 1.0;
                    self.hand.from = place;
                    self.hand.stayed = 0.0;
                    self.hand.steps.pop_front();
                }
            }
            Step::Stay(least, most) => {
                self.hand.stayed += TICK;
                if grip && let Holding::Ingredient { amount, .. } = &mut self.hand.holding {
                    // The longer the hand digs, the more it comes up with.
                    *amount = (*amount + 0.9 * TICK).min(1.8);
                }
                if self.hand.stayed >= most || (self.hand.stayed >= least && !grip) {
                    self.hand.steps.pop_front();
                }
            }
            Step::Do(deed) => {
                self.hand.steps.pop_front();
                self.act(deed);
            }
        }
    }

    fn first_ticket(&self, place: TicketPlace) -> Option<usize> {
        let there = self.tickets.iter().enumerate();
        there
            .filter(|(_, t)| t.place == place)
            .min_by_key(|(_, t)| t.laid)
            .map(|(n, _)| n)
    }

    /// Last in the row, so that taking again takes the next one.
    fn lay_down(&mut self, n: usize) {
        let last = self.tickets.iter().map(|t| t.laid).max().unwrap_or(0);
        self.tickets[n].laid = last + 1;
        self.tickets[n].place = TicketPlace::Counter;
    }

    /// Where the hand goes for a ticket: `first`, unless only the other place has any.
    fn ticket_from(&self, first: TicketPlace) -> Place {
        let hatch = self.first_ticket(TicketPlace::Hatch).is_some();
        let counter = self.first_ticket(TicketPlace::Counter).is_some();
        match first {
            TicketPlace::Counter if counter || !hatch => Place::Counter,
            TicketPlace::Counter => Place::Hatch,
            _ if hatch || !counter => Place::Hatch,
            _ => Place::Counter,
        }
    }

    fn act(&mut self, deed: Deed) {
        match deed {
            Deed::Scoop(which) => {
                self.hand.holding = Holding::Ingredient {
                    which,
                    amount: 0.75,
                };
            }
            Deed::Dose(which) => self.hand.holding = Holding::Dose(which),
            Deed::LetGo => self.let_go(),
            Deed::TakeTicket => {
                let found = match self.hand.at() {
                    Place::Hatch => self.first_ticket(TicketPlace::Hatch),
                    _ => self.first_ticket(TicketPlace::Counter),
                };
                match found {
                    Some(n) => {
                        self.tickets[n].place = TicketPlace::Hand;
                        self.hand.holding = Holding::Ticket(n);
                        self.events.push(Event::TookTicket { ticket: n });
                    }
                    None => {
                        self.events.push(Event::Knocked);
                        self.hand.steps = [Step::Go(Place::Rest)].into();
                    }
                }
            }
            Deed::PutDownTicket => {
                if let Holding::Ticket(n) = self.hand.holding {
                    self.lay_down(n);
                    self.hand.holding = Holding::Nothing;
                    self.events.push(Event::Dropped {
                        what: Litter::Ticket,
                        place: Landing::Counter,
                    });
                }
            }
            Deed::Spike => match self.hand.holding {
                Holding::Ticket(n) => {
                    self.hand.holding = Holding::Nothing;
                    self.tickets[n].place = TicketPlace::Spiked;
                    let complete = self.tickets[n].is_complete();
                    if !complete {
                        self.look(Mood::Puzzled, 3.0);
                    }
                    self.events.push(Event::SpikedTicket {
                        ticket: n,
                        complete,
                    });
                }
                _ => self.events.push(Event::SpikedNothing),
            },
            Deed::TakePlate => self.hand.holding = Holding::CleanPlate,
            Deed::SetPlate => {
                if self.hand.holding == Holding::CleanPlate {
                    self.hand.holding = Holding::Nothing;
                    if self.plate.take().is_some() {
                        // There was one there already. Now there is one again.
                        self.break_plate();
                    }
                    self.plate = Some(Food::default());
                    self.events.push(Event::PlateSet);
                }
            }
            Deed::LiftDish => {
                if self.hand.holding == Holding::Nothing
                    && let Some(food) = self.plate.take()
                {
                    self.hand.holding = Holding::Dish(food);
                }
            }
            Deed::Pass => match std::mem::take(&mut self.hand.holding) {
                Holding::Dish(food) => self.serve(&food),
                other => {
                    self.hand.holding = other;
                    self.look(Mood::Tired, 2.5);
                    self.events.push(Event::Knocked);
                }
            },
            Deed::FromLips => {
                if self.hand.holding == Holding::Nothing
                    && let Some(c) = self.lips.take()
                {
                    self.hand.holding = Holding::Cigarette(c);
                }
            }
            Deed::ToLips => match std::mem::take(&mut self.hand.holding) {
                Holding::Cigarette(c) => {
                    if self.lips.replace(c).is_some() {
                        // There is only room for one.
                        self.drop_cigarette(Place::Lips);
                    }
                }
                other => self.hand.holding = other,
            },
            Deed::Tap => {
                self.events.push(Event::Tapped);
                let place = self.hand.at();
                let c = match &mut self.hand.holding {
                    Holding::Cigarette(c) => Some(c),
                    _ => self.lips.as_mut(),
                };
                if let Some(ash) = c.map(|c| std::mem::take(&mut c.ash)) {
                    let place = self.under(place);
                    self.ash_falls(ash, place);
                }
            }
            Deed::Throw => {
                if matches!(self.hand.holding, Holding::Cigarette(_)) {
                    self.hand.holding = Holding::Nothing;
                    self.events.push(Event::Threw);
                }
            }
            Deed::NewCigarette => {
                self.hand.holding = Holding::Cigarette(Cigarette::new());
                self.events.push(Event::NewCigarette);
            }
            Deed::Light => self.light(),
        }
    }

    /// Two flames, one gesture.
    fn light(&mut self) {
        let gas = self.burner.gas > 0.1;
        let Holding::Cigarette(c) = &mut self.hand.holding else {
            if self.burner.lit {
                self.events.push(Event::BurntHand);
                self.let_go();
            }
            return;
        };
        if self.burner.lit {
            if !c.lit && !c.is_spent() {
                c.lit = true;
                self.events.push(Event::CigaretteLit);
            }
        } else if c.lit && gas {
            self.burner.lit = true;
            self.events.push(Event::BurnerLit { by_cook: true });
        }
    }

    /// The hand opens, wherever it happens to be.
    fn let_go(&mut self) {
        let at = self.hand.at();
        match std::mem::take(&mut self.hand.holding) {
            Holding::Nothing => {}
            Holding::Ingredient { which, amount } => match at {
                Place::Wok | Place::Flame => {
                    self.wok.food.add(which as usize, amount);
                    self.events.push(Event::Added { which, amount });
                }
                // Back where it came from.
                Place::Rack(i) if i == which => {}
                _ => self.events.push(Event::Dropped {
                    what: Litter::Food,
                    place: self.under(at),
                }),
            },
            Holding::Dose(which) => {
                if matches!(at, Place::Wok | Place::Flame) {
                    let food = &mut self.wok.food;
                    let pot = [&mut food.oil, &mut food.salt, &mut food.soy];
                    *pot.into_iter().nth(which as usize).expect("three pots") += 1.0;
                    self.events.push(Event::Seasoned { which });
                } else if at != Place::Pot(which) {
                    self.events.push(Event::Dropped {
                        what: Litter::Dose,
                        place: self.under(at),
                    });
                }
            }
            Holding::Ticket(n) => {
                let place = self.under(at);
                match place {
                    Landing::Wok => {
                        self.wok.food.paper += 1;
                        self.tickets[n].place = TicketPlace::Lost;
                    }
                    Landing::Floor => self.tickets[n].place = TicketPlace::Lost,
                    Landing::Counter => self.lay_down(n),
                }
                self.events.push(Event::Dropped {
                    what: Litter::Ticket,
                    place,
                });
            }
            Holding::CleanPlate => self.break_plate(),
            Holding::Dish(food) => {
                if self.plate.is_none() && at == Place::PlateSpot {
                    self.plate = Some(food);
                } else {
                    self.break_plate();
                }
            }
            Holding::Cigarette(_) => self.drop_cigarette(at),
        }
    }

    fn drop_cigarette(&mut self, from: Place) {
        let place = self.under(from);
        if place == Landing::Wok {
            self.wok.food.butts += 1;
        }
        self.events.push(Event::Dropped {
            what: Litter::Cigarette,
            place,
        });
    }

    fn break_plate(&mut self) {
        self.mishaps.plates += 1;
        self.look(Mood::Alarmed, 3.0);
        self.events.push(Event::PlateBroke);
    }

    fn catch_pour(&mut self, poured: Poured) {
        match poured {
            Poured::Nothing => {}
            Poured::Beside(food) => {
                let amount = food.amount();
                match &mut self.plate {
                    Some(plate) if plate.amount() < PLATEFUL => plate.pour_in(food),
                    _ if amount > 0.0 => self.events.push(Event::Spilled { amount }),
                    _ => {}
                }
            }
            Poured::IntoFire(food) => {
                let amount = food.amount();
                if amount > 0.0 {
                    self.events.push(Event::Spilled { amount });
                    if self.rng.chance(amount * 0.5) {
                        self.burner.put_out(&mut self.events);
                    }
                }
            }
        }
    }

    // --- The other side of the hatch --------------------------------------------------------------

    fn look(&mut self, mood: Mood, seconds: f32) {
        self.worker.mood = mood;
        self.worker.mood_age = 0.0;
        self.worker.at_hatch = self.worker.at_hatch.max(seconds);
    }

    fn front_of_house(&mut self) {
        let now = self.time();
        self.worker.at_hatch = (self.worker.at_hatch - TICK).max(0.0);
        if self.worker.mood_age > 4.0 {
            self.worker.mood = Mood::Tired;
        }
        if self.wok.flare == Some(0.0) {
            self.look(Mood::Alarmed, 4.0);
        }

        // Both flames gone: she has to come round with a lighter.
        let ember = [self.lips.as_ref(), self.held_cigarette()];
        let any_fire = self.burner.lit || ember.into_iter().flatten().any(|c| c.lit);
        self.flameless = if any_fire { 0.0 } else { self.flameless + TICK };
        if self.flameless > NOTICE && self.worker.lighter.is_none() {
            self.worker.lighter = Some(0.0);
            self.mishaps.lighter += 1;
            self.events.push(Event::LighterFetched);
        }
        if let Some(t) = &mut self.worker.lighter {
            let before = *t;
            *t += TICK;
            if before < LIGHTER_CATCHES && *t >= LIGHTER_CATCHES && !self.burner.lit {
                self.burner.lit = true;
                self.burner.gas = self.burner.gas.max(0.3);
                self.events.push(Event::BurnerLit { by_cook: false });
            }
            if *t >= LIGHTER_ERRAND {
                self.worker.lighter = None;
            }
            // She cannot be in two places at once.
            return;
        }

        if let Some(Coming { mut ticket, .. }) = self.coming.pop_front_if(|c| c.at <= now) {
            ticket.came = now;
            self.tickets.push(ticket);
            self.worker.at_hatch = self.worker.at_hatch.max(4.5);
            self.events.push(Event::TicketCame {
                ticket: self.tickets.len() - 1,
            });
        }

        let patience = self.content.day.pay.patience;
        let late = self.tickets.iter().position(|t| {
            !t.chased
                && !t.is_complete()
                && t.place != TicketPlace::Spiked
                && now - t.came > patience
        });
        if let Some(n) = late {
            self.tickets[n].chased = true;
            self.look(Mood::Tired, 3.0);
            self.events.push(Event::Chased { ticket: n });
        }
    }

    fn held_cigarette(&self) -> Option<&Cigarette> {
        match &self.hand.holding {
            Holding::Cigarette(c) => Some(c),
            _ => None,
        }
    }

    /// She takes the plate and looks at it, which says all there is to say.
    fn serve(&mut self, food: &Food) {
        let content = self.content.clone();
        let now = self.time();
        let wanted = |t: &Ticket| !t.is_complete() && t.place != TicketPlace::Spiked;
        let mut best: Option<(usize, crate::Judgement)> = None;
        for (n, t) in self.tickets.iter().enumerate() {
            let dish = &content.dishes[t.dish];
            if wanted(t) && food.resembles(&content, dish) {
                let j = food.judge(&content, dish, t.note == Some(Note::NoScallion));
                // The oldest order that would be happy with it.
                if best.is_none_or(|(_, b)| j.quality > b.quality + 0.1) {
                    best = Some((n, j));
                }
            }
        }
        let Some((n, judgement)) = best else {
            self.mishaps.wrong += 1;
            let dirty = food.is_dirty();
            self.look(
                if dirty {
                    Mood::Disgusted
                } else {
                    Mood::Puzzled
                },
                4.0,
            );
            self.events.push(Event::Passed {
                verdict: Verdict::Wrong,
                quality: 0.0,
                ticket: None,
            });
            return;
        };
        let t = &mut self.tickets[n];
        t.served.push(Serving {
            quality: judgement.quality,
            verdict: judgement.verdict,
            waited: now - t.came,
        });
        self.look(
            match judgement.verdict {
                Verdict::Good => Mood::Content,
                Verdict::Fine => Mood::Tired,
                Verdict::Raw | Verdict::Wrong => Mood::Puzzled,
                Verdict::Burnt | Verdict::Filthy => Mood::Disgusted,
            },
            4.0,
        );
        self.events.push(Event::Passed {
            verdict: judgement.verdict,
            quality: judgement.quality,
            ticket: Some(n),
        });
    }

    /// For pictures and tests only: the cook suddenly wants a cigarette this much.
    pub fn set_craving(&mut self, craving: f32) {
        self.craving = craving.clamp(0.0, 1.0);
    }
}

/// Seconds for the hand to get from one place to another.
fn journey(from: Place, to: Place) -> f32 {
    if from == to {
        return 0.04;
    }
    match to {
        Place::Rack(_) | Place::Hatch | Place::PlateStack => 0.3,
        Place::Face | Place::Pack => 0.32,
        Place::Pot(_) | Place::Wok | Place::Flame | Place::Spike | Place::Lips => 0.24,
        Place::Rest | Place::Counter | Place::PlateSpot | Place::Ashtray => 0.2,
    }
}
