//! Local observations of the player's decks and decisions. In-progress games count too.

use super::card::{Card, Trigger};
use super::deck_editor::saved_deck_path;
use super::engine::{AttackUnit, TriggerPart};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

const VERSION: u8 = 1;
const DECK_SIZE: usize = 50;
static TEMP_SEQUENCE: AtomicU64 = AtomicU64::new(0);

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Circle {
    Vanguard,
    Rear(usize),
}

impl From<AttackUnit> for Circle {
    fn from(unit: AttackUnit) -> Self {
        match unit {
            AttackUnit::Vanguard => Self::Vanguard,
            AttackUnit::Rear(slot) => Self::Rear(slot),
        }
    }
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum TriggerChoice {
    Power,
    Critical,
    Stand,
    Heal,
    Draw,
}

impl From<TriggerPart> for TriggerChoice {
    fn from(part: TriggerPart) -> Self {
        match part {
            TriggerPart::Power => Self::Power,
            TriggerPart::Critical => Self::Critical,
            TriggerPart::Stand => Self::Stand,
            TriggerPart::Heal => Self::Heal,
            TriggerPart::Draw => Self::Draw,
        }
    }
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum CardTrigger {
    None,
    Critical,
    Draw,
    Stand,
    Heal,
}

impl From<Trigger> for CardTrigger {
    fn from(trigger: Trigger) -> Self {
        match trigger {
            Trigger::None => Self::None,
            Trigger::Critical => Self::Critical,
            Trigger::Draw => Self::Draw,
            Trigger::Stand => Self::Stand,
            Trigger::Heal => Self::Heal,
        }
    }
}

impl From<CardTrigger> for Trigger {
    fn from(trigger: CardTrigger) -> Self {
        match trigger {
            CardTrigger::None => Self::None,
            CardTrigger::Critical => Self::Critical,
            CardTrigger::Draw => Self::Draw,
            CardTrigger::Stand => Self::Stand,
            CardTrigger::Heal => Self::Heal,
        }
    }
}

#[derive(Clone, Debug, Deserialize, Eq, Ord, PartialEq, PartialOrd, Serialize)]
pub struct CardSnapshot {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub definition_id: Option<String>,
    pub name: String,
    pub clan: String,
    pub grade: u8,
    pub power: i32,
    pub shield: i32,
    pub trigger: CardTrigger,
    #[serde(default, skip_serializing_if = "is_false")]
    pub break_ride: bool,
    #[serde(default, skip_serializing_if = "is_false")]
    pub limit_break: bool,
}

impl From<&Card> for CardSnapshot {
    fn from(card: &Card) -> Self {
        Self {
            definition_id: card.definition_id.map(str::to_owned),
            name: card.name.into(),
            clan: card.clan.into(),
            grade: card.grade,
            power: card.power,
            shield: card.shield,
            trigger: card.trigger.into(),
            break_ride: card.break_ride,
            limit_break: card.limit_break,
        }
    }
}

impl CardSnapshot {
    fn restore(&self, name: &'static str, clan: &'static str) -> Card {
        Card {
            instance_id: crate::game::card::next_card_id(),
            zone_object_id: crate::game::card::next_card_id(),
            bound_by: None,
            definition_id: self
                .definition_id
                .as_ref()
                .map(|id| &*Box::leak(id.clone().into_boxed_str())),
            name,
            clan,
            grade: self.grade,
            power: self.power,
            shield: self.shield,
            trigger: self.trigger.into(),
            break_ride: self.break_ride,
            limit_break: self.limit_break,
        }
    }
}

fn is_false(value: &bool) -> bool {
    !value
}

#[derive(Clone, Debug, Deserialize, Eq, Ord, PartialEq, PartialOrd, Serialize)]
pub struct DeckEntry {
    pub card: CardSnapshot,
    pub count: u8,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct DeckSnapshot {
    pub name: String,
    pub clan: String,
    pub custom: bool,
    pub starter: CardSnapshot,
    /// Copies beyond the first Vanguard, in deterministic order independent of shuffling.
    pub cards: Vec<DeckEntry>,
}

impl DeckSnapshot {
    pub fn new(name: impl Into<String>, custom: bool, cards: &[Card]) -> Option<Self> {
        if cards.len() != DECK_SIZE {
            return None;
        }
        let starter_index = cards
            .iter()
            .position(|card| card.grade == 0 && !card.is_trigger())?;
        let starter = CardSnapshot::from(&cards[starter_index]);
        let mut counts = BTreeMap::new();
        for (index, card) in cards.iter().enumerate() {
            if index != starter_index {
                *counts.entry(CardSnapshot::from(card)).or_insert(0) += 1;
            }
        }
        Some(Self {
            name: name.into(),
            clan: starter.clan.clone(),
            custom,
            starter,
            cards: counts
                .into_iter()
                .map(|(card, count)| DeckEntry { card, count })
                .collect(),
        })
    }

    fn is_valid(&self) -> bool {
        self.starter.grade == 0
            && self.starter.trigger == CardTrigger::None
            && self.starter.clan == self.clan
            && self.cards.len() < DECK_SIZE
            && self.cards.iter().all(|entry| entry.count > 0)
            && 1 + self
                .cards
                .iter()
                .map(|entry| entry.count as usize)
                .sum::<usize>()
                == DECK_SIZE
    }

    /// Rebuilds the exact playable cards with the starter first.
    /// Names and clans come from the catalog so loading a profile never allocates static strings.
    pub fn restore(
        &self,
        mut resolve: impl FnMut(&str, &str) -> Option<(&'static str, &'static str)>,
    ) -> Option<Vec<Card>> {
        if !self.is_valid() {
            return None;
        }
        let (name, clan) = resolve(&self.starter.name, &self.starter.clan)?;
        let mut cards = Vec::with_capacity(DECK_SIZE);
        cards.push(self.starter.restore(name, clan));
        for entry in &self.cards {
            let (name, clan) = resolve(&entry.card.name, &entry.card.clan)?;
            let card = entry.card.restore(name, clan);
            cards.extend(std::iter::repeat_n(card, usize::from(entry.count)));
        }
        Some(cards)
    }
}

fn deck_list_key(deck: &DeckSnapshot) -> (bool, &str, &CardSnapshot, &[DeckEntry]) {
    (deck.custom, &deck.clan, &deck.starter, &deck.cards)
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(tag = "action", rename_all = "snake_case")]
pub enum Choice {
    TurnOrder {
        first: bool,
        chose: bool,
    },
    Mulligan {
        kept: Vec<CardSnapshot>,
        returned: Vec<CardSnapshot>,
    },
    Ride {
        card: Option<String>,
        grade: Option<u8>,
        available: bool,
    },
    Call {
        card: String,
        slot: usize,
    },
    Main {
        calls: u8,
        call_available: bool,
    },
    Attack {
        attacker: Circle,
        target: Circle,
        first: bool,
        boosted: bool,
        boost_available: bool,
        vanguard_attacker_available: bool,
        rear_attacker_available: bool,
        vanguard_target_available: bool,
        rear_target_available: bool,
    },
    Guard {
        guarded: bool,
        guard_available: bool,
        shield: i32,
        intercepted: bool,
        intercept_available: bool,
        hand_available: bool,
        damage: usize,
        target: Circle,
    },
    Trigger {
        part: TriggerChoice,
        drive: bool,
        target: Option<Circle>,
        can_target_vanguard: bool,
        can_target_rear: bool,
        heal_face_up: Option<bool>,
    },
    LimitBreak {
        used: bool,
        available: bool,
    },
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Preference {
    pub chosen: u64,
    pub opportunities: u64,
}

impl Preference {
    fn observe(&mut self, chosen: bool, opportunity: bool) {
        if opportunity {
            self.opportunities += 1;
            self.chosen += u64::from(chosen);
        }
    }
}

/// Behavioral totals used by the opponent. Forced decisions are usually excluded.
#[derive(Clone, Debug, Default)]
pub struct PlayStyle {
    pub observations: u64,
    pub rides_by_name: BTreeMap<String, u64>,
    pub ride_opportunities: u64,
    pub rides: u64,
    pub call_slots: [u64; 5],
    pub calls_by_name: BTreeMap<String, u64>,
    pub main_opportunities: u64,
    pub calls: u64,
    pub first_attack_vanguard: Preference,
    pub attack_vanguard: Preference,
    pub target_vanguard: Preference,
    pub boost: Preference,
    pub guard: Preference,
    pub guard_intercept: Preference,
    /// Vanguard, then rear-guard; second index is the player's current damage.
    pub guard_by_target_damage: [[Preference; 6]; 2],
    pub going_first: Preference,
    /// Counts returned cards among all offered cards of that grade or trigger type.
    pub mulligan_card_by_grade: [Preference; 4],
    pub mulligan_trigger: Preference,
    pub limit_break: Preference,
    /// Drive, then damage; second index is the power, critical, or stand effect.
    pub trigger_vanguard: [[Preference; 3]; 2],
}

impl PlayStyle {
    fn observe(&mut self, choice: &Choice) {
        self.observations += 1;
        match choice {
            Choice::TurnOrder { first, chose } => self.going_first.observe(*first, *chose),
            Choice::Mulligan { kept, returned } => {
                for (cards, returned) in [(kept, false), (returned, true)] {
                    for card in cards {
                        if card.trigger != CardTrigger::None {
                            self.mulligan_trigger.observe(returned, true);
                        } else if let Some(grade) =
                            self.mulligan_card_by_grade.get_mut(card.grade as usize)
                        {
                            grade.observe(returned, true);
                        }
                    }
                }
            }
            Choice::Ride {
                card, available, ..
            } => {
                self.ride_opportunities += u64::from(*available);
                if let Some(card) = card {
                    self.rides += 1;
                    *self.rides_by_name.entry(card.clone()).or_default() += 1;
                }
            }
            Choice::Call { card, slot } => {
                if let Some(count) = self.call_slots.get_mut(*slot) {
                    *count += 1;
                    *self.calls_by_name.entry(card.clone()).or_default() += 1;
                }
            }
            Choice::Main {
                calls,
                call_available,
            } => {
                self.main_opportunities += u64::from(*call_available);
                self.calls += u64::from(*calls);
            }
            Choice::Attack {
                attacker,
                target,
                first,
                boosted,
                boost_available,
                vanguard_attacker_available,
                rear_attacker_available,
                vanguard_target_available,
                rear_target_available,
            } => {
                let chose_vanguard = *attacker == Circle::Vanguard;
                let had_attacker_choice = *vanguard_attacker_available && *rear_attacker_available;
                self.first_attack_vanguard
                    .observe(chose_vanguard, *first && had_attacker_choice);
                self.attack_vanguard
                    .observe(chose_vanguard, had_attacker_choice);
                self.target_vanguard.observe(
                    *target == Circle::Vanguard,
                    *vanguard_target_available && *rear_target_available,
                );
                self.boost.observe(*boosted, *boost_available);
            }
            Choice::Guard {
                guarded,
                guard_available,
                intercepted,
                intercept_available,
                hand_available,
                damage,
                target,
                ..
            } => {
                self.guard.observe(*guarded, *guard_available);
                let target = usize::from(*target != Circle::Vanguard);
                if let Some(by_damage) = self.guard_by_target_damage[target].get_mut(*damage) {
                    by_damage.observe(*guarded, *guard_available);
                }
                self.guard_intercept.observe(
                    *intercepted,
                    *guarded && *intercept_available && *hand_available,
                );
            }
            Choice::Trigger {
                part,
                drive,
                target,
                can_target_vanguard,
                can_target_rear,
                ..
            } => {
                let effect = match part {
                    TriggerChoice::Power => 0,
                    TriggerChoice::Critical => 1,
                    TriggerChoice::Stand => 2,
                    TriggerChoice::Heal | TriggerChoice::Draw => return,
                };
                self.trigger_vanguard[usize::from(!drive)][effect].observe(
                    *target == Some(Circle::Vanguard),
                    *can_target_vanguard && *can_target_rear,
                );
            }
            Choice::LimitBreak { used, available } => self.limit_break.observe(*used, *available),
        }
    }
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct MatchCounts {
    pub total: usize,
    pub completed: usize,
    pub won: usize,
}

#[derive(Debug, Deserialize, Serialize)]
struct MatchObservation {
    id: u64,
    deck: usize,
    opponent: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    won: Option<bool>,
    choices: Vec<Choice>,
}

#[derive(Debug, Deserialize, Serialize)]
struct ProfileData {
    version: u8,
    decks: Vec<DeckSnapshot>,
    matches: Vec<MatchObservation>,
}

impl Default for ProfileData {
    fn default() -> Self {
        Self {
            version: VERSION,
            decks: Vec::new(),
            matches: Vec::new(),
        }
    }
}

#[derive(Default)]
pub struct PlayerProfile {
    data: ProfileData,
    path: Option<PathBuf>,
}

impl PlayerProfile {
    pub fn load() -> Result<Self, String> {
        let path = saved_deck_path()
            .ok_or("Cannot locate the user data folder.")?
            .with_file_name("player-profile.json");
        Self::load_from(path)
    }

    fn load_from(path: PathBuf) -> Result<Self, String> {
        let data = match fs::read(&path) {
            Ok(bytes) => serde_json::from_slice::<ProfileData>(&bytes).map_err(|error| {
                format!("Could not read the profile at {}: {error}", path.display())
            })?,
            Err(error) if error.kind() == io::ErrorKind::NotFound => ProfileData::default(),
            Err(error) => return Err(format!("Could not read {}: {error}", path.display())),
        };
        let invalid_match = data
            .matches
            .iter()
            .enumerate()
            .any(|(index, game)| game.deck >= data.decks.len() || game.id != index as u64 + 1);
        if data.version != VERSION
            || data.decks.iter().any(|deck| !deck.is_valid())
            || invalid_match
        {
            return Err(format!(
                "Unsupported or invalid profile at {}.",
                path.display()
            ));
        }
        Ok(Self {
            data,
            path: Some(path),
        })
    }

    pub fn begin_match(&mut self, deck: DeckSnapshot, opponent: &str) -> u64 {
        let deck = match self.data.decks.iter().position(|stored| *stored == deck) {
            Some(index) => index,
            None => {
                let index = self.data.decks.len();
                self.data.decks.push(deck);
                index
            }
        };
        let id = self.data.matches.len() as u64 + 1;
        self.data.matches.push(MatchObservation {
            id,
            deck,
            opponent: opponent.into(),
            won: None,
            choices: Vec::new(),
        });
        id
    }

    pub fn record(&mut self, id: u64, choice: Choice) -> bool {
        let Some(game) = self.pending_match(id) else {
            return false;
        };
        game.choices.push(choice);
        true
    }

    pub fn finish(&mut self, id: u64, won: bool) -> bool {
        let Some(game) = self.pending_match(id) else {
            return false;
        };
        game.won = Some(won);
        true
    }

    fn pending_match(&mut self, id: u64) -> Option<&mut MatchObservation> {
        let index = self
            .data
            .matches
            .binary_search_by_key(&id, |game| game.id)
            .ok()?;
        let game = &mut self.data.matches[index];
        game.won.is_none().then_some(game)
    }

    pub fn style(&self) -> PlayStyle {
        let mut style = PlayStyle::default();
        for game in &self.data.matches {
            let mut open_main_calls = 0;
            for choice in &game.choices {
                style.observe(choice);
                match choice {
                    Choice::Call { .. } => open_main_calls += 1,
                    Choice::Main { .. } => open_main_calls = 0,
                    _ => {}
                }
            }
            if open_main_calls > 0 {
                style.calls += open_main_calls;
                style.main_opportunities += 1;
            }
        }
        style
    }

    pub fn match_counts(&self) -> MatchCounts {
        MatchCounts {
            total: self.data.matches.len(),
            completed: self
                .data
                .matches
                .iter()
                .filter(|game| game.won.is_some())
                .count(),
            won: self
                .data
                .matches
                .iter()
                .filter(|game| game.won == Some(true))
                .count(),
        }
    }

    pub fn preferred_decks(&self) -> Vec<&DeckSnapshot> {
        let mut recent = vec![0; self.data.decks.len()];
        let mut clan_count = BTreeMap::new();
        let mut list_count = BTreeMap::new();
        for game in &self.data.matches {
            let deck = &self.data.decks[game.deck];
            recent[game.deck] = game.id;
            *clan_count
                .entry((deck.custom, deck.clan.as_str()))
                .or_insert(0) += 1;
            *list_count.entry(deck_list_key(deck)).or_insert(0) += 1;
        }
        let mut ranked = self.data.decks.iter().enumerate().collect::<Vec<_>>();
        ranked.sort_by_key(|(index, deck)| {
            let clan = clan_count
                .get(&(deck.custom, deck.clan.as_str()))
                .copied()
                .unwrap_or(0);
            let list = list_count.get(&deck_list_key(deck)).copied().unwrap_or(0);
            std::cmp::Reverse((deck.custom, clan, list, recent[*index]))
        });
        let mut seen = BTreeSet::new();
        ranked
            .into_iter()
            .map(|(_, deck)| deck)
            .filter(|deck| seen.insert(deck_list_key(deck)))
            .collect()
    }

    pub fn save(&self) -> Result<(), String> {
        let path = self
            .path
            .as_ref()
            .ok_or("Profile storage is unavailable.")?;
        let bytes = serde_json::to_vec(&self.data).map_err(|error| error.to_string())?;
        write_atomically(path, &bytes)
            .map_err(|error| format!("Could not save profile at {}: {error}", path.display()))
    }
}

fn write_atomically(path: &Path, bytes: &[u8]) -> io::Result<()> {
    let parent = path.parent().ok_or(io::ErrorKind::InvalidInput)?;
    fs::create_dir_all(parent)?;
    let (mut file, temporary) = loop {
        let sequence = TEMP_SEQUENCE.fetch_add(1, Ordering::Relaxed);
        let temporary = path.with_extension(format!("tmp-{}-{sequence}", std::process::id()));
        match OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&temporary)
        {
            Ok(file) => break (file, temporary),
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(error) => return Err(error),
        }
    };
    let result = file.write_all(bytes).and_then(|()| file.sync_all());
    drop(file);
    let result = result.and_then(|()| fs::rename(&temporary, path));
    if result.is_err() {
        let _ = fs::remove_file(&temporary);
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn card_snapshots_keep_exact_printings_but_restore_new_physical_instances() {
        let records: serde_json::Value =
            serde_json::from_str(include_str!("../../assets/official_era_cards.json")).unwrap();
        let restored = ["BT01/004EN", "BT15/004EN"].map(|id| {
            let record = records["cards"]
                .as_array()
                .unwrap()
                .iter()
                .find(|r| r["card_number"] == id)
                .unwrap();
            let card = crate::game::deck::card_from_record(record);
            let snapshot = CardSnapshot::from(&card);
            let decoded: CardSnapshot =
                serde_json::from_str(&serde_json::to_string(&snapshot).unwrap()).unwrap();
            let restored = decoded.restore(card.name, card.clan);
            assert_ne!(restored.instance_id, card.instance_id);
            assert_eq!(restored.definition_id, Some(id));
            assert_eq!(restored.art_key(), format!("printing:{id}"));
            restored
        });
        assert_eq!(restored[0].name, restored[1].name);
        assert_ne!(restored[0].definition_id, restored[1].definition_id);
        let mut legacy = serde_json::to_value(CardSnapshot::from(&restored[0])).unwrap();
        legacy.as_object_mut().unwrap().remove("definition_id");
        let decoded: CardSnapshot = serde_json::from_value(legacy).unwrap();
        assert!(decoded
            .restore(restored[0].name, restored[0].clan)
            .definition_id
            .is_none());
    }
    fn fixture(name: &str, custom: bool) -> DeckSnapshot {
        let mut boss = Card::unit("Boss", "Test Clan", 3, 11000, 0);
        boss.limit_break = true;
        boss.break_ride = true;
        let mut deck = vec![Card::unit("Initiate", "Test Clan", 0, 5000, 10000)];
        deck.extend(std::iter::repeat_n(boss, 49));
        DeckSnapshot::new(name, custom, &deck).unwrap()
    }

    fn profile_path() -> PathBuf {
        let sequence = TEMP_SEQUENCE.fetch_add(1, Ordering::Relaxed);
        std::env::temp_dir()
            .join(format!(
                "vanguard-profile-{}-{sequence}",
                std::process::id()
            ))
            .join("profile.json")
    }

    #[test]
    fn learns_from_pending_matches_and_preserves_completed_outcomes() {
        let path = profile_path();
        let mut profile = PlayerProfile::load_from(path.clone()).unwrap();
        let deck = fixture("My Deck", true);
        let old = profile.begin_match(deck.clone(), "Opponent");
        assert!(profile.record(
            old,
            Choice::TurnOrder {
                first: true,
                chose: true
            }
        ));
        profile.save().unwrap();

        let mut profile = PlayerProfile::load_from(path.clone()).unwrap();
        assert_eq!(
            profile.match_counts(),
            MatchCounts {
                total: 1,
                completed: 0,
                won: 0
            }
        );
        assert_eq!(
            profile.style().going_first,
            Preference {
                chosen: 1,
                opportunities: 1
            }
        );
        let completed = profile.begin_match(deck, "Second Opponent");
        assert!(profile.record(
            completed,
            Choice::TurnOrder {
                first: false,
                chose: true
            }
        ));
        assert!(profile.finish(completed, true));
        assert!(!profile.finish(completed, false));
        assert!(!profile.record(
            completed,
            Choice::TurnOrder {
                first: true,
                chose: true
            }
        ));
        profile.save().unwrap();

        let profile = PlayerProfile::load_from(path.clone()).unwrap();
        assert_eq!(
            profile.match_counts(),
            MatchCounts {
                total: 2,
                completed: 1,
                won: 1
            }
        );
        assert_eq!(
            profile.style().going_first,
            Preference {
                chosen: 1,
                opportunities: 2
            }
        );
        assert_eq!(profile.preferred_decks().len(), 1);
        fs::remove_dir_all(path.parent().unwrap()).unwrap();
    }

    #[test]
    fn complete_deck_and_starter_survive_snapshot_and_restore() {
        let mut profile = PlayerProfile::default();
        let sample = fixture("Starter", false);
        let custom = fixture("Custom", true);
        profile.begin_match(sample.clone(), "Opponent");
        profile.begin_match(sample, "Opponent");
        profile.begin_match(custom, "Opponent");
        let preferred = profile.preferred_decks();
        assert_eq!(preferred[0].name, "Custom");
        let restored = preferred[0]
            .restore(|name, clan| match (name, clan) {
                ("Initiate", "Test Clan") => Some(("Initiate", "Test Clan")),
                ("Boss", "Test Clan") => Some(("Boss", "Test Clan")),
                _ => None,
            })
            .unwrap();
        assert_eq!(restored.len(), DECK_SIZE);
        assert_eq!(restored[0].name, "Initiate");
        assert!(restored[1..]
            .iter()
            .all(|card| card.name == "Boss" && card.break_ride && card.limit_break));
        assert!(preferred[0].restore(|_, _| None).is_none());
    }

    #[test]
    fn corrupt_data_is_preserved_when_the_session_falls_back_in_memory() {
        let path = profile_path();
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, b"broken profile").unwrap();
        let mut profile = PlayerProfile::load_from(path.clone()).unwrap_or_default();
        profile.begin_match(fixture("Session", true), "Opponent");
        assert!(profile.save().is_err());
        assert_eq!(fs::read(&path).unwrap(), b"broken profile");
        fs::remove_dir_all(path.parent().unwrap()).unwrap();
    }

    #[test]
    fn forced_attack_and_guard_choices_do_not_inflate_preferences() {
        let mut profile = PlayerProfile::default();
        let game = profile.begin_match(fixture("Testing", true), "Opponent");
        profile.record(
            game,
            Choice::Attack {
                attacker: Circle::Vanguard,
                target: Circle::Vanguard,
                first: true,
                boosted: false,
                boost_available: false,
                vanguard_attacker_available: true,
                rear_attacker_available: false,
                vanguard_target_available: true,
                rear_target_available: false,
            },
        );
        profile.record(
            game,
            Choice::Attack {
                attacker: Circle::Rear(1),
                target: Circle::Vanguard,
                first: true,
                boosted: true,
                boost_available: true,
                vanguard_attacker_available: true,
                rear_attacker_available: true,
                vanguard_target_available: true,
                rear_target_available: true,
            },
        );
        profile.record(
            game,
            Choice::Guard {
                guarded: false,
                guard_available: false,
                shield: 0,
                intercepted: false,
                intercept_available: false,
                hand_available: false,
                damage: 4,
                target: Circle::Vanguard,
            },
        );
        profile.record(
            game,
            Choice::Guard {
                guarded: true,
                guard_available: true,
                shield: 5000,
                intercepted: true,
                intercept_available: true,
                hand_available: true,
                damage: 4,
                target: Circle::Vanguard,
            },
        );
        let style = profile.style();
        assert_eq!(
            style.first_attack_vanguard,
            Preference {
                chosen: 0,
                opportunities: 1
            }
        );
        assert_eq!(
            style.target_vanguard,
            Preference {
                chosen: 1,
                opportunities: 1
            }
        );
        assert_eq!(style.boost, style.target_vanguard);
        assert_eq!(style.guard_by_target_damage[0][4], style.target_vanguard);
        assert_eq!(style.guard_intercept, style.target_vanguard);
    }
}
