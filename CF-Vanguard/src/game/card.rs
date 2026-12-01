//! Card definitions and physical instances are distinct: clones preserve identity;
//! Player construction instantiates each deck copy independently.
use std::borrow::Cow;
use std::sync::atomic::{AtomicU64, Ordering};

/// Compare catalog names and printed references using their visible HTML symbols.
pub fn canonical_name(text: &str) -> Cow<'_, str> {
    if !text.contains('&') {
        return Cow::Borrowed(text);
    }
    let mut out = String::new();
    let mut tail = text;
    while let Some(index) = tail.find('&') {
        out.push_str(&tail[..index]);
        let rest = &tail[index + 1..];
        let named = [
            ("hearts;", '♥'),
            ("amp;", '&'),
            ("quot;", '"'),
            ("apos;", '\''),
            ("lt;", '<'),
            ("gt;", '>'),
        ]
        .into_iter()
        .find(|(key, _)| rest.starts_with(key));
        if let Some((key, ch)) = named {
            out.push(ch);
            tail = &rest[key.len()..];
            continue;
        }
        if let Some(number) = rest.strip_prefix('#') {
            let (radix, digits, prefix) = if number.starts_with(['x', 'X']) {
                (16, &number[1..], 2)
            } else {
                (10, number, 1)
            };
            let length = digits
                .bytes()
                .take_while(|b| {
                    if radix == 16 {
                        b.is_ascii_hexdigit()
                    } else {
                        b.is_ascii_digit()
                    }
                })
                .count();
            if let Some(ch) = u32::from_str_radix(&digits[..length], radix)
                .ok()
                .and_then(char::from_u32)
            {
                out.push(ch);
                let consumed = prefix
                    + length
                    + usize::from(rest.as_bytes().get(prefix + length) == Some(&b';'));
                tail = &rest[consumed..];
                continue;
            }
        }
        out.push('&');
        tail = rest;
    }
    out.push_str(tail);
    Cow::Owned(out)
}
pub fn name_eq(a: &str, b: &str) -> bool {
    canonical_name(a) == canonical_name(b)
}
pub fn name_contains(value: &str, fragment: &str) -> bool {
    canonical_name(value).contains(canonical_name(fragment).as_ref())
}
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
    pub zone_object_id: u64,
    pub bound_by: Option<u64>,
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
            zone_object_id: next_card_id(),
            bound_by: None,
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
            zone_object_id: next_card_id(),
            bound_by: None,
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
        card.zone_object_id = next_card_id();
        card.bound_by = None;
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
    pub battle_critical_bonus: i32,
    pub skip_next_stand: bool,
    pub intercept_disabled: bool,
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
            battle_critical_bonus: 0,
            skip_next_stand: false,
            intercept_disabled: false,
        }
    }

    pub fn critical(&self) -> i32 {
        1 + self.critical_bonus + self.battle_critical_bonus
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
    pub revealed: Vec<Card>,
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
            revealed: Vec::new(),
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
