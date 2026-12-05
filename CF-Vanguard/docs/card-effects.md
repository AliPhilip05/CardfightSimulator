# Catalog-derived card skills

Production abilities come exclusively from `assets/official_era_cards.json`. There are **no hand-authored per-card ability definitions or override files**. `scripts/compile_card_effects.py` parses complete printed skills into `assets/card_effects.generated.json`, which the runtime reads or falls back to its embedded copy. Do not edit generated abilities: extend the shared grammar and rule mechanics, regenerate, and test the resulting catalog behavior.

**Catalog compilation is complete:** all 2,057 distinct-name printed skills and all 2,633 skills across 2,083 printings compile to executable rules. The pool contains 1,734 distinct names. [Coverage report](card-effect-coverage.json) retains every skill, exact printing and source URL; none currently carries an unsupported marker. The earlier 2,065 total counted five inline rule-type references and three grants split from their enclosing skills by malformed source HTML. Those eight false headers are excluded; no cards were removed. The tests validate every generated definition and exercise shared mechanics and representative card sequences; these totals do not claim exhaustive testing of every possible match interaction.

## Compilation and verification

Run:

```sh
python3 scripts/compile_card_effects.py
python3 scripts/compile_card_effects.py --check
python3 -m unittest discover -s scripts -p 'test_*.py'
cargo test
```

The compiler receives only the official catalog; a regression builds it in a directory with no other ability inputs. It recognizes reusable timing, cost, condition, target, duration, and effect grammar. Card names in conditions/searches are read from printed text, never dispatched through card-specific implementations. Unknown clauses disable the entire skill, preventing partial resolution or payment for an unsupported effect. Quoted granted skills remain inside their enclosing skill. Known source typography variants such as full-width punctuation and `cannnot` are normalized. The skill lexer respects quotations, reminder parentheses, non-field source labels, and inline rule-type references.

The build script checks generated artifacts before compiling. Runtime loading uses the shared executable/Resources/checkout resource roots and the generated filename only. Invalid packaged data fails closed; it cannot silently select another ability definition. Synthetic definitions in unit tests exercise individual engine mechanics and are not production card definitions.

The generated JSON is an intermediate representation. Each entry contains a zero-based `printed_index`, normalized `printed_text`, timing, source zones, conditions, costs, and ordered typed commands. Unsupported entries carry a reason and never activate. Runtime rules, artwork, inspection, and new profile snapshots use exact printing numbers. Same-name reprints retain separate rules (for example, BT01 and BT15 Dragonic Overlord). Unknown printing IDs fail closed. Name aliases remain for legacy snapshots and synthetic test fixtures; the distinct-name coverage metric uses first-printing aliases for comparison. Source order determines ability indices; consumers/tests must select the intended timing/skill rather than assume every ACT is index zero.

## Inspecting cards

Hover and press **V**, or middle-click, to inspect a visible card. Card Abilities/View Card also open inspection. Full sourced artwork sits beside scrollable printed rules. Field skills show source circles, timing, cost, and readiness or a reason activation is unavailable. The fight pauses during inspection. Hidden opposing hand/deck cards, locked cards, and face-down damage remain hidden.

The inspector shows the complete sourced rules and current activation requirements. Unknown text introduced by a future catalog update still fails closed and appears with its rejection reason.

## Multiple skills and action sequences

Each card retains all printed skills, and each skill contains an ordered action list. Independent supported actions can compose within one skill. Quoted skills are recursively compiled and granted as additional uniquely identified skills, retaining native skills and other granted copies. Turn/battle grants expire at their declared boundary and disappear on leaving the field. Unsupported nested text disables the enclosing skill.

Unit selections carry a count, an up-to flag, source exclusion, clan/grade/name filters, and ordered actions. Selected field-object identities are retained until selection completes. The same unit cannot be selected twice; retirement excludes Vanguards. Mandatory selections resolve as far as available units allow. Optional selections expose **Done Selecting**, including choosing zero. Stand, rest, power, retirement and deferred end-of-turn actions use this shared representation.

Requirements and optional payments are not silently extended across independent sentences. Supported scoped clauses suspend and resume their parent, so declining a payment does not suppress a later independent sentence. Declared names, reveal matches, successful rides, original paid power, exact-name discards and conditional delayed returns retain their result context across nested clauses. [Rule research](research/ability-engine-rules.md) records the source and boundaries.

## Costs and targets

ACT checks phase, circles, conditions, usage, and full affordability before charging anything. Optional AUTO skills can be declined. CB2 requires two distinct selected face-up damage cards meeting any printed clan/name restriction, turning each face down; the effect cannot begin early. Soul-Blast selects the specified number of soul cards and sends them to drop. Discard selects one hand card; clan-filtered costs reject other clans and reserve cards needed for later payments. Putting the source into soul is also a distinct cost. Rest requires a standing source and turns it sideways. Retirement costs use unlocked own rear-guards; SELF means the source and OTHER excludes it. Vanguards can never be retired.

Combined costs pay CB first, then remaining costs in order. After payment begins, cancellation and unrelated actions are blocked. A search over the five rear circles validates complete retirement affordability before charging and after each selection, preventing a choice from stranding a later required cost. Clan/name-filtered retirement and discard preserve the printed restrictions, including another-unit exclusions. Mixed Counter-Blast filters use full matching assignments before and during payment. Damage highlights show legal payments. Nested cost symbols and the collected resource-icon bracket variants are parsed without dropping their restrictions. The card-selection window distinguishes soul, hand, and damage selections, mandatory discard effects, and optional deck searches. Generic zone-transfer costs preserve physical identity and resource restrictions. Nociel pays by selecting an Angel Feather from hand into damage, then retrieves any damage card, including a face-down card or the card just paid. Reaching six damage during this exchange does not end the match before the skill finishes.

Effects run in order. Field choices highlight legal targets. Generic retirement effects may target either fighter's unlocked rear-guards; opponent-only retirement remains separate. Top-N searches show the entire inspected window while dimming ineligible cards, reject cards outside that window, and commit before exposing hidden cards. Searches allow choosing none when the text says up to one, and shuffle afterward. Deck calls preserve the inspection window through a separate destination-circle choice, obey open-circle and rested requirements, and send unchosen top-one cards to the bottom when printed. Choosing none still completes the remainder action. Source removal does not stop independent later effects and never transfers source bonuses to a replacement unit.

## Continuous rules

Continuous rules evaluate live field/soul/turn state through `MatchGame::unit_power` and attack/boost legality checks. They are not activated or charged. Supported grammar includes:

- A named soul card granting a power bonus, including Phantom Blaster Dragon/Blaster Dark.
- A power penalty when no other matching-clan unit exists, including classic Dragonic Overlord.
- Owner-turn power per matching rear-guard, including King of Knights Alfred. Locked cards do not count as units.
- Live hand/soul/damage/rear counts, exact names, same-name other units, face-up damage restrictions, and rested-unit counts. Power-per-card updates without reactivation.
- Conditional self-granted skills and friendly-unit auras are recomputed as conditions change. Turiel’s ACT disappears without its matching Vanguard; Sephirot’s aura disappears immediately below four damage. Locked units neither grant nor receive these abilities.
- Lord, Restraint, attacks restricted to Vanguards, and units that cannot be boosted.
- Sentinel's shared four-card deck limit across names/printings and recognized perfect-guard AUTO skills. Calling to GC queues the printed skill; its matching discard must resolve before protection applies. The guardian itself is unavailable as a discard. Declining gives no protection.

Battle opening, live totals, hit resolution, stock CPU target decisions, attack previews, and battlefield numbers use evaluated power. Learned-policy proposals are validated by the same engine and have a legal fallback. A temporary effect can suppress Restraint until turn end.

## Soul display

Both fighters have an always-visible **SOUL N** counter beneath the Vanguard area, including zero. It reads the live soul collection, so rides, Soul-Charge, Soul-Blast and move-to-soul costs update it immediately.

## Events and duration

Every physical copy has an instance ID, and each field incarnation has a separate object ID. Validated zone transitions preserve physical identity and record ordered events with last-known source snapshots. Sources that leave retain independent queued effects; a replacement or returning card does not inherit the old field object.

On-place (including hand/deck/soul/drop origin restrictions), ridden-upon, retirement, attack, boost, being boosted, hit, boosted-hit, drive-reveal, end-of-attack/boost/defense, Main-start, and recognized GC-placement events queue their captured sources. Normal human/CPU/Mirror rides queue the former Vanguard's skills and then the new Vanguard's on-place skills. The deterministic ordering is not yet a player-selectable simultaneous-event order.

Standard modern/legacy Forerunner checks its rider/clan condition, offers acceptance, and calls the actual soul card to a chosen unlocked rear circle. Overcalling retires the former occupant. Declining leaves the source in soul. Supported named ride chains search for the printed card; supported ridden-upon Soul-Charge uses the same event infrastructure.

Attack declarations queue recognized on-attack skills before battle resolution can advance. Optional costs pause the attack; free skills apply directly. Source-circle, Vanguard-target, clan/soul, and Limit Break damage conditions remain enforced. Power lasting until end of battle uses a separate modifier cleared at Close; turn-duration effects clear at turn end. CPU uses the same pipeline.

Guard choices occur after the attack/boost queue finishes. CPU selection uses a snapshot and moves actual chosen identities through the same zone API as human guarding. Protection ends with that battle; guardians move from GC to drop at Close. Normal checks own a card in the Trigger Check Zone until moving it to hand (drive) or damage. Effect-driven deck-to-damage moves use a separate reveal zone and an explicit `check_triggers = false` event. The animation says **NO TRIGGER CHECK**; Critical/Draw/Stand/Heal never activate. After the reveal, the actual card enters damage and the reveal zone clears. Display snapshots do not own another copy. A scheduled damage-to-deck return selects any legal damage card at end of turn rather than assuming the newly placed card.

Drive-reveal callbacks are captured when the card is revealed and wait until trigger processing and transfer to hand finish. End-of-battle callbacks run after guardians leave GC and before battle modifiers expire. Battle-number conditions use the current turn’s attack count.

Main-start skills run after ride/on-place resolution and before Main actions, once per phase entry for either fighter. Optional hit/boost-hit returns preserve the physical card while ending its field-object lifetime.

Deferred end-of-turn actions retain their selected object independently of the source. An end-phase checkpoint unlocks the active fighter's cards, executes due actions, and waits for retirement callbacks before clearing turn modifiers and changing turns. Leaving and returning or unlocking creates a new object, so the old deferred retirement does not follow it. Independent deferred draws still resolve if their target has gone. Source-dependent callbacks retain last-known granted skills. AUTO resource availability is rechecked when the queued skill resolves.

General field end-phase/global listeners, non-field activation, additional delayed/granted patterns, complex zone selections, and many cost/condition/effect families remain unfinished. The earlier name-based prototype Limit Break effects, automatic Break Ride bonus, and CPU Kagero re-stand shortcut have been removed rather than used as substitute abilities. Break Ride skills require their actual printed grammar/mechanics before they execute.

## Regression examples

- Nociel: all four trigger kinds used as hand payments, restricted hand selection, face-down damage retrieval, and six-damage exchange without premature loss.
- Doctroid: each trigger kind revealed without activation, cleared reveal zone, CPU Main pause, and independent end-turn damage selection.
- Rumael/Turiel/Sephirot: live face-up damage counts, conditional ACT grants, same-name auras, locks, owner turn, and mid-battle threshold changes.
- Abacus Bear/Fate Collector/Kahedin: deferred drive callback, complete optional pair selection, dynamically granted battle-end skill, paid deck call to an open circle as Rest, and bottom-deck decline.
- Arboros/Spinodriver: copied-name deck call from ridden-upon text and paid Break Ride bonuses on the new Vanguard.
- Phantom Blaster Dragon ACT: CB2 and three Shadow Paladin rear-guards before +10000 power/+1 critical; reject wrong-clan/locked/Vanguard targets, duplicates, insufficient resources, RC, and Battle activation. Verify CPU payment and end-turn expiry. Its continuous soul bonus now evaluates independently.
- Classic Dragonic Overlord: catalog-parsed CB3, +5000, rear-hit re-stand, one Vanguard drive check after losing Twin Drive, and expiry. Its lone-unit continuous penalty now evaluates live.
- Amber Dragon, Eclipse: paid CB2 grants an additional on-hit skill; repeated grants remain distinct; up to two different opposing rear-guards retire on hit; grants expire at turn end.
- Binoculus Tiger/Polaris/Telescope Rabbit: ordered buff/stand/rest/payment actions with remembered end-of-turn retirement; skip optional bonuses, preserve departed sources, reject returning/unlocked objects, and wait for end-phase callbacks.
- All recognized Main-start printings: once-only Soul-Charge and power for both fighters; on-place payment finishes first.
- Monaka/Lotf: name/clan-restricted Counter-Blast and CPU parity, including full matching for mixed restrictions.
- Conroe/Mecha Trainer: CB1, source retirement, then clan/grade-filtered search.
- Bors-style on-attack payment: no battle advancement or power before payment; accepting/declining, hit totals, and battle-close expiry.
- Attack Limit Break: four-damage threshold, Vanguard target, printed circle, and CPU resolution.
- Every compiled perfect-guard printing: both fighters, matching discard, self-discard rejection, declined/unaffordable costs, protection, and GC cleanup.
- Boost/being-boosted/hit events: clan constraints, payment, battle duration, once-only hit dispatch, and replacement-object cancellation.
- Exact-printing snapshots and unique physical copies survive restoration and validated moves.
- All compiled standard Forerunners: actual rides, acceptance, soul removal, rear placement, and no manual reactivation.

Earlier native captures show [inspection](images/card-details.png) and [CB2 awaiting its second payment](images/ability-cost.png). They predate the current inspection shortcuts and do not prove full skill coverage.

## Expanded shared mechanics

- ACTs in hand, soul, drop, face-up damage and bind use exact physical-card/zone-object identity. The ability tray has separate zone tabs. Face-down damage text stays hidden.
- Countercharge selects distinct damage cards. Field costs support filtered rest, lock, rest-then-lock and movement, including paying multiple normal units into the deck bottom. Full remaining affordability is checked before committing.
- Multi-card deck/zone searches retain their inspection window through separate circle choices. Remaining top-deck cards can be ordered on the bottom. Top-card inspection offers **Keep on Top** or selecting the card to bottom it, without activating triggers or changing the inspected card's zone identity.
- Superior rides transfer the former Vanguard into soul and queue its ridden-upon skills, the new unit's riding skills and its placement skills.
- Opponent-controlled rear-guard choices pause for the affected player. Costs still belong to the ability's controller.
- Watchers capture placement, damage, retirement, stand and battle events. Effect-retirement watchers retain the effect controller and exclude cost payments, battle retirements and opponent effects. Simultaneous selected retirements retain the pre-action listeners.
- Source-associated binds belong to the originating field object. A different Dungaree cannot pay with the old copy's bind pile; RC-to-RC movement preserves that association and unlocking creates a new object.
- Live continuous rules include criticals, front-row auras, same-column/slot/locked/open counts, distinct names, bound-by-source counts, attack/boost/guard restrictions and trigger nullification. Battle-only criticals expire at each close step.
- Frozen units skip their next natural Stand; effect Stand remains possible. Intercept restrictions, guardian shield bonuses, moving selected units and end-of-battle return effects use current unit identities.

The current catalog has no rejected skills. Simultaneous ability ordering still follows the engine queue; this project does not implement every optional ordering interaction from the comprehensive rules.

## Shared mechanics added in this batch

The engine now reserves the entire remaining payment, including named face-up damage needed after Counter-Blast, and supports revealing a hand payment without moving it, reveal-then-deck payments, ordered top-deck costs, and one-or-more field payments. The Re-birth checks its five locked cards after paying its variable lock cost. Declared once-per-turn consumption can survive declining its granted optional restand.

Off-field AUTO listeners, draws/soul-entry/rest/lock/unlock/drive events, additional clans and Reverse clan auras, natural/forced unlock with one-turn unlock suppression, alternate victory, guardian calls from revealed deck windows, selected-name searches, multiple distinct hand reveals and dependent result clauses use shared executable rules. Opponent discard decisions display the affected player's hand and preserve the original ability controller. Unknown continuations still disable the whole skill.

Earlier source-text corrections were verified against the already collected official card images: Monaka's first ACT has `(VC)` (`EB07_003EN.png`, also its special printing), and Blade Arm Leprechaun has a Counter-Blast 1 payment (`EB08_027EN.png`). The records retain `text_api_original` and `text_verified_from`. These correct the collected source, rather than supplying hand-authored abilities.

## Final catalog mechanics

- Alternative cost zones share one picker and reserve the complete remaining payment. Street Bouncer's rest cost checks the source column; Burnout and Reit offer their later cost only after the printed preliminary action succeeds.
- Name declarations use a searchable list of legal catalog names. Reveal, declaration match/mismatch, grade-limited superior ride, draw-up-to quantities and selecting a continuous skill have explicit decisions. Effect reveals never activate triggers.
- Temporary hand binds are face down; the owner can inspect them, while opposing selections hide their artwork. Characteristic filters cannot read face-down bound cards. Deferred returns retain the physical card and zone incarnation, so a card that leaves and reenters bind is not returned by an expired reference.
- Lawkeeper tracks its own bound group, recalls up to four face-up cards at end of turn, and drops its remaining group. Kabukicongo's conditional return uses the same captured group. Other bind cards stay untouched.
- Monarch Alfred orders rear-guards and locked cards onto the deck before inspecting five. Same-name searches remember the selected name even after the original unit moves. Deferred call returns and Quantum Mechanics' follow-up depend on the original field object. Stil Vampir restores through the opponent's soul selection.
- Multi-front attacks compare every target, assign guardians to individual targets and perform a single drive sequence. Guardian retirement can nullify its own protection without clearing another guardian's protection. Rubidium redirects all guardians and attacked targets. Yatagarasu consumes its once-per-battle guardian-drop callback once.
- Direct damage performs a genuine damage check without creating attack/guard/hit events, then resumes the suspended skill. Drive callbacks retain the revealed card after transfer to hand. Check cards never remain in the trigger zone.
- Permanent critical/continuous grants survive turn expiry; temporary loss of a continuous skill affects live queries and expires at turn end. Called-unit history, original retired payment power, normal-ride restrictions, race filters and source-effect-filtered retirement events use shared rules.

`remaining_skill_tests.rs` covers the final payment, name, bind, ride, guardian, continuous-loss and permanent-grant flows against actual generated card definitions. Compiler tests require zero unsupported entries across both aliases and every exact printing, and the strict runtime test parses each entry independently.

Additional catalog corrections were verified against collected official images: Agravain (`BT06_015EN.png`) and Gyras (`BT06_036EN.png`) keep their granted text enclosed; Dungaree Unlimited (`BT12_004EN.png`, `BT12_S04EN.png`) has the printed turn duration; Nata (`BT14_039EN.png`) selects the Vanguard; Jupiter (`BT14_028EN.png`, `TD13_006EN.png`) uses +3000; Gancelot (`TD08_001EN.png`) has CONT Lord; and classic Overlord (`TD02_001EN.png`) checks another Kagero unit. Original API text and image provenance remain on each corrected record.
