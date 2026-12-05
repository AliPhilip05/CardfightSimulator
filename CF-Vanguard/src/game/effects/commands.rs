//! Parsing effect commands and nested selections.
use super::*;

pub(super) fn compile_actions(actions: &mut [UnitAction], depth: usize) -> Result<(), String> {
    if actions
        .iter()
        .any(|a| matches!(a,UnitAction::EndTurn{draw,..} if *draw>50))
    {
        return Err("Invalid deferred draw count".into());
    }
    for action in actions {
        if let UnitAction::EndTurnMoveThen { then, compiled, .. } = action {
            if then.is_empty() || then.len() > 16 || depth >= 8 {
                return Err("Invalid deferred continuation".into());
            }
            *compiled = then
                .iter()
                .map(|text| parse_effect(text, depth + 1))
                .collect::<Result<Vec<_>, _>>()?;
        }
        if let UnitAction::Grant {
            skill, compiled, ..
        } = action
        {
            let nested: RawAbility = serde_json::from_value(skill.clone())
                .map_err(|e| format!("Invalid selected grant: {e}"))?;
            let ability = compile_at_depth(nested, depth + 1)?;
            if ability.unsupported.is_some() {
                return Err("Cannot grant an unsupported skill".into());
            }
            *compiled = Some(Box::new(ability));
        }
    }
    Ok(())
}

pub(super) fn parse_effect(text: &str, depth: usize) -> Result<Effect, String> {
    if text == "EXTRA_DRIVE" {
        return Ok(Effect::ExtraDrive);
    }
    if text == "DIRECT_DAMAGE_OPPONENT" {
        return Ok(Effect::DirectDamageOpponent);
    }
    if let Some(effect) = extended::parse(text, depth)? {
        return Ok(effect);
    }
    if text == "BATTLE_ALL_FRONT" {
        return Ok(Effect::BattleAllFront);
    }
    if text == "PREVENT_BATTLE_DAMAGE" {
        return Ok(Effect::PreventBattleDamage);
    }
    if let Some(n) = text.strip_prefix("ATTACKER_BATTLE_POWER ") {
        let n: i32 = n.parse().map_err(|_| "Invalid attacking-unit power")?;
        if n.abs() > 1_000_000 {
            return Err("Attacking-unit power too large".into());
        }
        return Ok(Effect::AttackerBattlePower(n));
    }
    if let Some(json) = text.strip_prefix("REDIRECT_ATTACK ") {
        return serde_json::from_str(json)
            .map(Effect::RedirectAttack)
            .map_err(|e| format!("Invalid attack redirect: {e}"));
    }
    if let Some(json) = text.strip_prefix("RETIRE_GUARDIAN ") {
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Retirement {
            #[serde(default)]
            nullify_protection: bool,
        }
        let r: Retirement =
            serde_json::from_str(json).map_err(|e| format!("Invalid guardian retirement: {e}"))?;
        return Ok(Effect::RetireGuardian {
            nullify_protection: r.nullify_protection,
        });
    }
    if let Some(json) = text.strip_prefix("DISCARD_CARDS ") {
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Discard {
            count: usize,
            up_to: bool,
            #[serde(default)]
            opponent: bool,
            #[serde(default)]
            filter: TargetFilter,
        }
        let d: Discard =
            serde_json::from_str(json).map_err(|e| format!("Invalid discard selection: {e}"))?;
        if d.count == 0 || d.count > 50 {
            return Err("Invalid discard bounds".into());
        }
        return Ok(Effect::DiscardCards {
            count: d.count,
            up_to: d.up_to,
            opponent: d.opponent,
            filter: d.filter,
        });
    }
    if let Some(json) = text.strip_prefix("REVEAL_CARDS ") {
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Reveal {
            count: usize,
            up_to: bool,
            #[serde(default)]
            filter: TargetFilter,
        }
        let r: Reveal =
            serde_json::from_str(json).map_err(|e| format!("Invalid reveal selection: {e}"))?;
        if r.count == 0 || r.count > 50 {
            return Err("Invalid reveal bounds".into());
        }
        return Ok(Effect::RevealCards {
            count: r.count,
            up_to: r.up_to,
            filter: r.filter,
        });
    }
    if let Some(clan) = text
        .strip_prefix("ADDITIONAL_CLAN ")
        .filter(|s| !s.is_empty())
    {
        return Ok(Effect::AdditionalClan(clan.into()));
    }
    if let Some(json) = text.strip_prefix("CLAN_AURA ") {
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Aura {
            clan: String,
            filter: TargetFilter,
        }
        let aura: Aura =
            serde_json::from_str(json).map_err(|e| format!("Invalid clan aura: {e}"))?;
        if aura.clan.is_empty() || aura.filter.clan.is_some() {
            return Err("Invalid or recursive clan aura".into());
        }
        return Ok(Effect::ClanAura {
            clan: aura.clan,
            filter: aura.filter,
        });
    }
    if text == "TURN_ALL_DAMAGE_FACE_UP" {
        return Ok(Effect::TurnAllDamageFaceUp);
    }
    if let Some(json) = text.strip_prefix("SHIELD_PER_COUNT ") {
        let scale: ScaledPower =
            serde_json::from_str(json).map_err(|e| format!("Invalid shield count: {e}"))?;
        validate_query(&scale.query)?;
        return Ok(Effect::ShieldPerCount {
            amount: scale.amount,
            query: scale.query,
        });
    }
    if text == "WIN" {
        return Ok(Effect::Win);
    }
    if text == "UNLOCK_ALL" {
        return Ok(Effect::UnlockAll);
    }
    if text == "OMEGA_LOCK_OPPONENT" {
        return Ok(Effect::OmegaLockOpponent);
    }
    if text == "RIDE_SOURCE" {
        return Ok(Effect::RideSource);
    }
    if text == "NULLIFY_OPPONENT_TRIGGERS" {
        return Ok(Effect::NullifyOpponentTriggers);
    }
    if text == "ATTACK_BACK_ROW" || text == "ATTACK_BACK_ROW_SAME_COLUMN" {
        return Ok(Effect::AttackBackRow {
            same_column: text.ends_with("SAME_COLUMN"),
        });
    }
    if text == "BOOST_VANGUARD_ONLY" {
        return Ok(Effect::BoostVanguardOnly);
    }
    if let Some(json) = text.strip_prefix("BOOST_RESTRICTION ") {
        return serde_json::from_str(json)
            .map(Effect::BoostRestriction)
            .map_err(|e| format!("Invalid boost filter: {e}"));
    }
    if let Some(json) = text.strip_prefix("DECK_LIMIT ") {
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Limit {
            name: String,
            count: usize,
        }
        let l: Limit =
            serde_json::from_str(json).map_err(|e| format!("Invalid deck limit: {e}"))?;
        if l.name.is_empty() || l.count == 0 || l.count > 50 {
            return Err("Invalid deck limit".into());
        }
        return Ok(Effect::DeckLimit {
            name: l.name,
            count: l.count,
        });
    }
    if let Some(json) = text.strip_prefix("SOURCE_ACTIONS ") {
        let mut actions: Vec<UnitAction> =
            serde_json::from_str(json).map_err(|e| format!("Invalid source actions: {e}"))?;
        if actions.is_empty() || actions.len() > 16 {
            return Err("Invalid source action count".into());
        }
        compile_actions(&mut actions, depth)?;
        return Ok(Effect::SourceActions(actions));
    }
    if let Some(json) = text.strip_prefix("EVENT_ACTIONS ") {
        let command = format!("CHOOSE_UNITS {{\"count\":1,\"rear_only\":true,\"actions\":{json}}}");
        let Effect::ChooseUnits(c) = parse_effect(&command, depth + 1)? else {
            return Err("Invalid event action".into());
        };
        return Ok(Effect::EventActions(c.actions));
    }
    if let Some(zone) = text.strip_prefix("MOVE_EVENT_BOTTOM ") {
        return serde_json::from_str(&format!("\"{zone}\""))
            .map(Effect::MoveEventBottom)
            .map_err(|e| format!("Invalid event destination: {e}"));
    }
    if text == "NO_INTERCEPT" {
        return Ok(Effect::NoIntercept);
    }
    if let Some(json) = text.strip_prefix("GUARD_HAND_RESTRICTION ") {
        return serde_json::from_str(json)
            .map(Effect::GuardHandRestriction)
            .map_err(|e| format!("Invalid guard filter: {e}"));
    }
    if let Some(zone) = text.strip_prefix("MOVE_EVENT ") {
        return serde_json::from_str(&format!("\"{zone}\""))
            .map(Effect::MoveEvent)
            .map_err(|e| format!("Invalid event destination: {e}"));
    }
    if text == "REPOSITION_SELF" {
        return Ok(Effect::RepositionSelf);
    }
    if let Some(json) = text.strip_prefix("CALL_SOURCE_PLAN ") {
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Plan {
            #[serde(default)]
            actions: Vec<UnitAction>,
            #[serde(default)]
            same_column: bool,
        }
        let mut p: Plan =
            serde_json::from_str(json).map_err(|e| format!("Invalid source call: {e}"))?;
        if p.actions.len() > 16 {
            return Err("Invalid source call actions".into());
        }
        compile_actions(&mut p.actions, depth)?;
        return Ok(Effect::CallSourcePlan {
            actions: p.actions,
            same_column: p.same_column,
        });
    }
    if text == "CALL_SOURCE" {
        return Ok(Effect::CallSource);
    }
    if let Some(json) = text.strip_prefix("CLAUSE ") {
        let raw: RawAbility =
            serde_json::from_str(json).map_err(|e| format!("Invalid clause: {e}"))?;
        let ability = compile_at_depth(raw, depth + 1)?;
        if ability.unsupported.is_some() || ability.once_per_turn {
            return Err("Invalid nested clause".into());
        }
        return Ok(Effect::Clause(Box::new(ability)));
    }

    if let Some(json) = text.strip_prefix("TURN_DAMAGE ") {
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Choice {
            count: usize,
            up_to: bool,
            face_up: bool,
        }
        let c: Choice =
            serde_json::from_str(json).map_err(|e| format!("Invalid damage choice: {e}"))?;
        if c.count == 0 || c.count > 50 {
            return Err("Invalid damage choice count".into());
        }
        return Ok(Effect::TurnDamage {
            count: c.count,
            up_to: c.up_to,
            face_up: c.face_up,
        });
    }

    if let Some(json) = text.strip_prefix("SEARCH_CHOSEN_NAMES ") {
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Search {
            plan: serde_json::Value,
            per_unit: bool,
        }
        let s: Search =
            serde_json::from_str(json).map_err(|e| format!("Invalid selected-name search: {e}"))?;
        let Effect::SearchCall(plan) = parse_effect(&format!("SEARCH_CALL {}", s.plan), depth)?
        else {
            unreachable!()
        };
        return Ok(Effect::SearchChosenNames {
            plan,
            per_unit: s.per_unit,
        });
    }
    if let Some(json) = text.strip_prefix("SEARCH_CALL ") {
        let mut call: SearchCall =
            serde_json::from_str(json).map_err(|e| format!("Invalid search call: {e}"))?;
        if call.reveal && call.top.is_none()
            || call.reveal && call.reveal_selected
            || call.count == 0
            || call.count > 5
            || call.top.is_some_and(|n| n == 0 || n > 50)
            || call.from != CardZone::Deck
                && (call.top.is_some()
                    || call.shuffle
                        && !matches!(
                            call.destination,
                            SearchDestination::DeckTop | SearchDestination::DeckBottom
                        )
                    || call.bottom_rest
                    || call.top_rest)
            || call.from == CardZone::Deck && call.top.is_none() && !call.shuffle
            || (call.bottom_rest || call.top_rest || call.drop_rest && call.from != CardZone::Bind)
                && call.top.is_none()
            || (call.drop_rest as u8 + call.bottom_rest as u8 + call.top_rest as u8) > 1
            || call.event_column && !call.same_column
            || call.required_names.len() > 5
            || !call.required_names.is_empty() && call.required_names.len() != call.count
            || call.face_up.is_some() && !matches!(call.from, CardZone::Damage | CardZone::Bind)
            || call.required_grades.len() > 5
            || call.required_grades.iter().any(|g| *g > 5)
            || call
                .required_grades
                .iter()
                .enumerate()
                .any(|(i, g)| call.required_grades[..i].contains(g))
            || !call.required_grades.is_empty()
                && (!call.up_to
                    || call.required_grades.len() != call.count
                    || !call.required_names.is_empty())
            || call.grade_budget.is_some_and(|n| n > 20)
            || call.shuffle_first
                && (!call.shuffle
                    || call.from != CardZone::Deck
                    || call.destination != SearchDestination::DeckTop)
            || call.source_power && call.destination != SearchDestination::Rear
            || call.same_grade_as_vanguard && call.destination != SearchDestination::Vanguard
            || call.miss_destination.is_some()
                && (call.top != Some(1)
                    || !call.reveal
                    || call.count != 1
                    || !matches!(
                        call.miss_destination,
                        Some(
                            SearchDestination::Drop
                                | SearchDestination::Soul
                                | SearchDestination::Hand
                        )
                    ))
            || call.repeat_if_called
                && (call.top != Some(1)
                    || call.destination != SearchDestination::Rear
                    || !call.open_only
                    || !call.up_to
                    || call.count != 1
                    || !call.bottom_rest)
        {
            return Err("Unsupported search-call bounds or remainder ordering".into());
        }
        if call.actions.len() > 16
            || !call.actions.is_empty() && call.destination != SearchDestination::Rear
        {
            return Err("Invalid call follow-up".into());
        }
        compile_actions(&mut call.actions, depth)?;
        return Ok(Effect::SearchCall(call));
    }
    if let Some(json) = text.strip_prefix("COPY_NAME_CALL ") {
        return serde_json::from_str(json)
            .map(Effect::CopyNameSearchCall)
            .map_err(|e| format!("Invalid copied-name selector: {e}"));
    }
    if let Some(json) = text.strip_prefix("VANGUARD_BONUS ") {
        let b: VanguardBonus =
            serde_json::from_str(json).map_err(|e| format!("Invalid Vanguard bonus: {e}"))?;
        return Ok(Effect::VanguardBonus {
            power: b.power,
            critical: b.critical,
        });
    }
    if let Some(json) = text.strip_prefix("POWER_PER_COUNT ") {
        let scale: ScaledPower =
            serde_json::from_str(json).map_err(|e| format!("Invalid count power: {e}"))?;
        validate_query(&scale.query)?;
        return Ok(Effect::PowerPerCount {
            amount: scale.amount,
            query: scale.query,
        });
    }
    if let Some(json) = text.strip_prefix("CONT_GRANT ") {
        let raw: RawContinuousGrant =
            serde_json::from_str(json).map_err(|e| format!("Invalid continuous grant: {e}"))?;
        let ability = compile_at_depth(raw.ability, depth + 1)?;
        if ability.unsupported.is_some() {
            return Err("Cannot grant an unsupported skill".into());
        }
        let target = match raw.target.as_str() {
            "self" => Target::SelfUnit,
            "friendly" if raw.front_only || raw.rear_only => Target::Selection {
                other: raw.other,
                filter: raw.filter,
                rear_only: raw.rear_only,
                front_only: raw.front_only,
            },
            "friendly" => Target::Friendly {
                other: raw.other,
                filter: raw.filter,
            },
            _ => return Err("Invalid continuous grant target".into()),
        };
        return Ok(Effect::ContinuousGrant {
            ability: Box::new(ability),
            target,
        });
    }
    if let Some(json) = text.strip_prefix("MOVE_CARD ") {
        return Ok(Effect::MoveCard(parse_card_move(json)?));
    }
    if let Some(json) = text.strip_prefix("END_TURN_MOVE_CARD ") {
        return Ok(Effect::EndTurnCardMove(parse_card_move(json)?));
    }
    if text == "REVEAL_TOP_DAMAGE NO_TRIGGER" {
        return Ok(Effect::RevealTopDamage);
    }
    match text {
        "STAND SELF" => return Ok(Effect::StandSelf),
        "RETURN SELF HAND" => return Ok(Effect::MoveSelfHand),
        "MOVE SELF DROP" => return Ok(Effect::MoveSelfDrop),
        "MOVE SELF SOUL" => return Ok(Effect::MoveSelfSoul),
        "MOVE SELF DECK_TOP" => return Ok(Effect::MoveSelfDeck { bottom: false }),
        "MOVE SELF DECK_BOTTOM" => return Ok(Effect::MoveSelfDeck { bottom: true }),
        _ => {}
    }
    for (prefix, battle_only) in [("GRANT_SELF_TURN ", false), ("GRANT_SELF_BATTLE ", true)] {
        if let Some(json) = text.strip_prefix(prefix) {
            let raw: RawAbility =
                serde_json::from_str(json).map_err(|e| format!("Invalid granted skill: {e}"))?;
            let ability = compile_at_depth(raw, depth + 1)?;
            if ability.unsupported.is_some() {
                return Err("Cannot grant an unsupported skill".into());
            }
            return Ok(Effect::GrantSelf {
                ability: Box::new(ability),
                battle_only,
            });
        }
    }
    if let Some(json) = text.strip_prefix("CHOOSE_UNITS ") {
        let mut choice: UnitChoice =
            serde_json::from_str(json).map_err(|e| format!("Invalid unit selection: {e}"))?;
        if choice.count == 0
            || choice.count > if choice.both_players { 12 } else { 6 }
            || choice.actions.is_empty()
            || choice.actions.len() > 16
            || choice.actions.iter().any(|a| {
                matches!(
                    a,
                    UnitAction::Retire
                        | UnitAction::Lock
                        | UnitAction::Move { .. }
                        | UnitAction::EndTurnMove { .. }
                        | UnitAction::EndTurnMoveThen { .. }
                        | UnitAction::Ride { .. }
                        | UnitAction::EndTurn { retire: true, .. }
                ) && !choice.rear_only
            })
            || choice
                .actions
                .iter()
                .any(|a| matches!(a, UnitAction::EndTurn {draw,..} if *draw > 50))
            || choice
                .filter
                .min_grade
                .zip(choice.filter.max_grade)
                .is_some_and(|(a, b)| a > b)
        {
            return Err("Invalid unit selection bounds or retirement zone".into());
        }
        compile_actions(&mut choice.actions, depth)?;
        return Ok(Effect::ChooseUnits(choice));
    }
    match text {
        "DISCARD" | "DISCARD 1" => return Ok(Effect::Discard),
        "LOSE SELF RESTRAINT" => return Ok(Effect::LoseRestraint),
        "LORD" => return Ok(Effect::Lord),
        "RESTRAINT" => return Ok(Effect::Restraint),
        "NO_REAR_ATTACK" => return Ok(Effect::NoRearAttack),
        "NO_BOOST" => return Ok(Effect::NoBoost),
        "SENTINEL" => return Ok(Effect::Sentinel),
        "REST SELF" => return Ok(Effect::RestSelf),
        "RETIRE SELF" => return Ok(Effect::RetireField(Cost::RetireSelf)),
        "RETIRE UNIT" => return Ok(Effect::RetireField(Cost::RetireUnit)),
        "RETIRE OTHER" => return Ok(Effect::RetireField(Cost::RetireOther)),
        _ => {}
    }

    if text == "CALL RIDDEN_SELF" {
        return Ok(Effect::CallRiddenSelf);
    }
    if let Some(count) = text.strip_prefix("SOUL_CHARGE ") {
        return count
            .parse::<u8>()
            .map(|n| Effect::SoulCharge(n as usize))
            .map_err(|_| format!("Invalid Soul-Charge: {text}"));
    }
    let mut sections = text.split(';');
    let parts = sections
        .next()
        .unwrap_or("")
        .split_whitespace()
        .collect::<Vec<_>>();
    let mut filter = TargetFilter::default();
    let mut names = Vec::new();
    let mut top = None;
    for section in sections {
        let section = section.trim();
        if let Some(n) = section.strip_prefix("TOP=") {
            top = Some(n.parse::<u8>().map_err(|_| "Invalid search window")? as usize);
        } else if let Some(name) = section.strip_prefix("NAME=").filter(|s| !s.is_empty()) {
            names.push(name.to_owned());
        } else if let Some(clan) = section.strip_prefix("CLAN=").filter(|s| !s.is_empty()) {
            filter.clan = Some(clan.into());
        } else if let Some(grade) = section.strip_prefix("GRADE<=") {
            filter.max_grade = Some(
                grade
                    .parse()
                    .map_err(|_| format!("Invalid grade: {text}"))?,
            );
        } else if let Some(grade) = section.strip_prefix("GRADE>=") {
            filter.min_grade = Some(
                grade
                    .parse()
                    .map_err(|_| format!("Invalid grade: {text}"))?,
            );
        } else {
            return Err(format!("Unsupported effect filter: {section}"));
        }
    }
    if (!names.is_empty() || top.is_some()) && parts.as_slice() != ["SEARCH", "DECK", "HAND"] {
        return Err(format!("NAME filters apply only to deck searches: {text}"));
    }
    if filter
        .min_grade
        .zip(filter.max_grade)
        .is_some_and(|(min, max)| min > max)
    {
        return Err(format!("Contradictory grade filter: {text}"));
    }
    let amount = |n: &str| {
        n.parse::<i32>()
            .map_err(|_| format!("Invalid effect amount: {text}"))
    };
    match parts.as_slice() {
        ["PREVENT_HIT"] => Ok(Effect::PreventHit(filter)),
        ["SEARCH", "DECK", "HAND"] => Ok(Effect::SearchDeckHand { top, names, filter }),
        ["BATTLE_POWER", "BOOSTED", n] if filter == TargetFilter::default() => {
            Ok(Effect::BoostedBattlePower(amount(n)?))
        }
        ["BATTLE_POWER", "SELF", n] if filter == TargetFilter::default() => {
            Ok(Effect::BattlePower(amount(n)?))
        }
        ["POWER_PER_REAR", n] => Ok(Effect::PowerPerRear {
            amount: amount(n)?,
            filter,
        }),
        ["POWER", target, n] => {
            let target = match *target {
                "SELF" if filter == TargetFilter::default() => Target::SelfUnit,
                "FRIENDLY" => Target::Friendly {
                    other: false,
                    filter,
                },
                "OTHER_FRIENDLY" => Target::Friendly {
                    other: true,
                    filter,
                },
                _ => return Err(format!("Unsupported power target: {text}")),
            };
            Ok(Effect::Power {
                amount: amount(n)?,
                target,
            })
        }
        ["BATTLE_CRITICAL", "SELF", n] if filter == TargetFilter::default() => {
            Ok(Effect::BattleCritical(amount(n)?))
        }
        ["SHIELD", "SELF", n] if filter == TargetFilter::default() => {
            Ok(Effect::ShieldSelf(amount(n)?))
        }
        ["CRITICAL", "SELF", n] if filter == TargetFilter::default() => {
            Ok(Effect::Critical(amount(n)?))
        }
        ["DRAW", n] if filter == TargetFilter::default() => {
            let count = n
                .parse::<u8>()
                .map_err(|_| format!("Invalid draw count: {text}"))?;
            Ok(Effect::Draw(count as usize))
        }
        ["RETIRE", "OPPONENT_REAR"] => Ok(Effect::Retire(filter)),
        ["GRANT", "SELF", "RESTAND_ON_REAR_HIT"] if filter == TargetFilter::default() => {
            Ok(Effect::RestandOnRearHit)
        }
        ["LOSE", "SELF", "TWIN_DRIVE"] if filter == TargetFilter::default() => {
            Ok(Effect::LoseTwinDrive)
        }
        _ => Err(format!("Unsupported effect keyword: {text}")),
    }
}

pub(super) fn validate_query(q: &CountQuery) -> Result<(), String> {
    let mut unique = std::collections::HashSet::new();
    if q.bound_by_self && q.zones != vec![QueryZone::Bind]
        || q.slots.iter().any(|&i| i > 4)
        || q.locked == Some(true)
            && (q.filter != TargetFilter::default() || q.unique_names || q.same_name)
        || q.locked.is_some() && q.zones != vec![QueryZone::Rear]
        || !q.slots.is_empty() && q.zones != vec![QueryZone::Rear]
        || q.open && (q.filter != TargetFilter::default() || q.zones != vec![QueryZone::Rear])
        || q.unique_names && q.zones != vec![QueryZone::Rear]
        || q.zones.is_empty()
        || q.zones.iter().any(|z| !unique.insert(format!("{z:?}")))
        || q.filter
            .min_grade
            .zip(q.filter.max_grade)
            .is_some_and(|(a, b)| a > b)
    {
        return Err("Invalid count-query zones or filter".into());
    }
    Ok(())
}

pub(super) fn parse_card_move(json: &str) -> Result<CardMove, String> {
    let m: CardMove = serde_json::from_str(json).map_err(|e| format!("Invalid card move: {e}"))?;
    if m.from == m.to
        || m.filter
            .min_grade
            .zip(m.filter.max_grade)
            .is_some_and(|(a, b)| a > b)
    {
        return Err("Invalid card move zones or grade filter".into());
    }
    Ok(m)
}
