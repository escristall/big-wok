use std::sync::Arc;
use wok_content::Content;
use wok_sim::{bot::*, *};

fn content() -> Arc<Content> {
    Arc::new(Content::bundled())
}

/// A sim in which the cook has just lit the burner.
fn at_work(seed: u64) -> Sim {
    let mut sim = Sim::new(content(), seed);
    while sim.phase != Phase::Work {
        sim.step(&Intent::default());
    }
    sim
}

/// Holds an intent for some seconds.
fn hold(sim: &mut Sim, seconds: f32, intent: &Intent) -> Vec<Event> {
    let mut all = Vec::new();
    let mut intent = *intent;
    for _ in 0..(seconds / TICK).round() as u32 {
        all.extend(sim.step(&intent));
        intent.left = None;
        intent.wok.flick = 0.0;
    }
    all
}

fn errand(sim: &mut Sim, e: Errand) -> Vec<Event> {
    let intent = Intent {
        left: Some(e),
        head: sim.gaze,
        ..Intent::default()
    };
    let mut all = sim.step(&intent);
    while !sim.hand.is_idle() {
        all.extend(sim.step(&Intent {
            head: sim.gaze,
            ..Intent::default()
        }));
    }
    all
}

fn day(skill: Skill, seed: u64) -> Sim {
    let mut sim = Sim::new(content(), seed);
    run_until(&mut sim, &mut Bot::new(skill, seed), |_, _| false);
    assert_eq!(sim.phase, Phase::Over);
    sim
}

fn paid(sim: &Sim) -> u32 {
    sim.payslip.as_ref().unwrap().total
}

#[test]
fn same_seed_same_day() {
    let run = |seed| {
        let mut sim = Sim::new(content(), seed);
        let mut bot = Bot::new(Skill::Masher, 5);
        let mut events = Vec::new();
        run_until(&mut sim, &mut bot, |_, e| {
            events.extend_from_slice(e);
            false
        });
        (events, sim.fingerprint())
    };
    assert_eq!(run(4), run(4));
    assert_ne!(run(4).1, run(5).1);
}

#[test]
fn somebody_who_knows_the_job_has_a_good_day() {
    for seed in 0..20 {
        let sim = day(Skill::Good, seed);
        let wanted: u32 = sim.tickets.iter().map(|t| t.plates).sum();
        let served = sim
            .tickets
            .iter()
            .map(|t| t.served.len() as u32)
            .sum::<u32>();
        assert_eq!(served, wanted, "seed {seed}");
        assert_eq!(sim.mishaps, Mishaps::default(), "seed {seed}");
        assert!(paid(&sim) > 180, "seed {seed}: {}", paid(&sim));
    }
}

#[test]
fn better_days_pay_clearly_better() {
    let average = |skill| (0..20).map(|s| paid(&day(skill, s))).sum::<u32>() / 20;
    let (good, poor, awful) = (
        average(Skill::Good),
        average(Skill::Poor),
        average(Skill::Masher),
    );
    assert!(good > 2 * poor, "good {good}, poor {poor}");
    assert!(poor > 3 * awful, "poor {poor}, awful {awful}");
    assert!(
        awful >= content().day.pay.least,
        "even the worst day earns something"
    );
}

#[test]
fn ash_falls_into_the_food_or_onto_the_floor() {
    // Flicking the one between the lips drops its ash wherever the head is.
    for (yaw, place) in [(0.0, Landing::Wok), (-1.2, Landing::Floor)] {
        let mut sim = at_work(1);
        // Slowly, or the turn itself shakes it off.
        for i in 0..100 {
            let yaw = yaw * i as f32 / 99.0;
            sim.step(&Intent {
                head: Gaze { yaw, pitch: 0.0 },
                ..Intent::default()
            });
        }
        sim.lips.as_mut().unwrap().ash = 0.09;
        let events = errand(&mut sim, Errand::TapAsh);
        let fell = |e: &Event| matches!(e, Event::AshFell { place: p, amount } if *p == place && *amount > 0.05);
        assert!(events.iter().any(fell), "{events:?}");
        assert_eq!(sim.wok.food.is_dirty(), place == Landing::Wok);
    }
}

#[test]
fn ash_in_a_dish_is_noticed_and_costs_money() {
    let content = content();
    let dish = &content.dishes[content.dish("tomato_egg")];
    let mut food = Food::default();
    for (id, amount) in &dish.parts {
        food.add(content.ingredient(id), *amount);
    }
    for p in &mut food.parts {
        p.done = 1.0;
    }
    (food.oil, food.salt) = (1.0, 1.0);
    let clean = food.judge(&content, dish, false);
    assert_eq!(clean.verdict, Verdict::Good);
    food.ash = 0.1;
    let dirty = food.judge(&content, dish, false);
    assert_eq!(dirty.verdict, Verdict::Filthy);
    assert!(dirty.quality < clean.quality - 0.2);
}

#[test]
fn a_hard_drag_shakes_ash_loose_more_than_a_gentle_one() {
    let falls = |strength: f32| {
        let mut fell = 0;
        for seed in 0..60 {
            let mut sim = at_work(seed);
            sim.lips.as_mut().unwrap().ash = 0.12;
            let events = hold(
                &mut sim,
                1.5,
                &Intent {
                    drag: strength,
                    ..Intent::default()
                },
            );
            fell += u32::from(events.iter().any(|e| matches!(e, Event::AshFell { .. })));
        }
        fell
    };
    let (gentle, hard) = (falls(0.3), falls(1.0));
    assert!(hard > gentle + 10, "gentle {gentle}, hard {hard}");
}

#[test]
fn dragging_brings_relief_and_not_smoking_does_not() {
    let mut sim = at_work(1);
    sim.set_craving(0.6);
    hold(
        &mut sim,
        1.5,
        &Intent {
            drag: 0.3,
            ..Intent::default()
        },
    );
    let gentle = sim.craving;
    sim.set_craving(0.6);
    hold(
        &mut sim,
        1.5,
        &Intent {
            drag: 1.0,
            ..Intent::default()
        },
    );
    assert!(gentle < 0.6 && sim.craving < gentle);
    sim.lips = None;
    let before = sim.craving;
    hold(&mut sim, 20.0, &Intent::default());
    assert!(sim.craving > before + 0.2);
}

#[test]
fn the_cigarette_relights_the_burner() {
    let mut sim = at_work(1);
    let events = hold(
        &mut sim,
        1.0,
        &Intent {
            knee: -1.0,
            ..Intent::default()
        },
    );
    assert!(events.contains(&Event::BurnerOut) && !sim.burner.lit);
    hold(&mut sim, 1.0, &Intent::default());
    errand(&mut sim, Errand::TakeCigarette);
    let events = errand(&mut sim, Errand::Light);
    assert!(events.contains(&Event::BurnerLit { by_cook: true }));
    assert!(sim.burner.lit);
    errand(&mut sim, Errand::ReturnCigarette);
    assert!(sim.lips.as_ref().unwrap().lit);
    assert_eq!(sim.mishaps.lighter, 0);
}

#[test]
fn a_new_cigarette_is_lit_from_the_burner() {
    let mut sim = at_work(1);
    sim.lips = None;
    errand(&mut sim, Errand::NewCigarette);
    let events = errand(&mut sim, Errand::Light);
    assert!(events.contains(&Event::CigaretteLit));
    errand(&mut sim, Errand::ReturnCigarette);
    assert!(sim.lips.unwrap().lit);
}

#[test]
fn with_both_flames_out_she_brings_a_lighter_and_the_day_goes_on() {
    let mut sim = at_work(1);
    sim.lips = None;
    hold(
        &mut sim,
        1.0,
        &Intent {
            knee: -1.0,
            ..Intent::default()
        },
    );
    assert!(!sim.burner.lit);
    // Holding an unlit cigarette to a dead burner does nothing.
    errand(&mut sim, Errand::NewCigarette);
    errand(&mut sim, Errand::Light);
    assert!(!sim.burner.lit);
    let events = hold(&mut sim, 20.0, &Intent::default());
    assert!(events.contains(&Event::LighterFetched));
    assert!(events.contains(&Event::BurnerLit { by_cook: false }));
    assert!(sim.burner.lit);
    assert_eq!(sim.mishaps.lighter, 1);
    errand(&mut sim, Errand::Light);
    assert!(matches!(&sim.hand.holding, Holding::Cigarette(c) if c.lit));
    assert_eq!(sim.phase, Phase::Work);
}

#[test]
fn needing_the_lighter_costs_money() {
    let mut without = Sim::new(content(), 2);
    let mut with = without.clone();
    with.mishaps.lighter = 2;
    for sim in [&mut without, &mut with] {
        run_until(sim, &mut Bot::new(Skill::Good, 2), |_, _| false);
    }
    assert!(paid(&with) + 40 < paid(&without));
}

#[test]
fn reaching_for_cabbage_with_a_cigarette_in_the_hand_drops_the_cigarette() {
    let mut sim = at_work(1);
    errand(&mut sim, Errand::TakeCigarette);
    // On its way to the flame, over the wok.
    sim.step(&Intent {
        left: Some(Errand::Light),
        ..Intent::default()
    });
    hold(&mut sim, 0.3, &Intent::default());
    let events = errand(&mut sim, Errand::Ingredient(6));
    assert!(events.contains(&Event::Dropped {
        what: Litter::Cigarette,
        place: Landing::Wok,
    }));
    assert_eq!(sim.wok.food.butts, 1);
    assert!(
        sim.wok.food.parts[6].amount > 0.5,
        "and the cabbage follows it"
    );
}

fn full_wok(sim: &mut Sim) {
    for i in [0, 1] {
        sim.wok.food.add(i, 1.0);
    }
    sim.wok.food.oil = 1.0;
}

#[test]
fn food_that_sits_still_burns_and_food_that_is_tossed_does_not() {
    let cook = |every: f32| {
        let mut sim = at_work(1);
        full_wok(&mut sim);
        let mut t = 0.0;
        for _ in 0..(12.0 / TICK) as u32 {
            t += TICK;
            let flick = if t >= every {
                t = 0.0;
                0.5
            } else {
                0.0
            };
            let wok = WokHand {
                flick,
                ..WokHand::default()
            };
            sim.step(&Intent {
                knee: 1.0,
                wok,
                ..Intent::default()
            });
        }
        sim.wok.food
    };
    let (tossed, still) = (cook(1.5), cook(99.0));
    assert!(tossed.scorch() < 0.05 && tossed.done() > 0.7, "{tossed:?}");
    assert!(still.scorch() > 0.45, "{still:?}");
}

#[test]
fn tossing_too_hard_throws_food_out() {
    let left = |flick| {
        let mut sim = at_work(1);
        full_wok(&mut sim);
        let wok = WokHand {
            flick,
            ..WokHand::default()
        };
        hold(
            &mut sim,
            1.5,
            &Intent {
                wok,
                ..Intent::default()
            },
        );
        sim.wok.food.amount()
    };
    assert_eq!(left(0.6), 2.0);
    assert!(left(1.3) < 1.8);
}

#[test]
fn an_empty_wok_over_a_high_flame_flares_up() {
    let mut sim = at_work(1);
    let events = hold(
        &mut sim,
        25.0,
        &Intent {
            knee: 1.0,
            ..Intent::default()
        },
    );
    assert!(events.contains(&Event::Flare));
    let mut calm = at_work(1);
    let events = hold(&mut calm, 60.0, &Intent::default());
    assert!(!events.contains(&Event::Flare), "a resting lever is safe");
}

#[test]
fn pouring_needs_a_lifted_wok_and_a_plate() {
    let pour = |lift: f32, plate: bool| {
        let mut sim = at_work(1);
        full_wok(&mut sim);
        if plate {
            sim.plate = Some(Food::default());
        }
        let up = WokHand {
            lift,
            ..WokHand::default()
        };
        hold(
            &mut sim,
            0.5,
            &Intent {
                wok: up,
                ..Intent::default()
            },
        );
        let over = WokHand { tilt: 1.0, ..up };
        let events = hold(
            &mut sim,
            3.0,
            &Intent {
                wok: over,
                ..Intent::default()
            },
        );
        let spilled = events.iter().any(|e| matches!(e, Event::Spilled { .. }));
        (sim.plate.map_or(0.0, |p| p.amount()), spilled)
    };
    assert!(pour(0.8, true).0 > 1.9);
    assert_eq!(pour(0.8, false), (0.0, true));
    assert_eq!(pour(0.0, true), (0.0, true));
}

#[test]
fn spiking_the_wrong_ticket_loses_the_order() {
    let mut sim = at_work(1);
    while sim.tickets.is_empty() {
        sim.step(&Intent::default());
    }
    errand(&mut sim, Errand::TakeTicket);
    let events = errand(&mut sim, Errand::SpikeTicket);
    assert!(events.contains(&Event::SpikedTicket {
        ticket: 0,
        complete: false
    }));
    assert_eq!(sim.tickets[0].place, TicketPlace::Spiked);
}

#[test]
fn putting_a_ticket_down_and_taking_again_goes_through_the_row() {
    let mut sim = at_work(1);
    while sim.tickets.len() < 3 {
        sim.step(&Intent::default());
    }
    for _ in 0..3 {
        errand(&mut sim, Errand::TakeTicket);
        errand(&mut sim, Errand::TakeTicket);
    }
    let mut seen = Vec::new();
    for _ in 0..3 {
        errand(&mut sim, Errand::TakeTicket);
        if let Holding::Ticket(n) = sim.hand.holding {
            seen.push(n);
        }
        errand(&mut sim, Errand::TakeTicket);
    }
    assert_eq!(seen, [0, 1, 2]);
}

#[test]
fn a_recorded_day_plays_back_the_same() {
    let mut sim = Sim::new(content(), 8);
    let mut bot = Bot::new(Skill::Poor, 8);
    let mut tape = Tape::new(8);
    let mut tick = 0;
    while sim.phase != Phase::Over {
        let intent = bot.think(&sim);
        tape.record(tick, &intent);
        sim.step(&intent);
        tick += 1;
    }
    // Through a file and back, as the game does it.
    let tape: Tape = ron::from_str(&ron::to_string(&tape).unwrap()).unwrap();
    let mut again = Sim::new(content(), tape.seed);
    let mut player = tape.player();
    while again.phase != Phase::Over {
        let intent = player.think(&again);
        again.step(&intent);
    }
    assert_eq!(sim.fingerprint(), again.fingerprint());
}
