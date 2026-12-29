//! Decides what can be heard, from what happens and from what the cook makes of it.

use crate::{Cue, Desk, Fx, Levels};
use wok_content::Note;
use wok_perception::{Break, Perception};
use wok_sim::{
    CATCHES, DOOR_OPENS, Event, LIGHTER_CATCHES, Landing, Litter, Phase, SMOKING, SWITCH, Sim,
    TICK, Verdict,
};

/// Where things are, in radians to the right of straight ahead.
const STOVE: f32 = 0.15;
const HATCH: f32 = -0.65;
const CLOCK: f32 = 0.0;
const PLATE: f32 = -0.7;

/// Footsteps on the way to the stove, and to the till.
const TO_THE_STOVE: [f32; 7] = [1.9, 2.5, 3.1, 3.75, 4.4, 5.0, 5.7];
const TO_THE_TILL: [f32; 5] = [2.0, 2.7, 3.4, 4.1, 4.9];

/// Follows the day and writes on the desk. Call [`step`](Self::step) once for each tick.
#[derive(Default)]
pub struct Score {
    /// Air held in the lungs, as smoke.
    smoke: f32,
    yaw: f32,
    luck: u32,
}

fn passes(now: f32, moment: f32) -> bool {
    now >= moment && now - TICK < moment
}

impl Score {
    fn side(&self, angle: f32) -> f32 {
        (angle - self.yaw).sin() * 0.75
    }

    /// No two footsteps are the same.
    fn vary(&mut self) -> f32 {
        self.luck = self
            .luck
            .wrapping_mul(1_664_525)
            .wrapping_add(1_013_904_223);
        0.94 + 0.12 * (self.luck >> 16) as f32 / 65_536.0
    }

    pub fn step(&mut self, desk: &mut Desk, sim: &Sim, mind: &Perception, events: &[Event]) {
        self.yaw = if sim.phase == Phase::Work {
            sim.gaze.yaw
        } else {
            0.0
        };
        desk.levels = self.levels(sim, mind);
        self.script(desk, sim, mind);
        for event in events {
            self.event(desk, sim, event);
        }

        // Breathing out after a drag.
        if sim.drag > 0.0 {
            self.smoke += sim.drag * TICK;
        } else {
            if self.smoke > 0.08 {
                let gain = (0.5 + self.smoke).min(1.4);
                self.own(desk, Fx::Exhale, gain);
            }
            self.smoke = 0.0;
        }
    }

    fn levels(&self, sim: &Sim, mind: &Perception) -> Levels {
        let senses = mind.senses();
        let wok = &sim.wok;
        let food = &wok.food;
        let heat = ((wok.heat - 0.2) / 0.9).clamp(0.0, 1.3);
        let amount = food.amount();
        // In the air it makes no sound at all.
        let touching = if wok.toss.is_some() { 0.06 } else { 1.0 };
        let there = 1.0 - (-1.3 * amount).exp();
        let oil = 0.12 * food.oil.min(1.0);
        let stopped = sim.phase == Phase::Closing || sim.phase == Phase::Over;
        let fading = if stopped {
            (1.0 - sim.time() / 1.2).max(0.0)
        } else {
            1.0
        };
        let waiting = sim
            .tickets
            .iter()
            .filter(|t| !t.is_complete())
            .count()
            .min(6) as f32;
        let bricked = mind.breaking().map_or(
            0.0,
            |(b, hold)| if b == Break::BrickHatch { hold } else { 0.0 },
        );
        Levels {
            roar: sim.burner.flame() * fading * 0.62,
            gas: if sim.burner.lit || sim.phase != Phase::Work {
                0.0
            } else {
                sim.burner.gas
            },
            blaze: wok.flare.map_or(0.0, |t| ((4.0 - t) / 1.5).clamp(0.0, 1.0)),
            sizzle: heat * (there + oil * (1.0 - there)) * touching * fading,
            dry: (food.done() / 1.3).clamp(0.0, 1.0),
            spit: food.scorch().min(1.0) * heat * touching * fading,
            ping: if amount < 0.05 {
                ((wok.heat - SMOKING) * 2.0).clamp(0.0, 1.0) * fading
            } else {
                0.0
            },
            hum: match sim.phase {
                Phase::WalkIn => (sim.time() - SWITCH - 1.2).clamp(0.0, 1.0),
                _ => 1.0,
            },
            drag: sim.drag,
            breath: senses.breathing,
            murmur: (0.25 + 0.12 * waiting) * (1.0 - bricked) * if stopped { 0.3 } else { 1.0 },
            tv: 0.0,
            dull: senses.dull,
            // The day that seems to begin again has the real one going on behind it.
            away: if mind.is(Break::WalkInAgain) {
                0.8
            } else {
                0.0
            },
            stove: self.side(STOVE),
            hatch: self.side(HATCH),
        }
    }

    fn put(&mut self, desk: &mut Desk, fx: Fx, gain: f32, angle: f32) {
        let speed = match fx {
            // These are always the same bell and the same clock.
            Fx::Bell | Fx::Tick | Fx::Tock | Fx::Cough => 1.0,
            _ => self.vary(),
        };
        desk.cues.push(Cue::Fx {
            fx,
            gain,
            speed,
            pan: self.side(angle),
            own: false,
        });
    }

    fn own(&mut self, desk: &mut Desk, fx: Fx, gain: f32) {
        desk.cues.push(Cue::Fx {
            fx,
            gain,
            speed: self.vary(),
            pan: 0.0,
            own: true,
        });
    }

    /// Remarks are dropped when there is too much to say. Orders are not.
    fn remark(&self, desk: &mut Desk, id: &str) {
        if desk.waiting < 2 {
            desk.cues.push(Cue::Say(id.into()));
        }
    }

    /// Sounds with a fixed place in the walk in and in the walk to the till, and the clock.
    fn script(&mut self, desk: &mut Desk, sim: &Sim, mind: &Perception) {
        let t = sim.time();
        let seems = mind.since(Break::WalkInAgain).map(|t| t + 0.5);
        let entering = match sim.phase {
            Phase::WalkIn => Some(t),
            _ => seems,
        };
        if let Some(t) = entering {
            if passes(t, DOOR_OPENS) {
                self.own(desk, Fx::Door, 1.0);
            }
            if passes(t, SWITCH) {
                self.own(desk, Fx::Switch, 1.0);
            }
            if TO_THE_STOVE.iter().any(|s| passes(t, *s)) {
                self.own(desk, Fx::Step, 0.8);
            }
        }
        match sim.phase {
            Phase::WalkIn if passes(t, 7.0) => self.remark(desk, "say_arrived"),
            Phase::WalkIn if passes(t, CATCHES - 1.3) => {
                self.put(desk, Fx::Tss, 0.12, STOVE);
            }
            Phase::Closing => {
                if TO_THE_TILL.iter().any(|s| passes(t, *s)) {
                    self.own(desk, Fx::Step, 0.8);
                }
                if passes(t, 9.0) {
                    self.remark(desk, "say_pay");
                }
                if passes(t, 17.6)
                    && let Some(slip) = &sim.payslip
                {
                    let id = if slip.is_good() {
                        "say_pay_good"
                    } else {
                        "say_pay_bad"
                    };
                    self.remark(desk, id);
                }
            }
            _ => {}
        }
        if sim.phase == Phase::WalkIn && t < SWITCH {
            return;
        }
        let whole = t.floor();
        if passes(t, whole) {
            let fx = if whole as i64 % 2 == 0 {
                Fx::Tick
            } else {
                Fx::Tock
            };
            self.put(desk, fx, 1.0, CLOCK);
        }
        // She tries it a few times first.
        if let Some(t) = sim.worker.lighter
            && [1.5, 1.0, 0.5, 0.0]
                .iter()
                .any(|early| passes(t, LIGHTER_CATCHES - early))
        {
            self.put(desk, Fx::LighterClick, 1.0, STOVE);
        }
    }

    fn event(&mut self, desk: &mut Desk, sim: &Sim, event: &Event) {
        let hot = (sim.wok.heat - 0.2).clamp(0.0, 1.0);
        match *event {
            Event::BurnerLit { .. } => self.put(desk, Fx::Catch, 1.0, STOVE),
            Event::BurnerOut => self.put(desk, Fx::BurnerOut, 1.0, STOVE),
            Event::Flare => {
                self.put(desk, Fx::Flare, 1.0, STOVE);
                self.remark(desk, "say_fire");
            }
            Event::WokDown => self.put(desk, Fx::WokDown, 0.7, STOVE),
            Event::Tossed { power, .. } => self.put(desk, Fx::Scrape, power.min(1.2), STOVE),
            Event::Landed { power, .. } => {
                let full = sim.wok.food.amount().min(3.0) / 3.0;
                self.put(
                    desk,
                    Fx::Landing,
                    (0.3 + 0.5 * full) * power.min(1.2),
                    STOVE,
                );
                self.put(desk, Fx::Tss, hot * (0.2 + 0.6 * full), STOVE);
            }
            Event::Spilled { amount } if amount > 0.03 => {
                self.put(desk, Fx::Splat, (0.4 + amount).min(1.0), STOVE);
            }
            Event::Spilled { .. } => {}
            Event::Added { amount, .. } => {
                self.put(desk, Fx::Splat, 0.4, STOVE);
                self.put(desk, Fx::Tss, hot * (0.5 + 0.4 * amount), STOVE);
            }
            Event::Seasoned { which } => {
                let fx = if which == 1 { Fx::Salt } else { Fx::Pour };
                self.put(desk, fx, 1.0, STOVE);
                self.put(desk, Fx::Tss, hot * 0.4, STOVE);
            }
            Event::Dropped { what, place } => {
                let fx = match (what, place) {
                    (Litter::Ticket, _) => Fx::Paper,
                    (Litter::Cigarette, Landing::Wok) => Fx::Snuffed,
                    (Litter::Cigarette, _) => Fx::Tap,
                    (Litter::Food | Litter::Dose, _) => Fx::Splat,
                };
                self.put(desk, fx, 1.0, PLATE);
            }
            Event::CigaretteLit => self.own(desk, Fx::Lit, 1.0),
            Event::CigaretteOut => self.own(desk, Fx::Snuffed, 0.6),
            // Ash makes no sound, which is the trouble with it.
            Event::AshFell { .. } => {}
            Event::Tapped => self.put(desk, Fx::Tap, 1.0, PLATE),
            Event::Coughed => self.own(desk, Fx::Cough, 1.0),
            Event::Threw => self.put(desk, Fx::Swish, 1.0, PLATE),
            Event::NewCigarette => self.put(desk, Fx::Rustle, 1.0, PLATE),
            Event::BurntHand => self.own(desk, Fx::Singe, 1.0),
            Event::TicketCame { ticket } => {
                self.put(desk, Fx::Bell, 1.0, HATCH);
                let t = &sim.tickets[ticket];
                let dish = &sim.content().dishes[t.dish].id;
                desk.cues.push(Cue::Say(format!("table_{}", t.table)));
                desk.cues.push(Cue::Say(format!("say_{dish}_{}", t.plates)));
                if t.note == Some(Note::NoScallion) {
                    desk.cues.push(Cue::Say("note_no_scallion".into()));
                }
            }
            Event::TookTicket { .. } => self.put(desk, Fx::Paper, 1.0, PLATE),
            Event::SpikedTicket { complete, .. } => {
                self.put(desk, Fx::Spike, 1.0, HATCH);
                if !complete {
                    self.remark(desk, "say_not_served");
                }
            }
            Event::SpikedNothing => self.put(desk, Fx::Thud, 1.0, HATCH),
            Event::PlateSet => self.put(desk, Fx::PlateSet, 1.0, PLATE),
            Event::PlateBroke => {
                self.put(desk, Fx::PlateBreak, 1.0, PLATE);
                self.remark(desk, "say_broken");
            }
            Event::Passed { verdict, .. } => {
                self.put(desk, Fx::PlateSlide, 1.0, HATCH);
                self.remark(
                    desk,
                    match verdict {
                        Verdict::Good => "say_good",
                        Verdict::Fine => "say_fine",
                        Verdict::Raw => "say_raw",
                        Verdict::Burnt => "say_burnt",
                        Verdict::Filthy => "say_filth",
                        Verdict::Wrong => "say_wrong",
                    },
                );
            }
            Event::Knocked => self.put(desk, Fx::Thud, 1.0, HATCH),
            Event::Chased { .. } => {
                self.put(desk, Fx::Knock, 1.0, HATCH);
                self.remark(desk, "say_waiting");
            }
            Event::LighterFetched => self.remark(desk, "say_out_again"),
            Event::Closed => self.remark(desk, "say_closing"),
            Event::NoteLaid { .. } => self.put(desk, Fx::Banknote, 1.0, 0.0),
            Event::Paid { .. } => {}
        }
    }
}
