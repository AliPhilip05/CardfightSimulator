//! Named deck collection; drafts can be stored, but only validated decks can fight.
use super::deck_editor::{field, EditedDeck};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};

#[derive(Clone)]
pub struct NamedDeck {
    pub id: u64,
    pub name: String,
    pub deck: EditedDeck,
}

#[derive(Default)]
pub struct DeckLibrary {
    pub decks: Vec<NamedDeck>,
    path: Option<PathBuf>,
}

impl DeckLibrary {
    pub fn load(records: &[Value]) -> Result<Self, String> {
        let path = super::deck_editor::saved_deck_path()
            .ok_or("Cannot locate the user data folder.")?
            .with_file_name("decks.json");
        let decks = match std::fs::read_to_string(&path) {
            Ok(json) => Self::decode(&json, records)?,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                // Import the previous single-deck save without modifying or deleting it.
                EditedDeck::load(records)?
                    .map(|deck| NamedDeck {
                        id: 1,
                        name: "Imported deck".into(),
                        deck,
                    })
                    .into_iter()
                    .collect()
            }
            Err(e) => return Err(e.to_string()),
        };
        Ok(Self {
            decks,
            path: Some(path),
        })
    }

    pub fn save(
        &mut self,
        id: Option<u64>,
        name: &str,
        deck: &EditedDeck,
        records: &[Value],
    ) -> Result<u64, String> {
        let name = name.trim();
        if name.is_empty() || name.chars().count() > 40 || name.chars().any(char::is_control) {
            return Err("Enter a deck name of 1 to 40 characters.".into());
        }
        if self
            .decks
            .iter()
            .any(|d| Some(d.id) != id && d.name.to_lowercase() == name.to_lowercase())
        {
            return Err("A deck already uses that name. Choose another name.".into());
        }
        if deck.cards.len() > 50 || deck.cards.iter().any(|i| *i >= records.len()) {
            return Err("Deck contains too many cards or unavailable cards.".into());
        }
        let mut next = self.decks.clone();
        let id = if let Some(id) = id {
            let stored = next
                .iter_mut()
                .find(|d| d.id == id)
                .ok_or("Saved deck no longer exists.")?;
            stored.name = name.into();
            stored.deck = deck.clone();
            id
        } else {
            let id = next
                .iter()
                .map(|d| d.id)
                .max()
                .unwrap_or(0)
                .checked_add(1)
                .ok_or("Deck storage is full.")?;
            next.push(NamedDeck {
                id,
                name: name.into(),
                deck: deck.clone(),
            });
            id
        };
        self.persist(&next, records)?;
        self.decks = next;
        Ok(id)
    }

    pub fn delete(&mut self, id: u64, records: &[Value]) -> Result<(), String> {
        let mut next = self.decks.clone();
        let index = next
            .iter()
            .position(|d| d.id == id)
            .ok_or("Saved deck no longer exists.")?;
        next.remove(index);
        self.persist(&next, records)?;
        self.decks = next;
        Ok(())
    }

    fn persist(&self, decks: &[NamedDeck], records: &[Value]) -> Result<(), String> {
        let path = self
            .path
            .as_ref()
            .ok_or("Deck storage is unavailable; your existing file has not been overwritten.")?;
        Self::write(path, decks, records)
    }

    fn write(path: &Path, decks: &[NamedDeck], records: &[Value]) -> Result<(), String> {
        let data = json!({"version": 1, "decks": decks.iter().map(|d| json!({
            "id": d.id, "name": d.name, "cards": d.deck.cards.iter().map(|i| field(&records[*i], "card_number")).collect::<Vec<_>>()
        })).collect::<Vec<_>>()});
        std::fs::create_dir_all(path.parent().ok_or("Invalid deck storage path.")?)
            .map_err(|e| e.to_string())?;
        let temporary = path.with_extension("tmp");
        std::fs::write(
            &temporary,
            serde_json::to_vec_pretty(&data).map_err(|e| e.to_string())?,
        )
        .map_err(|e| e.to_string())?;
        std::fs::rename(temporary, path).map_err(|e| e.to_string())
    }

    fn decode(json: &str, records: &[Value]) -> Result<Vec<NamedDeck>, String> {
        let data: Value = serde_json::from_str(json).map_err(|e| e.to_string())?;
        if data["version"].as_u64() != Some(1) {
            return Err("Unsupported deck storage version.".into());
        }
        let entries = data["decks"].as_array().ok_or("Invalid deck collection.")?;
        let mut decks: Vec<NamedDeck> = Vec::new();
        for entry in entries {
            let id = entry["id"]
                .as_u64()
                .filter(|id| *id > 0)
                .ok_or("Invalid deck identifier.")?;
            let name = entry["name"].as_str().ok_or("Invalid deck name.")?.trim();
            if name.is_empty()
                || name.chars().count() > 40
                || name.chars().any(char::is_control)
                || decks
                    .iter()
                    .any(|d| d.id == id || d.name.to_lowercase() == name.to_lowercase())
            {
                return Err("Invalid or duplicate deck name/identifier.".into());
            }
            let numbers = entry["cards"].as_array().ok_or("Invalid deck card list.")?;
            if numbers.len() > 50 {
                return Err("Saved deck exceeds 50 cards.".into());
            }
            let cards = numbers
                .iter()
                .map(|n| {
                    let number = n.as_str().ok_or("Invalid card number.")?;
                    records
                        .iter()
                        .position(|r| field(r, "card_number") == number)
                        .ok_or("Saved deck contains unavailable cards.")
                })
                .collect::<Result<Vec<_>, _>>()?;
            decks.push(NamedDeck {
                id,
                name: name.into(),
                deck: EditedDeck { cards },
            });
        }
        Ok(decks)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn catalog() -> Vec<Value> {
        serde_json::from_str::<Value>(include_str!("../../assets/official_era_cards.json")).unwrap()
            ["cards"]
            .as_array()
            .unwrap()
            .clone()
    }

    #[test]
    fn named_decks_create_update_delete_and_drafts_survive_reload() {
        let records = catalog();
        let folder = std::env::temp_dir().join(format!("vanguard-decks-{}", std::process::id()));
        let path = folder.join("decks.json");
        let mut library = DeckLibrary {
            path: Some(path.clone()),
            ..Default::default()
        };
        let draft = EditedDeck::default();
        let first = library
            .save(None, "Work in progress", &draft, &records)
            .unwrap();
        let sample = EditedDeck::sample("Kagero", &records);
        let second = library.save(None, "Kagero", &sample, &records).unwrap();
        assert_ne!(first, second);
        assert!(library.save(None, "kagero", &draft, &records).is_err());
        assert!(library.save(None, " ", &draft, &records).is_err());
        library
            .save(
                Some(first),
                "Royal Paladin",
                &EditedDeck::sample("Royal Paladin", &records),
                &records,
            )
            .unwrap();
        let mut restored = DeckLibrary {
            decks: DeckLibrary::decode(&std::fs::read_to_string(&path).unwrap(), &records).unwrap(),
            path: Some(path.clone()),
        };
        assert_eq!(restored.decks.len(), 2);
        assert_eq!(restored.decks[0].name, "Royal Paladin");
        assert_eq!(restored.decks[1].deck.cards, sample.cards);
        restored.delete(second, &records).unwrap();
        restored.delete(first, &records).unwrap();
        assert!(
            DeckLibrary::decode(&std::fs::read_to_string(&path).unwrap(), &records)
                .unwrap()
                .is_empty()
        );
        restored
            .save(None, "Empty draft", &draft, &records)
            .unwrap();
        let saved =
            DeckLibrary::decode(&std::fs::read_to_string(&path).unwrap(), &records).unwrap();
        assert!(saved[0].deck.playable(&records).is_err());
        assert!(saved[0].deck.cards.is_empty());
        std::fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn bad_storage_and_failed_writes_do_not_replace_the_collection() {
        let records = catalog();
        assert!(DeckLibrary::decode(r#"{"version":9,"decks":[]}"#, &records).is_err());
        assert!(DeckLibrary::decode(
            r#"{"version":1,"decks":[{"id":1,"name":"Missing","cards":["MISSING"]}]}"#,
            &records
        )
        .is_err());
        let mut library = DeckLibrary {
            decks: vec![NamedDeck {
                id: 1,
                name: "Original".into(),
                deck: EditedDeck::default(),
            }],
            path: None,
        };
        assert!(library
            .save(None, "Unavailable", &EditedDeck::default(), &records)
            .is_err());
        assert!(library
            .save(
                Some(1),
                "Renamed",
                &EditedDeck::sample("Kagero", &records),
                &records
            )
            .is_err());
        assert!(library.delete(1, &records).is_err());
        assert_eq!(library.decks.len(), 1);
        assert_eq!(library.decks[0].name, "Original");
        assert!(library.decks[0].deck.cards.is_empty());
    }
}
