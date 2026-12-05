//! Human-readable ability labels and summaries.
use super::*;

impl Cost {
    pub fn label(&self) -> &'static str {
        match self {
            Self::DeckTop(_) => "Move the top deck card for the printed cost",
            Self::RevealHand(_)
            | Self::RevealMove(_)
            | Self::RevealSourceDeck(_)
            | Self::RevealSource => "Reveal a matching hand card",
            Self::RestVanguard(_) => "Rest the matching Vanguard",
            Self::BoundMove { .. } => "Move a card bound by this unit’s effect",
            Self::MoveSource(z) => match z {
                CardZone::Soul => "Put this card into soul",
                CardZone::Bind => "Bind this card",
                _ => "Move this card for the printed cost",
            },
            Self::TurnSourceDamage => "Turn this damage card face down",
            Self::FieldMany { .. } => "Choose one or more matching rear-guards for the cost",
            Self::Field(c) => match c.action {
                FieldPayment::Rest => "Rest a matching rear-guard",
                FieldPayment::RestLock => "Rest and lock a matching rear-guard",
                FieldPayment::Lock => "Lock a matching rear-guard",
                FieldPayment::Move { .. } => "Move a matching rear-guard for the printed cost",
            },
            Self::MoveCard(_) | Self::MoveAny(_) => {
                "Choose a matching card for the printed zone payment"
            }
            Self::MoveSelfToSoul => "Put this unit into soul",
            Self::SoulBlast => "Soul-Blast 1",
            Self::DiscardMatching(_) => "Discard a matching hand card",
            Self::Discard => "Discard 1",
            Self::RestSelf => "Rest this unit",
            Self::RetireSelf => "Retire this unit",
            Self::RetireUnit => "Retire a rear-guard",
            Self::RetireMatching(_) => "Retire a matching rear-guard",
            Self::RetireOtherMatching(_) => "Retire another matching rear-guard",
            Self::RetireOther => "Retire another rear-guard",
        }
    }
}

impl Ability {
    pub fn timing_label(&self) -> &'static str {
        match self.timing {
            Timing::Act => "ACT",
            Timing::Intercept
            | Timing::Watch
            | Timing::OnReturned
            | Timing::OnSoulDropped
            | Timing::OnPlace
            | Timing::EndStart
            | Timing::OnRide
            | Timing::AttackStart
            | Timing::RiddenUpon
            | Timing::OnAttack
            | Timing::OnBoost
            | Timing::OnBoosted
            | Timing::OnHit
            | Timing::OnBoostHit
            | Timing::OnGuard
            | Timing::OnAttacked
            | Timing::GuardStart
            | Timing::OnGuardianDropped
            | Timing::OnRetired
            | Timing::StandStart
            | Timing::DrawStart
            | Timing::RideStart
            | Timing::BattleStart
            | Timing::MainStart
            | Timing::DriveReveal
            | Timing::BoostedDriveReveal
            | Timing::BattleEndAttack
            | Timing::BattleEndBoost
            | Timing::BattleEndTarget
            | Timing::Auto => "AUTO",
            Timing::Continuous => "CONT",
        }
    }
    pub fn circle_label(&self) -> String {
        self.zones
            .iter()
            .map(|zone| match zone {
                AbilityZone::Vanguard => "VC",
                AbilityZone::Rear => "RC",
                AbilityZone::Hand => "HAND",
                AbilityZone::Drop => "DROP",
                AbilityZone::Guardian => "GC",
                AbilityZone::Soul => "SOUL",
                AbilityZone::Damage => "DAMAGE",
                AbilityZone::Bind => "BIND",
                AbilityZone::Other => "PRINTED ZONE",
            })
            .collect::<Vec<_>>()
            .join(" / ")
    }
    pub fn cost_label(&self) -> String {
        if self.unsupported.is_some() {
            "See printed cost".into()
        } else if !self.costs.is_empty() {
            let mut labels = Vec::new();
            if self.counter_blast > 0 {
                labels.push(format!("CB{}", self.counter_blast));
            }
            let sb = self.costs.iter().filter(|c| **c == Cost::SoulBlast).count();
            if sb > 0 {
                labels.push(format!("SB{sb}"));
            }
            for cost in &self.costs {
                if *cost != Cost::SoulBlast {
                    labels.push(cost.label().to_owned());
                }
            }
            labels.join(" + ")
        } else if self.counter_blast == 0 {
            "No cost".into()
        } else {
            format!("CB{}", self.counter_blast)
        }
    }
    pub fn summary(&self) -> String {
        if let Some(reason) = &self.unsupported {
            return reason.clone();
        }
        self.effects
            .iter()
            .map(|effect| match effect {
                Effect::CallSourceOpen=>"Call this card to an open rear-guard circle".into(),
                Effect::BoostedActions(_)=>"Apply the following actions to the boosted unit".into(),
                Effect::FieldToDeckOrder=>"Put all rear-guards and locked cards on top of the deck in your chosen order".into(),
                Effect::ReturnBoundAtEnd=>"Return those bound cards at end of turn".into(),
                Effect::RememberedActions(_)=>"Apply the following actions to the chosen units".into(),
                Effect::ScheduleEnd(_)=>"Resolve the remaining effects at end of turn".into(),
                Effect::PaidRetiredPower=>"Add the original power of rear-guards retired for this cost".into(),
                Effect::ReturnRememberedNames=>"Return rear-guards with the selected name to hand".into(),
                Effect::BindHand{random,..}=>if *random{"Bind a random hand card face down and return it at end of turn".into()}else{"Choose a hand card to bind face down until end of turn".into()},
                Effect::LockTopDeck{..}=>"Place the top deck card into a chosen rear circle as a locked card".into(),
                Effect::ScheduleBoundRecall{count}=>format!("At end of turn, recall up to {count} cards bound by this effect and put the others into drop"),
                Effect::DrawCards{count,opponent}=>format!("{} draws {count} cards",if *opponent{"The opponent"}else{"You"}),
                Effect::CriticalGame(n)=>format!("This unit gets {n:+} critical until it leaves the field"),
                Effect::GrantSelfGame(_)=>"This unit gains the printed skill until it leaves the field".into(),
                Effect::NoNormalRide{..}=>"Normal riding is prohibited during this ride phase".into(),
                Effect::CallEvent{..}=>"Call the triggering card to a rear-guard circle".into(),
                Effect::CallSourceGuardian=>"Call this soul card to the guardian circle".into(),
                Effect::LoseContinuous(_)=>"Choose one continuous ability to remove until end of turn".into(),
                Effect::ShuffleDeck=>"Shuffle your deck".into(),
                Effect::ExtraDrive=>"Perform an additional drive check".into(),
                Effect::DirectDamageOpponent=>"Deal one damage to the opponent's Vanguard, with a damage check".into(),
                Effect::DrawUpTo{count,..}=>format!("Choose how many cards to draw, up to {count}"),
                Effect::RepeatCount{..}=>"Repeat the printed action for each matching card".into(),
                Effect::ScaledStat{..}=>"Apply the printed stat bonus using the current matching count".into(),
                Effect::RevealSource=>"Reveal this card without activating triggers".into(),
                Effect::RevealTop=>"Reveal the top deck card without activating triggers".into(),
                Effect::RevealTopDamageFaceDown=>"Reveal the top card and put it face down into damage without triggers".into(),
                Effect::MoveLastCard(z)=>format!("Put the revealed card into {}",z.label()),
                Effect::DeclareName(_)=>"Declare a card name".into(),
                Effect::BattleAllFront=>"This unit battles all opposing front-row units in one attack".into(),
                Effect::PreventBattleDamage=>"This battle deals no damage even if the attack hits".into(),
                Effect::RetireGuardian{nullify_protection}=>if *nullify_protection {"Retire an opposing guardian and nullify its cannot-be-hit effects".into()}else{"Retire an opposing guardian".into()},
                Effect::AttackerBattlePower(n)=>format!("The attacking unit gets {n:+} power until end of battle"),
                Effect::RedirectAttack(_)=>"Change the attacked unit and move all guardians to protect it".into(),
                Effect::DiscardCards{count,opponent,..}=>format!("{} chooses up to {count} hand cards to discard",if *opponent {"The opponent"}else{"You"}),
                Effect::RevealCards{count,..}=>format!("Reveal up to {count} matching hand cards"),
                Effect::RideSource=>"Ride this card as the new Vanguard".into(),
                Effect::NullifyOpponentTriggers=>"The opponent’s trigger effects are nullified".into(),
                Effect::AttackBackRow{same_column}=>if *same_column {"May attack an opposing back-row unit in the same column".into()}else{"May attack opposing back-row units".into()},
                Effect::BoostVanguardOnly=>"This unit can only boost a Vanguard".into(),
                Effect::BoostRestriction(_)=>"This unit cannot boost the matching units".into(),
                Effect::DeckLimit{name,count}=>format!("Up to {count} cards named {name} may be included in your deck"),
                Effect::SourceActions(_)=>"Resolve the printed actions on this unit".into(),
                Effect::EventActions(_)=>"Resolve the printed actions on the triggering unit".into(),
                Effect::MoveEventBottom(z)=>format!("Put the triggering card on the bottom of {}",z.label()),
                Effect::GuardHandRestriction(_)=>"The opponent cannot call the matching cards from hand to guard in this battle".into(),
                Effect::NoIntercept=>"The opponent cannot intercept".into(),
                Effect::RepositionSelf=>"Move this unit to an open rear-guard circle, retaining its state".into(),
                Effect::MoveEvent(z)=>format!("Put the triggering card into {}",z.label()),
                Effect::CallSourcePlan{..}=>"Call this card and resolve its follow-up".into(),
                Effect::CallSource=>"Call this card to a rear-guard circle".into(),
                Effect::BattleCritical(amount)=>format!("This unit gets {amount:+} critical until end of battle"),
                Effect::TurnAllDamageFaceUp=>"Turn all damage cards face up".into(),
                Effect::ShieldPerCount{amount,..}=>format!("This guardian gets {amount:+} shield per matching card"),
                Effect::ShieldSelf(amount)=>format!("This guardian gets {amount:+} shield until end of battle"),
                Effect::Clause(a)=>format!("Resolve a conditional clause: {}",a.summary()),
                Effect::TurnDamage{count,up_to,face_up}=>format!("Choose {}{count} damage card(s) and turn them face {}",if *up_to {"up to "}else{""},if *face_up {"up"}else{"down"}),
                Effect::SearchChosenNames{..}=>"Search for the names of the selected units".into(),
                Effect::SearchCall(c)=>format!("Choose {}{} matching card(s) for {}",if c.up_to {"up to "}else{""},c.count,if c.destination==SearchDestination::Hand {"your hand"}else{"rear-guard circles"}),
                Effect::CopyNameSearchCall(_)=>"Choose a rear-guard, then search and call a card with its name".into(),
                Effect::VanguardBonus{power,critical}=>format!("Your Vanguard gets {power:+} power and {critical:+} critical until end of turn"),
                Effect::PowerPerCount{amount,..}=>format!("Gets {amount:+} power per matching card"),
                Effect::ContinuousGrant{..}=>"Gains the printed skill while the continuous requirement is met".into(),
                Effect::MoveCard(m) => format!("Choose a matching card from {:?} and put it into {:?}",m.from,m.to),
                Effect::RevealTopDamage => "Reveal the top deck card and put it into damage without resolving triggers".into(),
                Effect::EndTurnCardMove(_) => "At end of turn, choose a card for the printed zone movement".into(),
                Effect::ChooseUnits(choice) => format!("Choose {}{} matching unit(s) and resolve their printed actions", if choice.up_to { "up to " } else { "" }, choice.count),
                Effect::GrantSelf { battle_only, .. } => format!("This unit gains the printed skill until end of {}", if *battle_only { "battle" } else { "turn" }),
                Effect::Power {
                    amount,
                    target: Target::SelfUnit,
                } => format!("This unit gets {amount:+} power until end of turn"),
                Effect::Power { amount, .. } => {
                    format!("Choose a friendly unit for {amount:+} power until end of turn")
                }
                Effect::RestandOnRearHit => {
                    "Until end of turn, stand this unit when its attack hits an opposing rear-guard"
                        .into()
                }
                Effect::LoseRestraint => "This unit loses Restraint until end of turn".into(),
                Effect::BoostedBattlePower(n) => format!("The boosted unit gets {n:+} power for this battle"),
                Effect::BattlePower(n) => format!("This unit gets {n:+} power until this battle ends"),
                Effect::LoseTwinDrive => "This unit loses Twin Drive until end of turn".into(),
                Effect::Critical(amount) => {
                    format!("This unit gets {amount:+} critical until end of turn")
                }
                Effect::RetireField(_) => "Retire a legal rear-guard to the drop zone".into(),
                Effect::PowerPerRear {amount,..} => format!("Gets {amount:+} power per matching rear-guard"),
                Effect::Lord => "Cannot attack while a different-clan unit is present".into(),
                Effect::Restraint => "This unit cannot attack".into(),
                Effect::NoRearAttack => "This unit cannot attack rear-guards".into(),
                Effect::NoBoost => "Your units cannot boost this unit".into(),
                Effect::Sentinel => "Deck limit: four Sentinels total".into(),
                Effect::RestSelf => "Rest this unit if standing".into(),
                Effect::StandSelf => "Stand this unit if rested".into(),
                Effect::MoveSelfHand => "Return this rear-guard to hand".into(),
                Effect::Win=>"Win the game".into(),
                Effect::UnlockAll=>"Unlock all your locked cards".into(),
                Effect::OmegaLockOpponent=>"Prevent the next natural unlock of the opponent’s locked cards".into(),
                Effect::AdditionalClan(c)=>format!("Also belongs to {c}"),
                Effect::ClanAura{clan,..}=>format!("Matching rear-guards also belong to {clan}"),
                Effect::MoveSelfDrop => "Retire this rear-guard".into(),
                Effect::MoveSelfSoul => "Put this rear-guard into soul".into(),
                Effect::MoveSelfDeck{bottom} => format!("Put this rear-guard on the {} of the deck",if *bottom {"bottom"} else {"top"}),
                Effect::PreventHit(_) => "The chosen attacked unit cannot be hit during this battle".into(),
                Effect::Discard => "Choose one card from hand and discard it".into(),
                Effect::Draw(count) => format!("Draw {count} card(s)"),
                Effect::SoulCharge(count) => format!("Soul-Charge {count}"),
                Effect::CallRiddenSelf => {
                    "Call the ridden unit from soul to a rear-guard circle".into()
                }
                Effect::SearchDeckHand { .. } => "Search your deck for up to one matching card, reveal it, put it into your hand, and shuffle".into(),
                Effect::Retire(filter) => format!(
                    "Retire an opposing rear-guard{}{}",
                    filter
                        .min_grade
                        .map(|g| format!(" of grade {g} or greater"))
                        .unwrap_or_default(),
                    filter
                        .max_grade
                        .map(|g| format!(" of grade {g} or less"))
                        .unwrap_or_default()
                ),

            })
            .collect::<Vec<_>>()
            .join("; ")
    }
}
