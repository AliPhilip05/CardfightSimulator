# Catalog-derived card skills

Production abilities come exclusively from `assets/official_era_cards.json`. There are **no hand-authored per-card ability definitions or override files**. `scripts/compile_card_effects.py` parses complete printed skills into `assets/card_effects.generated.json`, which the runtime reads or falls back to its embedded copy. Do not edit generated abilities: extend the shared grammar and rule mechanics, regenerate, and test the resulting catalog behavior.

**Full automation remains unfinished:** 882 of 2,060 distinct-name skills compile to executable rules; 1,178 remain disabled. Across all printings, 1,131 of 2,636 skills compile. The pool contains 2,083 printings and 1,734 distinct card names. [Coverage report](card-effect-coverage.json) records every extracted skill, exact printing, source URL, and missing-mechanic reason. The earlier 2,065 count included five inline rule-type references as separate skills; extraction now excludes those references and nested reminder text. Recognition counts do not establish complete behavior for a card whose other skills are unsupported.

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

An ability's readable printed text may include unsupported skills. The inspector does not imply that all visible text executes.

## Costs and targets

ACT checks phase, circles, conditions, usage, and full affordability before charging anything. Optional AUTO skills can be declined. CB2 requires two distinct selected face-up damage cards, turning each face down; the effect cannot begin early. Soul-Blast selects the specified number of soul cards and sends them to drop. Discard selects one hand card; clan-filtered costs reject other clans and reserve cards needed for later payments. Putting the source into soul is also a distinct cost. Rest requires a standing source and turns it sideways. Retirement costs use unlocked own rear-guards; SELF means the source and OTHER excludes it. Vanguards can never be retired.

Combined costs pay CB first, then remaining costs in order. After payment begins, cancellation and unrelated actions are blocked. A search over the five rear circles validates complete retirement affordability before charging and after each selection, preventing a choice from stranding a later required cost. Clan-filtered retirement preserves exact printed clan matching. The card-selection window distinguishes soul/hand payments, mandatory discard effects, and optional deck searches.

Effects run in order. Field choices highlight legal targets. Generic retirement effects may target either fighter's unlocked rear-guards; opponent-only retirement remains separate. Top-N searches show the entire inspected window while dimming ineligible cards, reject cards outside that window, and commit before exposing hidden cards. Searches allow choosing none when the text says up to one, and shuffle afterward. Source removal does not stop independent later effects and never transfers source bonuses to a replacement unit.

## Continuous rules

Continuous rules evaluate live field/soul/turn state through `MatchGame::unit_power` and attack/boost legality checks. They are not activated or charged. Supported grammar includes:

- A named soul card granting a power bonus, including Phantom Blaster Dragon/Blaster Dark.
- A power penalty when no other matching-clan unit exists, including classic Dragonic Overlord.
- Owner-turn power per matching rear-guard, including King of Knights Alfred. Locked cards do not count as units.
- Lord, Restraint, attacks restricted to Vanguards, and units that cannot be boosted.
- Sentinel's shared four-card deck limit across names/printings and recognized perfect-guard AUTO skills. Calling to GC queues the printed skill; its matching discard must resolve before protection applies. The guardian itself is unavailable as a discard. Declining gives no protection.

Battle opening, live totals, hit resolution, stock CPU target decisions, attack previews, and battlefield numbers use evaluated power. Learned-policy proposals are validated by the same engine and have a legal fallback. A temporary effect can suppress Restraint until turn end.

## Events and duration

Every physical copy has an instance ID, and each field incarnation has a separate object ID. Validated zone transitions preserve physical identity and record ordered events with last-known source snapshots. Sources that leave retain independent queued effects; a replacement or returning card does not inherit the old field object.

On-place, ridden-upon, retirement, attack, boost, being boosted, hit, boosted-hit, and recognized GC-placement events queue their captured sources. Normal human/CPU/Mirror rides queue the former Vanguard's skills and then the new Vanguard's on-place skills. The deterministic ordering is not yet a player-selectable simultaneous-event order.

Standard modern/legacy Forerunner checks its rider/clan condition, offers acceptance, and calls the actual soul card to a chosen unlocked rear circle. Overcalling retires the former occupant. Declining leaves the source in soul. Supported named ride chains search for the printed card; supported ridden-upon Soul-Charge uses the same event infrastructure.

Attack declarations queue recognized on-attack skills before battle resolution can advance. Optional costs pause the attack; free skills apply directly. Source-circle, Vanguard-target, clan/soul, and Limit Break damage conditions remain enforced. Power lasting until end of battle uses a separate modifier cleared at Close; turn-duration effects clear at turn end. CPU uses the same pipeline.

Guard choices occur after the attack/boost queue finishes. CPU selection uses a snapshot and moves actual chosen identities through the same zone API as human guarding. Protection ends with that battle; guardians move from GC to drop at Close. Checks own a card in the Trigger Check Zone until moving it to hand (drive) or damage; display snapshots do not own another copy.

End-phase and global listener events, delayed/granted skills, non-field activation, complex multi-card selections, and many cost/condition/effect families remain unfinished. The earlier name-based prototype Limit Break effects, automatic Break Ride bonus, and CPU Kagero re-stand shortcut have been removed rather than used as substitute abilities. Break Ride skills require their actual printed grammar/mechanics before they execute.

## Regression examples

- Phantom Blaster Dragon ACT: CB2 and three Shadow Paladin rear-guards before +10000 power/+1 critical; reject wrong-clan/locked/Vanguard targets, duplicates, insufficient resources, RC, and Battle activation. Verify CPU payment and end-turn expiry. Its continuous soul bonus now evaluates independently.
- Classic Dragonic Overlord: catalog-parsed CB3, +5000, rear-hit re-stand, one Vanguard drive check after losing Twin Drive, and expiry. Its lone-unit continuous penalty now evaluates live.
- Conroe/Mecha Trainer: CB1, source retirement, then clan/grade-filtered search.
- Bors-style on-attack payment: no battle advancement or power before payment; accepting/declining, hit totals, and battle-close expiry.
- Attack Limit Break: four-damage threshold, Vanguard target, printed circle, and CPU resolution.
- Every compiled perfect-guard printing: both fighters, matching discard, self-discard rejection, declined/unaffordable costs, protection, and GC cleanup.
- Boost/being-boosted/hit events: clan constraints, payment, battle duration, once-only hit dispatch, and replacement-object cancellation.
- Exact-printing snapshots and unique physical copies survive restoration and validated moves.
- All compiled standard Forerunners: actual rides, acceptance, soul removal, rear placement, and no manual reactivation.

Earlier native captures show [inspection](images/card-details.png) and [CB2 awaiting its second payment](images/ability-cost.png). They predate the current inspection shortcuts and do not prove full skill coverage.
