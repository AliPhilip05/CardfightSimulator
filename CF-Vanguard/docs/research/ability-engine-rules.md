# Ability engine rule research

Primary source: Bushiroad’s [Comprehensive Rules v1.48 (2018)](https://en.cf-vanguard.com/wordpress/wp-content/uploads/Cardfight-Vanguard-Comprehensive-Rules180220.pdf), consulted for the classic catalog.

| Sections | Engine requirement |
| --- | --- |
| 4.1.4, 10.24 | Returning/unlocked cards are new objects. |
| 6.6 | Resolve Main-start callbacks before Main actions. |
| 6.8 | Resolve end callbacks before expiring turn effects. |
| 8.1, 8.5 | Preserve requirement scope and action order. |
| 8.6 | Retain triggered callbacks and one-shot timed effects. |
| 10.16–10.17 | Honor resource-card restrictions. |
| 10.21 | Granted text augments the recipient’s abilities. |

Scope: shared selections, self-grants, Main-start, filtered payments and selected end-turn actions. Simultaneous skills still use queue order; player-selected ordering and unsupported conditional continuations remain unfinished. No card-specific overrides.


## Damage exchanges and continuous evaluation

- [Battle Cupid, Nociel, Q182](https://en.cf-vanguard.com/cardlist/?cardno=BT06%2F002EN&expansion=9&view=image): hand-to-damage is a cost; choose any damage card afterward. A temporary sixth damage during resolution does not interrupt the exchange with loss.
- [Hope Child, Turiel](https://en.cf-vanguard.com/cardlist/?cardno=BT07%2F102EN): its conditional CONT grants an ACT; evaluate availability from the current Vanguard rather than permanently attaching the ACT.
- [Anesthesia Celestial, Rumael](https://en.cf-vanguard.com/cardlist/?cardno=BT13%2F046EN&expansion=36&s_param=Angel+Feather&view=text): count named face-up damage cards live during the owner’s turn.
- [Arboros Dragon, Sephirot, Q276–277](https://en.cf-vanguard.com/cardlist/?cardno=BT08%2F003EN&expansion=21&view=text): same-name power requires another unit; dropping below four damage removes the grant immediately, including during a battle.

The requested effect reveal deliberately uses a distinct non-check event: show the top card, then place it into damage without activating its trigger. Normal damage and drive checks retain trigger processing. Hand-to-damage payment does not draw a replacement card.

Sections 7.7–7.8 of the comprehensive rules place guardian retirement before end-of-battle callbacks, and battle-duration expiry after those callbacks. Drive callbacks register at reveal and resolve at the next checkpoint after normal trigger resolution. Scoped independent sentences, global zone-change listeners, and player-selected ordering for simultaneous skills remain outside the supported grammar.

## Bound piles and attack-step timing

- [Sealed Demon Dragon, Dungaree, Q267–Q268](https://en.cf-vanguard.com/cardlist/?cardno=BT08%2F008EN): bound cards are associated with the particular unit's effect; another copy cannot use them. RC-to-RC moves retain the object; unlocking does not.
- [Super Dimensional Robo, Daiyusha, Q118 and Q113](https://en.cf-vanguard.com/cardlist/?cardno=BT03%2F020EN): beginning-of-attack-step skills occur during rear-guard battles too. Its critical bonus expires each close step, so three attack steps do not produce three accumulated criticals.
- Rules 7.7–7.8 place guardian cleanup before end-of-battle callbacks and battle-effect expiry. Rules 10.16–10.17 constrain payment selections; resting then locking the same rear-guard is valid when both instructions can be performed.
- Revealing/inspecting a deck card does not create a new zone object; moving it to another zone does. Disabled clauses are retained in the generated audit rather than resolved as guessed fragments.
