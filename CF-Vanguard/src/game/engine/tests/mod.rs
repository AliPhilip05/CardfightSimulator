//! Shared fixtures for tests regression tests.

use super::*;
use crate::story::CHAPTERS;

pub(super) fn card(name: &'static str, grade: u8, power: i32, shield: i32) -> Card {
    Card::unit(name, "Royal Paladin", grade, power, shield)
}

pub(super) fn unit(name: &'static str, grade: u8, power: i32, shield: i32) -> Option<Unit> {
    Some(Unit::new(card(name, grade, power, shield)))
}

pub(super) fn battle() -> MatchGame {
    let mut game = MatchGame::new(CHAPTERS[0]);
    let deck = vec![Card::trigger("Deck card", "Other Clan", Trigger::Stand); 10];
    game.player = Player::new("You", deck.clone());
    game.cpu = Player::new("Opponent", deck);
    game.player.vanguard = unit("Your Vanguard", 2, 10000, 5000);
    game.cpu.vanguard = unit("Opposing Vanguard", 2, 10000, 5000);
    game.phase = Phase::Battle;
    game.turn = 2;
    game
}

pub(super) fn finish_attack(game: &mut MatchGame) {
    for _ in 0..80 {
        if game.pending_attack.is_none() {
            return;
        }
        if let Some((part, _)) = game.trigger_decision() {
            if part == TriggerPart::Heal {
                assert!(game.choose_trigger_damage(0));
            } else {
                let target = if part == TriggerPart::Stand {
                    AttackUnit::Rear(1)
                } else {
                    AttackUnit::Vanguard
                };
                assert!(game.choose_trigger_unit(target));
            }
        } else {
            game.resolve_pending_attack();
        }
    }
    panic!("attack failed to complete");
}

mod attacks_and_guards;
mod field_actions;
mod triggers_and_setup;
