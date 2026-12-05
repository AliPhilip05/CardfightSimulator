use super::*;
use crate::game::card::Card;

fn reveal(sequence: u64, trigger: Trigger) -> CheckReveal {
    CheckReveal {
        sequence,
        kind: CheckKind::Drive,
        cpu: false,
        card: Card::trigger("Repeated card", "Royal Paladin", trigger),
        trigger_active: trigger != Trigger::None,
        check_triggers: true,
        triggers_nullified: false,
        secondary_available: true,
    }
}

#[test]
fn effect_reveals_use_normal_timing_and_never_present_a_trigger_activation() {
    let mut event = reveal(1, Trigger::Critical);
    event.check_triggers = false;
    event.trigger_active = false;
    event.secondary_available = false;
    assert_eq!(duration(&event), NORMAL_SECONDS);
    assert_eq!(secondary_label(&event), "NO TRIGGER CHECK");
}
#[test]
fn identical_consecutive_checks_replay_once_per_sequence() {
    let mut animation = CheckAnimation::default();
    animation.observe(Some(&reveal(1, Trigger::Critical)), 10.0);
    assert!(animation.active(11.0));
    animation.observe(Some(&reveal(1, Trigger::Critical)), 12.0);
    assert!(!animation.active(13.0));
    animation.observe(Some(&reveal(2, Trigger::Critical)), 13.0);
    assert!(animation.active(13.0));
    assert_eq!(animation.started, 13.0);
}

#[test]
fn reveals_hold_resolution_until_the_full_cutin_finishes() {
    let mut animation = CheckAnimation::default();
    animation.observe(Some(&reveal(1, Trigger::None)), 0.0);
    assert!(animation.active(NORMAL_SECONDS - 0.001));
    assert!(!animation.active(NORMAL_SECONDS));
    animation.observe(Some(&reveal(2, Trigger::Heal)), 10.0);
    assert!(animation.active(10.0 + TRIGGER_SECONDS - 0.001));
    assert!(!animation.active(10.0 + TRIGGER_SECONDS));
}

#[test]
fn trigger_copy_respects_clan_and_secondary_conditions() {
    let mut event = reveal(1, Trigger::Heal);
    assert_eq!(secondary_label(&event), "CHOOSE 1 DAMAGE TO HEAL");
    event.cpu = true;
    assert_eq!(secondary_label(&event), "HEAL 1 DAMAGE");
    event.secondary_available = false;
    assert_eq!(secondary_label(&event), "HEAL CONDITION NOT MET");
    event.trigger_active = false;
    assert_eq!(secondary_label(&event), "NO MATCHING CLAN");
    let mut draw = reveal(2, Trigger::Draw);
    draw.secondary_available = false;
    assert_eq!(secondary_label(&draw), "NO CARD TO DRAW");
    for kind in [
        Trigger::Critical,
        Trigger::Draw,
        Trigger::Stand,
        Trigger::Heal,
    ] {
        assert!(trigger_title(kind).ends_with("TRIGGER"));
    }
}

#[test]
fn cutin_identity_uses_the_checking_fighter_not_the_attacker() {
    let mut game = MatchGame::new(crate::story::CHAPTERS[3]);
    assert_eq!(checking_fighter(&game, false), "Aichi Sendou");
    assert_eq!(checking_fighter(&game, true), "Ren Suzugamori");
    game.player.name = "Toshiki Kai".into();
    game.cpu.name = "Reversed Asaka Narumi".into();
    assert_eq!(checking_fighter(&game, false), "Toshiki Kai");
    assert_eq!(checking_fighter(&game, true), "Reversed Asaka Narumi");
}
