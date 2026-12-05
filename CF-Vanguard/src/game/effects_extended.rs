//! Shared effect instructions for choices, dependent reveals and counted actions.
use super::*;
pub(super) fn parse(text: &str, depth: usize) -> Result<Option<Effect>, String> {
    let effect = match text {
        "CALL_SOURCE_OPEN" => Some(Effect::CallSourceOpen),
        "FIELD_TO_DECK_ORDER" => Some(Effect::FieldToDeckOrder),
        "RETURN_BOUND_AT_END" => Some(Effect::ReturnBoundAtEnd),
        "PAID_RETIRED_POWER" => Some(Effect::PaidRetiredPower),
        "RETURN_REMEMBERED_NAMES" => Some(Effect::ReturnRememberedNames),
        "CALL_SOURCE_GUARDIAN" => Some(Effect::CallSourceGuardian),
        "NO_NORMAL_RIDE" => Some(Effect::NoNormalRide { opponent: false }),
        "NO_NORMAL_RIDE_OPPONENT" => Some(Effect::NoNormalRide { opponent: true }),
        "SHUFFLE_DECK" => Some(Effect::ShuffleDeck),
        "REVEAL_SOURCE" => Some(Effect::RevealSource),
        "REVEAL_TOP" => Some(Effect::RevealTop),
        "REVEAL_TOP_DAMAGE FACE_DOWN" => Some(Effect::RevealTopDamageFaceDown),
        _ => None,
    };
    if effect.is_some() {
        return Ok(effect);
    }
    if let Some(json) = text
        .strip_prefix("REMEMBERED_ACTIONS ")
        .or_else(|| text.strip_prefix("BOOSTED_ACTIONS "))
    {
        let mut actions: Vec<UnitAction> =
            serde_json::from_str(json).map_err(|e| format!("Invalid remembered actions: {e}"))?;
        compile_actions(&mut actions, depth)?;
        return Ok(Some(if text.starts_with("BOOSTED_ACTIONS ") {
            Effect::BoostedActions(actions)
        } else {
            Effect::RememberedActions(actions)
        }));
    }
    if let Some(json) = text.strip_prefix("SCHEDULE_END ") {
        let commands: Vec<String> =
            serde_json::from_str(json).map_err(|e| format!("Invalid delayed sequence: {e}"))?;
        if depth >= 8 || commands.is_empty() || commands.len() > 16 {
            return Err("Delayed sequence exceeds bounds".into());
        }
        let effects = commands
            .iter()
            .map(|s| parse_effect(s, depth + 1))
            .collect::<Result<Vec<_>, _>>()?;
        return Ok(Some(Effect::ScheduleEnd(effects)));
    }
    if let Some(json) = text.strip_prefix("BIND_HAND ") {
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Bind {
            #[serde(default)]
            opponent: bool,
            #[serde(default)]
            random: bool,
        }
        let b: Bind = serde_json::from_str(json).map_err(|e| format!("Invalid hand bind: {e}"))?;
        return Ok(Some(Effect::BindHand {
            opponent: b.opponent,
            random: b.random,
        }));
    }
    if text == "LOCK_TOP_DECK_OPPONENT" {
        return Ok(Some(Effect::LockTopDeck { opponent: true }));
    }
    if let Some(n) = text.strip_prefix("SCHEDULE_BOUND_RECALL ") {
        let count: usize = n.parse().map_err(|_| "Invalid bound recall count")?;
        if count > 5 {
            return Err("Invalid bound recall count".into());
        }
        return Ok(Some(Effect::ScheduleBoundRecall { count }));
    }
    if let Some(n) = text.strip_prefix("CRITICAL_GAME ") {
        let n: i32 = n.parse().map_err(|_| "Invalid permanent critical")?;
        if n.abs() > 50 {
            return Err("Invalid permanent critical".into());
        }
        return Ok(Some(Effect::CriticalGame(n)));
    }
    if let Some(json) = text.strip_prefix("LOSE_CONTINUOUS ") {
        return serde_json::from_str(json)
            .map(|f| Some(Effect::LoseContinuous(f)))
            .map_err(|e| format!("Invalid continuous-ability selection: {e}"));
    }
    if let Some(json) = text.strip_prefix("GRANT_SELF_GAME ") {
        let raw: RawAbility =
            serde_json::from_str(json).map_err(|e| format!("Invalid permanent grant: {e}"))?;
        let a = compile_at_depth(raw, depth + 1)?;
        if a.unsupported.is_some() {
            return Err("Cannot grant unsupported ability".into());
        }
        return Ok(Some(Effect::GrantSelfGame(Box::new(a))));
    }
    if let Some(json) = text.strip_prefix("CALL_EVENT ") {
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Call {
            #[serde(default)]
            open_only: bool,
        }
        let c: Call = serde_json::from_str(json).map_err(|e| format!("Invalid event call: {e}"))?;
        return Ok(Some(Effect::CallEvent {
            open_only: c.open_only,
        }));
    }
    if let Some(json) = text.strip_prefix("DECLARE_NAME ") {
        return serde_json::from_str(json)
            .map(|f| Some(Effect::DeclareName(f)))
            .map_err(|e| format!("Invalid declared-name filter: {e}"));
    }
    if let Some(zone) = text.strip_prefix("MOVE_REVEALED ") {
        return serde_json::from_str(&format!("\"{zone}\""))
            .map(|z| Some(Effect::MoveLastCard(z)))
            .map_err(|e| format!("Invalid revealed-card destination: {e}"));
    }
    if let Some(json) = text
        .strip_prefix("DRAW_UP_TO ")
        .or_else(|| text.strip_prefix("DRAW_CARDS "))
    {
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Draw {
            count: usize,
            #[serde(default)]
            opponent: bool,
        }
        let d: Draw =
            serde_json::from_str(json).map_err(|e| format!("Invalid draw choice: {e}"))?;
        if d.count == 0 || d.count > 50 {
            return Err("Invalid draw count".into());
        }
        return Ok(Some(if text.starts_with("DRAW_CARDS ") {
            Effect::DrawCards {
                count: d.count,
                opponent: d.opponent,
            }
        } else {
            Effect::DrawUpTo {
                count: d.count,
                opponent: d.opponent,
            }
        }));
    }
    if let Some(json) = text.strip_prefix("REPEAT_COUNT ") {
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Repeat {
            query: CountQuery,
            effects: Vec<String>,
        }
        let r: Repeat =
            serde_json::from_str(json).map_err(|e| format!("Invalid counted effect: {e}"))?;
        validate_query(&r.query)?;
        if depth >= 8 || r.effects.is_empty() || r.effects.len() > 16 {
            return Err("Counted effect exceeds bounds".into());
        }
        let effects = r
            .effects
            .iter()
            .map(|s| parse_effect(s, depth + 1))
            .collect::<Result<Vec<_>, _>>()?;
        return Ok(Some(Effect::RepeatCount {
            query: r.query,
            effects,
        }));
    }
    if let Some(json) = text.strip_prefix("SCALED_STAT ") {
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Scale {
            query: CountQuery,
            amount: i32,
            #[serde(default)]
            critical: bool,
            #[serde(default)]
            battle_only: bool,
            #[serde(default)]
            opponent_vanguard: bool,
        }
        let s: Scale =
            serde_json::from_str(json).map_err(|e| format!("Invalid scaled stat: {e}"))?;
        validate_query(&s.query)?;
        if s.amount.abs() > 1_000_000 {
            return Err("Scaled stat amount exceeds bounds".into());
        }
        return Ok(Some(Effect::ScaledStat {
            query: s.query,
            amount: s.amount,
            critical: s.critical,
            battle_only: s.battle_only,
            opponent_vanguard: s.opponent_vanguard,
        }));
    }
    if let Some(json) = text.strip_prefix("SWAP_UNITS ") {
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Swap {
            #[serde(default)]
            filter: TargetFilter,
            #[serde(default)]
            same_column: bool,
            #[serde(default)]
            with_source: bool,
        }
        let s: Swap = serde_json::from_str(json).map_err(|e| format!("Invalid swap: {e}"))?;
        let choice:UnitChoice=serde_json::from_value(serde_json::json!({"count":if s.with_source{1}else{2},"rear_only":true,"other":s.with_source,"same_column":s.same_column,"filter":s.filter,"actions":[{"kind":if s.with_source{"swap_source"}else{"swap"}}]})).map_err(|e|format!("Invalid swap selection: {e}"))?;
        return Ok(Some(Effect::ChooseUnits(choice)));
    }
    Ok(None)
}
