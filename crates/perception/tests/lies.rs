use std::sync::Arc;
use wok_content::Content;
use wok_perception::{Allowed, BREAKING, Break, FADE, Perception, Senses};
use wok_sim::{Phase, Sim, bot::*};

fn sim(seed: u64) -> Sim {
    Sim::new(Arc::new(Content::bundled()), seed)
}

/// Two identical days, one of them watched by a mind that is coming apart.
#[test]
fn breaks_never_change_what_is_really_there() {
    let (mut plain, mut watched) = (sim(3), sim(3));
    let (mut a, mut b) = (Bot::new(Skill::Poor, 3), Bot::new(Skill::Poor, 3));
    let mut mind = Perception::new(3);
    let mut tick = 0usize;
    while plain.phase != Phase::Over {
        let (ia, ib) = (a.think(&plain), b.think(&watched));
        assert_eq!(plain.step(&ia), watched.step(&ib));
        mind.step(&watched);
        if watched.phase == Phase::Work && tick.is_multiple_of(150) {
            mind.start(Break::ALL[tick / 150 % Break::ALL.len()], &watched);
        }
        let _ = (
            mind.senses(),
            mind.clock(&watched),
            mind.read("番茄炒蛋", &['饭'], 1),
        );
        if tick.is_multiple_of(50) {
            assert_eq!(plain.fingerprint(), watched.fingerprint(), "tick {tick}");
        }
        tick += 1;
    }
    assert_eq!(plain.payslip, watched.payslip);
}

#[test]
fn stages_come_in_order_and_smoke_brings_the_world_back() {
    let mut s = sim(1);
    let mut mind = Perception::new(1);
    let mut bot = Bot::new(Skill::Absent, 1);
    run_until(&mut s, &mut bot, |s, _| s.phase == Phase::Work);
    let mut feel = |craving: f32, seconds: u32| {
        for _ in 0..seconds * 50 {
            s.set_craving(craving);
            mind.step(&s);
        }
        (mind.senses(), mind.breaking().is_some())
    };
    assert_eq!(feel(0.1, 5), (Senses::default(), false));
    let (one, _) = feel(0.5, 5);
    assert!(one.tremor > 0.0 && one.dull > 0.0 && one.swim == 0.0);
    let (two, broken) = feel(0.75, 5);
    assert!(two.tremor > one.tremor && two.swim > 0.0 && two.colors > 0.0 && !broken);
    assert!(feel(0.95, 5).1, "reality should have given way by now");
    assert_eq!(feel(0.1, 5), (Senses::default(), false));
}

#[test]
fn each_effect_can_be_turned_off() {
    let mut s = sim(1);
    run_until(&mut s, &mut Bot::new(Skill::Absent, 1), |s, _| {
        s.phase == Phase::Work
    });
    let mut mind = Perception::new(1);
    mind.allowed = Allowed {
        tremor: false,
        dulling: false,
        swimming: false,
        colors: false,
        doubling: false,
        breaks: false,
    };
    for _ in 0..2000 {
        s.set_craving(1.0);
        mind.step(&s);
        let x = mind.senses();
        assert_eq!(x.tremor + x.dull + x.swim + x.colors + x.double, 0.0);
        assert!(mind.breaking().is_none());
    }
}

/// Nothing may flash more than three times in any second. Everything that covers the picture
/// follows the hold of a break, which takes `FADE` to rise and as long to fall.
#[test]
fn nothing_flashes() {
    const { assert!(FADE > 1.0 / 3.0) };
    let mut s = sim(1);
    run_until(&mut s, &mut Bot::new(Skill::Absent, 1), |s, _| {
        s.phase == Phase::Work
    });
    let mut mind = Perception::new(9);
    let mut before = 0.0;
    for i in 0..30_000 {
        // Craving that jumps about as unkindly as possible.
        s.set_craving(if i / 40 % 2 == 0 { 1.0 } else { BREAKING - 0.3 });
        mind.step(&s);
        let hold = mind.breaking().map_or(0.0, |(_, h)| h);
        assert!(
            (hold - before).abs() < 0.06,
            "jumped from {before} to {hold}"
        );
        before = hold;
    }
}

#[test]
fn scrambled_tickets_use_real_characters() {
    let mut s = sim(1);
    run_until(&mut s, &mut Bot::new(Skill::Absent, 1), |s, _| {
        s.phase == Phase::Work
    });
    let mut mind = Perception::new(1);
    assert_eq!(mind.read("蛋炒饭", &['葱'], 0), "蛋炒饭");
    mind.start(Break::Scramble, &s);
    for salt in 0..20 {
        let seen = mind.read("蛋炒饭", &['葱'], salt);
        assert_eq!(seen.chars().count(), 3);
        assert!(seen.chars().all(|c| "蛋炒饭葱".contains(c)));
    }
}
