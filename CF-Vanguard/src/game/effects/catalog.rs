//! Loading and resolving bundled or runtime ability catalogs.
use super::*;

impl EffectCatalog {
    pub fn bundled() -> Self {
        Self::parse(include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/card_effects.generated.json"
        )))
        .expect("catalog-derived effect definitions")
    }
    pub fn for_definition(&self, card: &crate::game::card::Card) -> &[Ability] {
        match card.definition_id {
            Some(id) => self.printings.get(id).map(Vec::as_slice).unwrap_or(&[]),
            None => self.for_card(card.name),
        }
    }
    pub fn for_printing(&self, id: &str) -> &[Ability] {
        self.printings.get(id).map(Vec::as_slice).unwrap_or(&[])
    }
    pub fn for_card(&self, name: &str) -> &[Ability] {
        self.cards.get(name).map(Vec::as_slice).unwrap_or(&[])
    }
    /// Files are read at startup, never from the renderer or rules resolution loop.
    pub fn load_runtime() -> Result<Self, String> {
        let executable = std::env::current_exe().ok();
        let working_directory = std::env::current_dir().ok();
        let roots = crate::platform::resource_roots(
            executable.as_deref(),
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")),
            working_directory.as_deref(),
        );
        Self::load_from_roots(&roots)
    }

    pub(super) fn load_from_roots(roots: &[PathBuf]) -> Result<Self, String> {
        for root in roots {
            let path = root.join("assets/card_effects.generated.json");
            match std::fs::read_to_string(&path) {
                Ok(json) => {
                    return Self::parse(&json).map_err(|e| format!("{}: {e}", path.display()))
                }
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
                Err(e) => return Err(format!("{}: {e}", path.display())),
            }
        }
        Ok(Self::bundled())
    }
    pub fn parse(json: &str) -> Result<Self, String> {
        let raw: RawCatalog = serde_json::from_str(json).map_err(|e| e.to_string())?;
        if raw.version != 1 {
            return Err("Unsupported card-effects version.".into());
        }
        let mut cards = HashMap::new();
        for (name, raw_abilities) in raw.cards {
            if name.trim().is_empty() || raw_abilities.len() > 16 {
                return Err("Invalid card name or ability count.".into());
            }
            let mut abilities: Vec<Ability> = Vec::new();
            for raw in raw_abilities {
                let ability = compile(raw).map_err(|e| format!("{name}: {e}"))?;
                if abilities.iter().any(|a| {
                    a.id == ability.id
                        || a.printed_index.is_some() && a.printed_index == ability.printed_index
                }) {
                    return Err(format!("{name}: duplicate ability ID {}", ability.id));
                }
                abilities.push(ability);
            }
            cards.insert(name, abilities);
        }
        let mut printings = HashMap::new();
        for (id, abilities) in raw.printings {
            if id.is_empty() || abilities.len() > 16 {
                return Err("Invalid printing".into());
            }
            let compiled = abilities
                .into_iter()
                .map(compile)
                .collect::<Result<Vec<_>, _>>()?;
            let mut seen = std::collections::HashSet::new();
            if compiled.iter().any(|a| !seen.insert(a.id.clone())) {
                return Err("Duplicate printing skill".into());
            }
            printings.insert(id, compiled);
        }
        Ok(Self { cards, printings })
    }
}
