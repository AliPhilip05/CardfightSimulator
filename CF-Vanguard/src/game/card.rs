//! Card definitions and physical instances are distinct: clones preserve identity;
//! Player construction instantiates each deck copy independently.
use std::sync::atomic::{AtomicU64, Ordering};
static NEXT_CARD_ID: AtomicU64 = AtomicU64::new(1);
pub fn next_card_id() -> u64 {
    NEXT_CARD_ID.fetch_add(1, Ordering::Relaxed)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Trigger {
    None,
    Critical,
    Draw,
    Stand,
    Heal,
}

#[derive(Clone, Debug)]
pub struct Card {
    pub instance_id: u64,
    pub definition_id: Option<&'static str>,
    pub name: &'static str,
    pub clan: &'static str,
    pub grade: u8,
    pub power: i32,
    pub shield: i32,
    pub trigger: Trigger,
    pub break_ride: bool,
    pub limit_break: bool,
}

impl Card {
    pub fn unit(
        name: &'static str,
        clan: &'static str,
        grade: u8,
        power: i32,
        shield: i32,
    ) -> Self {
        Self {
            instance_id: next_card_id(),
            definition_id: None,
            name,
            clan,
            grade,
            power,
            shield,
            trigger: Trigger::None,
            break_ride: false,
            limit_break: false,
        }
    }

    pub fn trigger(name: &'static str, clan: &'static str, kind: Trigger) -> Self {
        Self {
            instance_id: next_card_id(),
            definition_id: None,
            name,
            clan,
            grade: 0,
            power: 5000,
            shield: if kind == Trigger::Draw { 5000 } else { 10000 },
            trigger: kind,
            break_ride: false,
            limit_break: false,
        }
    }

    pub fn instantiate(&self) -> Self {
        let mut card = self.clone();
        card.instance_id = next_card_id();
        card
    }
    pub fn art_key(&self) -> String {
        self.definition_id
            .map_or_else(|| self.name.to_owned(), |id| format!("printing:{id}"))
    }
    pub fn is_trigger(&self) -> bool {
        self.trigger != Trigger::None
    }
}

#[derive(Clone, Debug)]
pub struct Unit {
    pub object_id: u64,
    pub card: Card,
    pub rested: bool,
    pub power_bonus: i32,
    pub critical_bonus: i32,
    pub locked: bool,
    pub used_abilities: Vec<String>,
    pub granted_abilities: Vec<super::effects::GrantedAbility>,
    pub restand_on_rear_hit: bool,
    pub twin_drive_disabled: bool,
    pub restraint_disabled: bool,
    pub battle_power_bonus: i32,
}

impl Unit {
    pub fn new(card: Card) -> Self {
        Self {
            object_id: next_card_id(),
            card,
            rested: false,
            power_bonus: 0,
            critical_bonus: 0,
            locked: false,
            used_abilities: Vec::new(),
            granted_abilities: Vec::new(),
            restand_on_rear_hit: false,
            twin_drive_disabled: false,
            restraint_disabled: false,
            battle_power_bonus: 0,
        }
    }

    pub fn critical(&self) -> i32 {
        1 + self.critical_bonus
    }

    pub fn power(&self) -> i32 {
        self.card.power + self.power_bonus + self.battle_power_bonus
    }
}

#[derive(Clone, Debug)]
pub struct DamageCard {
    pub card: Card,
    pub face_up: bool,
}

#[derive(Clone, Debug)]
pub struct Player {
    pub name: String,
    pub deck: Vec<Card>,
    pub hand: Vec<Card>,
    pub vanguard: Option<Unit>,
    /// Slots: left-back, left-front, center-back, right-front, right-back.
    pub rear: Vec<Option<Unit>>,
    pub damage: Vec<DamageCard>,
    pub soul: Vec<Card>,
    pub drop_zone: Vec<Card>,
    pub bind: Vec<Card>,
    /// Owns the currently revealed card; PendingAttack retains only its display snapshot.
    pub check_zone: Option<Card>,
    pub last_check: Option<String>,
    pub deck_out: bool,
}

impl Player {
    pub fn new(name: impl Into<String>, deck: Vec<Card>) -> Self {
        Self {
            name: name.into(),
            deck: deck.iter().map(Card::instantiate).collect(),
            hand: Vec::new(),
            vanguard: None,
            rear: vec![None; 5],
            damage: Vec::new(),
            soul: Vec::new(),
            drop_zone: Vec::new(),
            bind: Vec::new(),
            check_zone: None,
            last_check: None,
            deck_out: false,
        }
    }

    pub fn draw(&mut self) -> Option<Card> {
        let card = self.deck.pop();
        self.deck_out = self.deck.is_empty();
        card
    }

    pub fn draw_to_hand(&mut self) {
        if let Some(card) = self.draw() {
            self.hand.push(card);
        }
    }

    pub fn grade(&self) -> u8 {
        self.vanguard.as_ref().map_or(0, |unit| unit.card.grade)
    }

    pub fn face_up_damage(&self) -> usize {
        self.damage.iter().filter(|card| card.face_up).count()
    }

    #[cfg(test)]
    pub fn vanguard_power(&self) -> i32 {
        self.vanguard.as_ref().map_or(0, Unit::power)
    }
}
