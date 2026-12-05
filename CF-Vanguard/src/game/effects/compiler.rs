//! Strict ability compilation and validation.
use super::*;

pub(super) fn split_cost_parts(text: &str) -> Result<Vec<&str>, String> {
    let (mut quoted, mut escaped, mut depth, mut start) = (false, false, 0i32, 0);
    let mut parts = Vec::new();
    for (i, ch) in text.char_indices() {
        if escaped {
            escaped = false;
            continue;
        }
        if quoted && ch == '\\' {
            escaped = true;
            continue;
        }
        if ch == '"' {
            quoted = !quoted;
            continue;
        }
        if !quoted {
            match ch {
                '{' | '[' => depth += 1,
                '}' | ']' => depth -= 1,
                '&' if depth == 0 => {
                    parts.push(&text[start..i]);
                    start = i + 1;
                }
                _ => {}
            }
            if depth < 0 {
                return Err("Unbalanced cost expression".into());
            }
        }
    }
    if quoted || depth != 0 {
        return Err("Unbalanced cost expression".into());
    }
    parts.push(&text[start..]);
    Ok(parts)
}

pub(super) fn compile(raw: RawAbility) -> Result<Ability, String> {
    compile_at_depth(raw, 0)
}

pub(super) fn compile_at_depth(raw: RawAbility, depth: usize) -> Result<Ability, String> {
    if depth > 8 {
        return Err("Granted skills are nested too deeply".into());
    }
    if raw.id.trim().is_empty()
        || raw.label.trim().is_empty()
        || raw.effects.is_empty() && raw.unsupported.is_none()
        || raw.effects.len() > 32
    {
        return Err("Ability needs an ID, label, and 1–32 effects.".into());
    }
    let timing = match raw.timing.as_str() {
        "ON_PLACE" => Timing::OnPlace,
        "ON_RIDE" => Timing::OnRide,
        "RIDDEN_UPON" => Timing::RiddenUpon,
        "ON_ATTACK" => Timing::OnAttack,
        "ATTACK_START" => Timing::AttackStart,
        "ON_RETIRED" => Timing::OnRetired,
        "ON_GUARDIAN_DROPPED" => Timing::OnGuardianDropped,
        "ON_BOOST" => Timing::OnBoost,
        "ON_BOOSTED" => Timing::OnBoosted,
        "ON_HIT" => Timing::OnHit,
        "ON_GUARD" => Timing::OnGuard,
        "ON_ATTACKED" => Timing::OnAttacked,
        "GUARD_START" => Timing::GuardStart,
        "INTERCEPT" => Timing::Intercept,
        "MAIN_START" => Timing::MainStart,
        "END_START" => Timing::EndStart,
        "STAND_START" => Timing::StandStart,
        "DRAW_START" => Timing::DrawStart,
        "RIDE_START" => Timing::RideStart,
        "BATTLE_START" => Timing::BattleStart,
        "DRIVE_REVEAL" => Timing::DriveReveal,
        "BOOSTED_DRIVE_REVEAL" => Timing::BoostedDriveReveal,
        "BATTLE_END_ATTACK" => Timing::BattleEndAttack,
        "BATTLE_END_BOOST" => Timing::BattleEndBoost,
        "BATTLE_END_TARGET" => Timing::BattleEndTarget,
        "ON_BOOST_HIT" => Timing::OnBoostHit,
        "WATCH" => Timing::Watch,
        "ON_RETURNED" => Timing::OnReturned,
        "ON_SOUL_DROPPED" => Timing::OnSoulDropped,
        "ACT" => Timing::Act,
        "AUTO" if raw.unsupported.is_some() || depth > 0 => Timing::Auto,
        "CONT" => Timing::Continuous,
        _ => return Err(format!("Unsupported timing: {}", raw.timing)),
    };
    let zones = raw
        .zones
        .iter()
        .map(|s| match s.as_str() {
            "VC" => Ok(AbilityZone::Vanguard),
            "RC" => Ok(AbilityZone::Rear),
            "SOUL" if raw.unsupported.is_some() => Ok(AbilityZone::Soul),
            "HAND" if raw.unsupported.is_some() => Ok(AbilityZone::Hand),
            "DROP" if raw.unsupported.is_some() => Ok(AbilityZone::Drop),
            "GC" if raw.unsupported.is_some()
                || matches!(
                    timing,
                    Timing::OnGuard | Timing::Intercept | Timing::OnGuardianDropped
                ) =>
            {
                Ok(AbilityZone::Guardian)
            }
            "HAND"
                if matches!(
                    timing,
                    Timing::Act
                        | Timing::Watch
                        | Timing::MainStart
                        | Timing::EndStart
                        | Timing::RideStart
                        | Timing::StandStart
                        | Timing::DrawStart
                        | Timing::BattleStart
                ) =>
            {
                Ok(AbilityZone::Hand)
            }
            "DROP"
                if matches!(
                    timing,
                    Timing::Act
                        | Timing::Watch
                        | Timing::MainStart
                        | Timing::EndStart
                        | Timing::RideStart
                        | Timing::StandStart
                        | Timing::DrawStart
                        | Timing::BattleStart
                ) =>
            {
                Ok(AbilityZone::Drop)
            }
            "SOUL"
                if matches!(
                    timing,
                    Timing::GuardStart
                        | Timing::Act
                        | Timing::Watch
                        | Timing::MainStart
                        | Timing::EndStart
                        | Timing::RideStart
                        | Timing::StandStart
                        | Timing::DrawStart
                        | Timing::BattleStart
                ) =>
            {
                Ok(AbilityZone::Soul)
            }
            "DAMAGE"
                if matches!(
                    timing,
                    Timing::Act
                        | Timing::Watch
                        | Timing::MainStart
                        | Timing::EndStart
                        | Timing::RideStart
                        | Timing::StandStart
                        | Timing::DrawStart
                        | Timing::BattleStart
                ) =>
            {
                Ok(AbilityZone::Damage)
            }
            "BIND"
                if matches!(
                    timing,
                    Timing::Act
                        | Timing::Watch
                        | Timing::MainStart
                        | Timing::EndStart
                        | Timing::RideStart
                        | Timing::StandStart
                        | Timing::DrawStart
                        | Timing::BattleStart
                ) =>
            {
                Ok(AbilityZone::Bind)
            }
            "OTHER" if raw.unsupported.is_some() => Ok(AbilityZone::Other),
            _ => Err(format!("Unsupported zone: {s}")),
        })
        .collect::<Result<Vec<_>, _>>()?;
    if zones.is_empty() {
        return Err("Ability needs a field zone.".into());
    }
    let phase = match raw.phase.as_deref().unwrap_or("MAIN") {
        "MAIN" => AbilityPhase::Main,
        "MAIN_OR_BATTLE" => AbilityPhase::MainOrBattle,
        s => return Err(format!("Unsupported phase: {s}")),
    };
    let mut counter_blast = 0;
    let mut counter_blast_filters = Vec::new();
    let mut costs = Vec::new();
    let cost_text = raw.cost.unwrap_or_default();
    for part in split_cost_parts(&cost_text)? {
        let part = part.trim();
        if let Some(json) = part.strip_prefix("PAY_FIELD_MANY ") {
            #[derive(Deserialize)]
            #[serde(deny_unknown_fields)]
            struct Many {
                payment: FieldCost,
                minimum: usize,
                maximum: usize,
            }
            let m: Many = serde_json::from_str(json)
                .map_err(|e| format!("Invalid variable field payment: {e}"))?;
            if m.minimum == 0 || m.minimum > m.maximum || m.maximum > 5 {
                return Err("Invalid variable field payment bounds".into());
            }
            costs.push(Cost::FieldMany {
                payment: m.payment,
                minimum: m.minimum,
                maximum: m.maximum,
            });
            continue;
        }
        if let Some(z) = part.strip_prefix("PAY_DECK_TOP ") {
            let zone: CardZone = serde_json::from_str(&format!("\"{z}\""))
                .map_err(|e| format!("Invalid top-deck payment: {e}"))?;
            if !matches!(zone, CardZone::Drop | CardZone::Bind | CardZone::Soul) {
                return Err("Invalid top-deck payment destination".into());
            }
            costs.push(Cost::DeckTop(zone));
            continue;
        }
        if part == "REVEAL_SOURCE_DECK_TOP" || part == "REVEAL_SOURCE_DECK_BOTTOM" {
            costs.push(Cost::RevealSourceDeck(part.ends_with("BOTTOM")));
            continue;
        }
        if let Some(json) = part.strip_prefix("PAY_REVEAL_MOVE ") {
            let movement = parse_card_move(json)?;
            if movement.from != CardZone::Hand {
                return Err("Only a hand card can pay a hidden reveal-and-move cost".into());
            }
            costs.push(Cost::RevealMove(movement));
            continue;
        }
        if let Some(json) = part.strip_prefix("REVEAL_HAND ") {
            costs.push(Cost::RevealHand(
                serde_json::from_str(json).map_err(|e| format!("Invalid reveal cost: {e}"))?,
            ));
            continue;
        }
        if part == "REVEAL_SOURCE" {
            costs.push(Cost::RevealSource);
            continue;
        }
        if let Some(json) = part.strip_prefix("REST_VANGUARD ") {
            costs.push(Cost::RestVanguard(
                serde_json::from_str(json).map_err(|e| format!("Invalid Vanguard rest: {e}"))?,
            ));
            continue;
        }
        if let Some(json) = part.trim().strip_prefix("PAY_BOUND_CARD ") {
            #[derive(Deserialize)]
            #[serde(deny_unknown_fields)]
            struct Bound {
                to: CardZone,
                #[serde(default)]
                bottom: bool,
            }
            let b: Bound =
                serde_json::from_str(json).map_err(|e| format!("Invalid bound payment: {e}"))?;
            if b.to == CardZone::Bind {
                return Err("Invalid bound payment destination".into());
            }
            costs.push(Cost::BoundMove {
                to: b.to,
                bottom: b.bottom,
            });
            continue;
        }
        if let Some(zone) = part.trim().strip_prefix("PAY_SOURCE ") {
            let z = serde_json::from_str(&format!("\"{zone}\""))
                .map_err(|e| format!("Invalid source destination: {e}"))?;
            costs.push(Cost::MoveSource(z));
            continue;
        }
        if part.trim() == "TURN_SOURCE_DAMAGE" {
            costs.push(Cost::TurnSourceDamage);
            continue;
        }
        if let Some(json) = part.trim().strip_prefix("PAY_FIELD ") {
            let c: FieldCost =
                serde_json::from_str(json).map_err(|e| format!("Invalid field payment: {e}"))?;
            costs.push(Cost::Field(c));
            continue;
        }
        if let Some(json) = part.trim().strip_prefix("PAY_MOVE_ANY ") {
            let options: Vec<serde_json::Value> = serde_json::from_str(json)
                .map_err(|e| format!("Invalid alternative payment: {e}"))?;
            if options.is_empty() || options.len() > 6 {
                return Err("Invalid alternative payment bounds".into());
            }
            let options = options
                .iter()
                .map(|v| parse_card_move(&v.to_string()))
                .collect::<Result<Vec<_>, _>>()?;
            if options.iter().any(|m| m.opponent) {
                return Err("Cannot pay with an opponent's card".into());
            }
            costs.push(Cost::MoveAny(options));
            continue;
        }
        if let Some(json) = part.trim().strip_prefix("PAY_MOVE_CARD ") {
            costs.push(Cost::MoveCard(parse_card_move(json)?));
            continue;
        }
        let (base, filter) = if let Some((base, json)) = part.trim().split_once(" FILTER=") {
            let filter: TargetFilter =
                serde_json::from_str(json).map_err(|e| format!("Invalid cost filter: {e}"))?;
            if filter
                .min_grade
                .zip(filter.max_grade)
                .is_some_and(|(a, b)| a > b)
            {
                return Err("Contradictory cost filter".into());
            }
            (base, Some(filter))
        } else {
            (part, None)
        };
        let token = base.to_uppercase().replace([' ', '-'], "");
        if let Some(filter) = filter.as_ref() {
            match token.as_str() {
                "RETIRE" => {
                    costs.push(Cost::RetireMatching(filter.clone()));
                    continue;
                }
                "RETIREOTHER" => {
                    costs.push(Cost::RetireOtherMatching(filter.clone()));
                    continue;
                }
                "DISCARD" => {
                    costs.push(Cost::DiscardMatching(filter.clone()));
                    continue;
                }
                t if t.starts_with("CB") || t.starts_with("COUNTERBLAST") => {}
                _ => return Err("Unsupported filtered cost".into()),
            }
        }
        if token.is_empty() || token == "NONE" {
            continue;
        }
        if let Some(n) = token
            .strip_prefix("CB")
            .or_else(|| token.strip_prefix("COUNTERBLAST"))
        {
            let count = n
                .parse::<u8>()
                .map_err(|_| format!("Invalid cost: {part}"))? as usize;
            counter_blast += count;
            counter_blast_filters.extend(std::iter::repeat_n(filter.unwrap_or_default(), count));
        } else if let Some(n) = token
            .strip_prefix("SB")
            .or_else(|| token.strip_prefix("SOULBLAST"))
        {
            let count = n
                .parse::<u8>()
                .map_err(|_| format!("Invalid cost: {part}"))?;
            costs.extend(std::iter::repeat_n(Cost::SoulBlast, count as usize));
        } else if let Some(clan) = part
            .trim()
            .strip_prefix("DISCARD CLAN=")
            .filter(|s| !s.is_empty())
        {
            costs.push(Cost::DiscardMatching(TargetFilter {
                clan: Some(clan.to_owned()),
                ..Default::default()
            }));
        } else if let Some(clan) = part
            .trim()
            .strip_prefix("RETIRE CLAN=")
            .filter(|s| !s.is_empty())
        {
            costs.push(Cost::RetireMatching(TargetFilter {
                clan: Some(clan.to_owned()),
                ..Default::default()
            }));
        } else {
            costs.push(match token.as_str() {
                "MOVESELFSOUL" => Cost::MoveSelfToSoul,
                "DISCARD" | "DISCARD1" => Cost::Discard,
                "REST" | "RESTSELF" | "RESTTHISUNIT" => Cost::RestSelf,
                "RETIRESELF" | "RETIRETHISUNIT" => Cost::RetireSelf,
                "RETIREUNIT" | "RETIREAUNIT" => Cost::RetireUnit,
                "RETIREOTHER" | "RETIREANOTHERUNIT" => Cost::RetireOther,
                _ => return Err(format!("Unsupported cost: {part}")),
            });
        }
    }
    if raw.consume_on_resolution && (!raw.once_per_turn || timing == Timing::Act) {
        return Err("Invalid automatic usage limit".into());
    }
    if counter_blast > 255 || costs.len() > 255 {
        return Err("Cost is too large".into());
    }
    if costs.iter().filter(|c| **c == Cost::RestSelf).count() > 1 {
        return Err("Cannot rest the same unit twice as a cost".into());
    }
    if let (Some(retire), Some(rest)) = (
        costs.iter().position(|c| *c == Cost::RetireSelf),
        costs.iter().position(|c| *c == Cost::RestSelf),
    ) {
        if retire < rest {
            return Err("Cannot rest a source after retiring it".into());
        }
    }
    let conditions = raw
        .conditions
        .iter()
        .map(|s| {
            if s == "SOURCE_BEING_ATTACKED" || s == "SOURCE_ATTACKED" {
                return Ok(Condition::SourceBeingAttacked);
            }
            if s == "ATTACKER_VANGUARD" {
                return Ok(Condition::AttackerVanguard);
            }
            if s == "SOURCE_NOT_STOOD_THIS_TURN" {
                return Ok(Condition::SourceNotStoodThisTurn);
            }
            if s == "NO_BOOSTER" {
                return Ok(Condition::NoBooster);
            }
            if s == "ONCE_PER_BATTLE" {
                return Ok(Condition::OncePerBattle);
            }
            if let Some(json) = s.strip_prefix("ATTACKER_FILTER ") {
                return serde_json::from_str(json)
                    .map(Condition::AttackerFilter)
                    .map_err(|e| format!("Invalid attacking card condition: {e}"));
            }
            if s == "LAST_FAILED" {
                return Ok(Condition::LastFailed);
            }
            if let Some(json) = s.strip_prefix("ATTACK_TARGET_FILTER ") {
                return serde_json::from_str(json)
                    .map(Condition::AttackTargetFilter)
                    .map_err(|e| format!("Invalid target filter: {e}"));
            }
            if let Some(json) = s.strip_prefix("CALLED_THIS_TURN ") {
                #[derive(Deserialize)]
                #[serde(deny_unknown_fields)]
                struct Called {
                    filter: TargetFilter,
                    minimum: usize,
                }
                let c: Called =
                    serde_json::from_str(json).map_err(|e| format!("Invalid call history: {e}"))?;
                return Ok(Condition::CalledThisTurn {
                    filter: c.filter,
                    minimum: c.minimum,
                });
            }
            if s == "OPPONENT_RETIRED_MAIN" {
                return Ok(Condition::RetiredDuringMain { opponent: true });
            }
            if let Some(n) = s.strip_prefix("LAST_DISCARD_SAME_NAME ") {
                return n
                    .parse()
                    .map(Condition::LastDiscardSameName)
                    .map_err(|_| "Invalid discard count".into());
            }
            if let Some(n) = s.strip_prefix("BOOSTED_SAME_NAME_COUNT ") {
                return n
                    .parse()
                    .map(Condition::BoostedSameNameCount)
                    .map_err(|_| "Invalid same-name count".into());
            }
            if s == "DECLARED_MATCH" {
                return Ok(Condition::DeclaredMatch);
            }
            if s == "LAST_RODE" {
                return Ok(Condition::LastRode);
            }
            if s == "NOT_DECLARED_MATCH" {
                return Ok(Condition::NotDeclaredMatch);
            }
            if let Some(n) = s.strip_prefix("LAST_CHANGED ") {
                return n
                    .parse()
                    .map(Condition::LastChanged)
                    .map_err(|_| "Invalid changed-unit count".into());
            }
            if let Some(json) = s.strip_prefix("LAST_CARD_NOT_FILTER ") {
                return serde_json::from_str(json)
                    .map(Condition::LastCardNotFilter)
                    .map_err(|e| format!("Invalid negative reveal filter: {e}"));
            }
            if let Some(json) = s.strip_prefix("LAST_CARD_FILTER ") {
                return serde_json::from_str(json)
                    .map(Condition::LastCardFilter)
                    .map_err(|e| format!("Invalid last-card filter: {e}"));
            }
            if s == "LAST_SUCCEEDED" {
                return Ok(Condition::LastSucceeded);
            }
            if let Some(n) = s.strip_prefix("LAST_CALLED ") {
                return n
                    .parse()
                    .map(Condition::LastCalled)
                    .map_err(|_| "Invalid called count".into());
            }
            if let Some(n) = s.strip_prefix("LAST_REVEALED ") {
                return n
                    .parse()
                    .map(Condition::LastRevealed)
                    .map_err(|_| "Invalid revealed count".into());
            }
            if let Some(z) = s.strip_prefix("LAST_MOVED ") {
                return serde_json::from_str(&format!("\"{z}\""))
                    .map(Condition::LastMoved)
                    .map_err(|e| format!("Invalid result zone: {e}"));
            }
            if let Some(json) = s.strip_prefix("RIDER_FILTER ") {
                return serde_json::from_str(json)
                    .map(Condition::RiderFilter)
                    .map_err(|e| format!("Invalid rider filter: {e}"));
            }
            if let Some(json) = s.strip_prefix("RIDDEN_FILTER ") {
                return serde_json::from_str(json)
                    .map(Condition::RiddenFilter)
                    .map_err(|e| format!("Invalid ridden-card filter: {e}"));
            }
            if let Some(json) = s.strip_prefix("STAT ") {
                let stat: StatRequirement = serde_json::from_str(json)
                    .map_err(|e| format!("Invalid stat condition: {e}"))?;
                if !["self", "opponent", "boosted"].contains(&stat.who.as_str())
                    || !["power", "critical"].contains(&stat.stat.as_str())
                    || stat.minimum.zip(stat.maximum).is_some_and(|(a, b)| a > b)
                    || stat.minimum.is_none() && stat.maximum.is_none()
                {
                    return Err("Invalid stat condition bounds".into());
                }
                return Ok(Condition::Stat(stat));
            }
            if s == "SOURCE_RESTED" || s == "SOURCE_STANDING" {
                return Ok(Condition::SourceRested(s == "SOURCE_RESTED"));
            }
            if let Some(value) = s.strip_prefix("SOURCE_SLOT ") {
                let slot = value.parse::<usize>().map_err(|_| "Invalid source slot")?;
                if slot > 4 {
                    return Err("Invalid source slot".into());
                }
                return Ok(Condition::SourceSlot(slot));
            }
            if let Some(json) = s.strip_prefix("SOUL_NAMES ") {
                #[derive(Deserialize)]
                #[serde(deny_unknown_fields)]
                struct Names {
                    names: Vec<String>,
                    all: bool,
                }
                let n: Names =
                    serde_json::from_str(json).map_err(|e| format!("Invalid soul names: {e}"))?;
                if n.names.is_empty() || n.names.len() > 10 {
                    return Err("Invalid soul names".into());
                }
                return Ok(Condition::SoulNames {
                    names: n.names,
                    all: n.all,
                });
            }
            if s == "BATTLE_HIT" || s == "BATTLE_MISSED" {
                return Ok(Condition::BattleHit(s == "BATTLE_HIT"));
            }
            if s == "SOURCE_ATTACKING" || s == "SOURCE_ATTACKING_VANGUARD" {
                return Ok(Condition::SourceAttacking {
                    vanguard: s.ends_with("VANGUARD"),
                });
            }
            if let Some(json) = s.strip_prefix("COMPARE_COUNTS ") {
                #[derive(Deserialize)]
                #[serde(deny_unknown_fields)]
                struct Comparison {
                    left: CountQuery,
                    right: CountQuery,
                    less: bool,
                    #[serde(default)]
                    inclusive: bool,
                }
                let c: Comparison = serde_json::from_str(json)
                    .map_err(|e| format!("Invalid count comparison: {e}"))?;
                validate_query(&c.left)?;
                validate_query(&c.right)?;
                return Ok(Condition::CompareCounts {
                    left: c.left,
                    right: c.right,
                    less: c.less,
                    inclusive: c.inclusive,
                });
            }
            if let Some(json) = s.strip_prefix("RETIRED_THIS_TURN ") {
                return serde_json::from_str(json)
                    .map(|f| Condition::RetiredThisTurn {
                        filter: f,
                        opponent: false,
                    })
                    .map_err(|e| format!("Invalid retirement history filter: {e}"));
            }
            if s == "BOOSTED_VANGUARD" {
                return Ok(Condition::BoostedVanguard);
            }
            if let Some(json) = s.strip_prefix("BOOSTED_FILTER ") {
                return serde_json::from_str(json)
                    .map(Condition::BoostedFilter)
                    .map_err(|e| format!("Invalid boost filter: {e}"));
            }
            if let Some(stage) = s.strip_prefix("DURING ") {
                if !["main", "battle", "end"].contains(&stage) {
                    return Err("Invalid phase requirement".into());
                }
                return Ok(Condition::During(stage.into()));
            }
            if let Some(json) = s.strip_prefix("WATCH ") {
                let event: WatchPattern = serde_json::from_str(json)
                    .map_err(|e| format!("Invalid event pattern: {e}"))?;
                if ![
                    "placed",
                    "soul",
                    "draw",
                    "bound",
                    "returned",
                    "drive",
                    "rested",
                    "locked",
                    "unlocked",
                    "retired",
                    "stood",
                    "damage",
                    "guardian_drop",
                    "soul_drop",
                    "attack",
                    "hit",
                    "battle_end",
                ]
                .contains(&event.kind.as_str())
                {
                    return Err("Invalid event kind".into());
                }
                return Ok(Condition::Watch(event));
            }
            if let Some(json) = s.strip_prefix("REVEALED_CARD ") {
                return serde_json::from_str(json)
                    .map(Condition::RevealedCard)
                    .map_err(|e| format!("Invalid revealed-card filter: {e}"));
            }
            if let Some(bounds) = s.strip_prefix("BATTLE_NUMBER ") {
                let (a, b) = bounds.split_once(':').ok_or("Invalid battle bounds")?;
                let min = a.parse().map_err(|_| "Invalid battle minimum")?;
                let max = b.parse().map_err(|_| "Invalid battle maximum")?;
                if min == 0 || min > max {
                    return Err("Invalid battle bounds".into());
                }
                return Ok(Condition::BattleNumber { min, max });
            }
            if let Some(zone) = s.strip_prefix("PLACED_FROM ") {
                return serde_json::from_str::<CardZone>(&format!("\"{zone}\""))
                    .map(Condition::PlacedFrom)
                    .map_err(|e| format!("Invalid placement zone: {e}"));
            }
            if let Some(json) = s.strip_prefix("COUNT ") {
                let condition: CountRequirement = serde_json::from_str(json)
                    .map_err(|e| format!("Invalid count condition: {e}"))?;
                validate_query(&condition.query)?;
                if condition.min.is_none() && condition.max.is_none()
                    || condition.min.zip(condition.max).is_some_and(|(a, b)| a > b)
                {
                    return Err("Invalid count bounds".into());
                }
                return Ok(Condition::Count(condition));
            }
            if let Some(n) = s.strip_prefix("DAMAGE>=") {
                return n
                    .parse::<u8>()
                    .map(|n| Condition::DamageAtLeast(n as usize))
                    .map_err(|_| format!("Invalid condition: {s}"));
            }
            if let Some(name) = s.strip_prefix("VG_CLAN=").filter(|s| !s.is_empty()) {
                return Ok(Condition::VanguardClan(name.into()));
            }
            if let Some(name) = s.strip_prefix("SOUL_HAS=").filter(|s| !s.is_empty()) {
                return Ok(Condition::SoulHas(name.into()));
            }
            if let Some(name) = s
                .strip_prefix("VG_NAME_CONTAINS=")
                .filter(|s| !s.is_empty())
            {
                return Ok(Condition::VanguardNameContains(name.into()));
            }
            if let Some(name) = s.strip_prefix("BOOSTED_NAME=").filter(|s| !s.is_empty()) {
                return Ok(Condition::BoostedName(name.into()));
            }
            if let Some(clan) = s
                .strip_prefix("ANY_DIFFERENT_CLAN=")
                .filter(|s| !s.is_empty())
            {
                return Ok(Condition::AnyDifferentClan(clan.into()));
            }
            if s == "MORE_REARS_THAN_OPPONENT" {
                return Ok(Condition::MoreRearsThanOpponent);
            }
            if let Some(rest) = s.strip_prefix("FRIENDLY_KEYWORD=") {
                let (clan, keyword) = rest
                    .split_once(';')
                    .filter(|(c, k)| !c.is_empty() && !k.is_empty())
                    .ok_or_else(|| format!("Invalid condition: {s}"))?;
                return Ok(Condition::FriendlyKeyword {
                    clan: clan.into(),
                    keyword: keyword.into(),
                });
            }
            if let Some(rest) = s.strip_prefix("OTHER_REARS>=") {
                let (n, clan) = rest
                    .split_once(";CLAN=")
                    .filter(|(_, c)| !c.is_empty())
                    .ok_or_else(|| format!("Invalid condition: {s}"))?;
                return Ok(Condition::OtherRearsAtLeast {
                    clan: clan.into(),
                    count: n
                        .parse::<u8>()
                        .map_err(|_| format!("Invalid condition: {s}"))?
                        as usize,
                });
            }
            if let Some(name) = s.strip_prefix("VG_NAME=").filter(|s| !s.is_empty()) {
                return Ok(Condition::VanguardName(name.into()));
            }
            if let Some(name) = s.strip_prefix("VG_NOT_NAME=").filter(|s| !s.is_empty()) {
                return Ok(Condition::VanguardNotName(name.into()));
            }
            if let Some(k) = s.strip_prefix("BOOSTED_KEYWORD=") {
                return Ok(Condition::BoostedKeyword(k.into()));
            }
            if let Some(c) = s.strip_prefix("BOOSTED_CLAN=") {
                return Ok(Condition::BoostedClan(c.into()));
            }
            if let Some(c) = s.strip_prefix("BOOSTER_CLAN=") {
                return Ok(Condition::BoosterClan(c.into()));
            }
            if s == "ATTACK_TARGET_REAR" {
                return Ok(Condition::AttackTargetRear);
            }
            if s == "ATTACK_TARGET_VANGUARD" {
                return Ok(Condition::AttackTargetVanguard);
            }
            if s == "OPPONENT_TURN" {
                return Ok(Condition::OpponentTurn);
            }
            if s == "OWN_TURN" {
                return Ok(Condition::OwnTurn);
            }
            if let Some(clan) = s.strip_prefix("NO_OTHER_CLAN=").filter(|s| !s.is_empty()) {
                return Ok(Condition::NoOtherClan(clan.into()));
            }
            if s == "RIDING_SAME_CLAN" {
                return Ok(Condition::RidingSameClan);
            }
            Err(format!("Unsupported condition: {s}"))
        })
        .collect::<Result<Vec<_>, _>>()?;
    let effects = raw
        .effects
        .iter()
        .map(|s| parse_effect(s, depth))
        .collect::<Result<Vec<_>, _>>()?;
    if effects
        .iter()
        .any(|e| matches!(e, Effect::AdditionalClan(_) | Effect::ClanAura { .. }))
        && (timing != Timing::Continuous || !conditions.is_empty())
    {
        return Err("Conditional clan dependencies need an explicit trait layer".into());
    }
    if timing == Timing::Continuous && (counter_blast > 0 || !costs.is_empty()) {
        return Err("Continuous rules cannot have activation costs".into());
    }
    if timing != Timing::Continuous
        && effects
            .iter()
            .any(|e| matches!(e, Effect::ContinuousGrant { .. }))
    {
        return Err("Continuous grants require CONT timing".into());
    }
    if timing == Timing::Continuous
        && conditions
            .iter()
            .any(|c| matches!(c,Condition::Stat(s) if s.stat!="critical" || s.who!="self"))
    {
        return Err("Unsupported continuous stat dependency".into());
    }
    if timing == Timing::Continuous
        && conditions.iter().any(|c| matches!(c, Condition::Stat(_)))
        && effects
            .iter()
            .any(|e| matches!(e, Effect::Critical(_) | Effect::ContinuousGrant { .. }))
    {
        return Err("Cyclic continuous stat dependency".into());
    }
    Ok(Ability {
        id: raw.id,
        label: raw.label,
        timing,
        zones,
        phase,
        counter_blast,
        counter_blast_filters,
        costs,
        conditions,
        effects,
        printed_index: raw.printed_index,
        printed_text: raw.printed_text,
        unsupported: raw.unsupported,
        optional: raw.optional,
        once_per_turn: raw.once_per_turn,
        consume_on_resolution: raw.consume_on_resolution,
    })
}
