"""Regression checks for compiling complete printed skills without dropping clauses."""

import unittest
import json

from compile_card_effects import compile_skill, printed_skills


class PrintedEffectsTests(unittest.TestCase):
    def test_the_entire_catalog_and_every_alternate_printing_compile(self):
        from compile_card_effects import build

        generated, report = build()
        generated, report = json.loads(generated), json.loads(report)
        self.assertEqual(report["summary"]["catalog_records"], 2083)
        self.assertEqual(report["summary"]["printed_skills"], 2057)
        self.assertEqual(report["summary"]["printing_skills"], 2633)
        failures = [
            (section, name, skill["printed_index"], skill["unsupported"])
            for section in ["cards", "printings"]
            for name, skills in generated[section].items()
            for skill in skills
            if skill.get("unsupported")
        ]
        self.assertEqual(failures, [])

    def test_deferred_payment_preserves_preliminary_action_and_optional_cost(self):
        text = '[AUTO]:[Soul-Blast 1] When this unit is placed on (RC), if you have a <Arbitrary Clan> vanguard, you may choose a card with "Arbitrary fragment" in its card name from your drop zone, and put it on the bottom of your deck. If you put a card on the bottom of your deck this way, you may pay the cost. If you do, choose one of your opponent\'s rear-guards, and retire it.'
        skill, reason = compile_skill(text, 0)
        self.assertIsNotNone(skill, reason)
        self.assertIsNone(skill.get("cost"))
        preliminary = json.loads(skill["effects"][0].removeprefix("CLAUSE "))
        payment = json.loads(skill["effects"][1].removeprefix("CLAUSE "))
        self.assertTrue(preliminary["optional"])
        self.assertIsNone(preliminary["cost"])
        self.assertEqual(payment["cost"], "SB1")
        self.assertEqual(payment["conditions"], ["LAST_MOVED deck"])
        self.assertTrue(payment["optional"])

    def test_battle_end_rear_guard_requirement_and_nested_multi_grants_are_preserved(
        self,
    ):
        text = "[AUTO](VC):At the end of the battle that this unit attacked a rear-guard, draw a card."
        skill, reason = compile_skill(text, 0)
        self.assertIsNotNone(skill, reason)
        self.assertEqual(skill["conditions"], ["ATTACK_TARGET_REAR"])
        text = '[ACT](VC):Choose up to two of your <Arbitrary Clan> rear-guards, and until end of turn, those units get [Power] +4000 and "[AUTO](RC):At the end of your turn, retire this unit.""[AUTO]:During your end phase, when this unit is put into the drop zone from (RC), call this card to an open (RC).".'
        skill, reason = compile_skill(text, 0)
        self.assertIsNotNone(skill, reason)
        actions = json.loads(skill["effects"][0].removeprefix("CHOOSE_UNITS "))[
            "actions"
        ]
        self.assertEqual([a["kind"] for a in actions], ["power", "grant", "grant"])
        self.assertEqual(
            [a["skill"]["timing"] for a in actions[1:]], ["END_START", "ON_RETIRED"]
        )

    def test_opponent_discard_and_fallback_preserve_the_decision_owner(self):
        text = "[AUTO](VC):When this unit attacks a vanguard, your opponent may choose a card from his or her hand, and discard it. If he or she does not, until end of that battle, this unit gets [Critical] +1 and your opponent cannot call units to (GC) from hand."
        ability, reason = compile_skill(text, 0)
        self.assertIsNotNone(ability, reason)
        discard = json.loads(ability["effects"][0].removeprefix("DISCARD_CARDS "))
        self.assertEqual(
            (discard["opponent"], discard["up_to"], discard["count"]), (True, True, 1)
        )
        fallback = json.loads(ability["effects"][1].removeprefix("CLAUSE "))
        self.assertEqual(fallback["conditions"], ["LAST_FAILED"])
        self.assertEqual(
            fallback["effects"],
            ["BATTLE_CRITICAL SELF +1", "GUARD_HAND_RESTRICTION {}"],
        )
        self.assertIsNone(
            compile_skill(
                text.replace(
                    "cannot call units to (GC) from hand.",
                    "performs an unknown action.",
                ),
                0,
            )[0]
        )

    def test_phantom_blaster_preserves_three_clan_filtered_retirements(self):
        text = "[ACT](VC):[Counter-Blast 2 & Choose three of your &ltShadow Paladin&gt rear-guards, and retire them] This unit gets [Power] +10000/[Critical] +1 until end of turn."
        ability, _ = compile_skill(printed_skills(text)[0], 1)
        self.assertEqual(
            ability["cost"], "CB2 & " + " & ".join(["RETIRE CLAN=Shadow Paladin"] * 3)
        )
        self.assertEqual(ability["effects"], ["POWER SELF 10000", "CRITICAL SELF 1"])
        self.assertEqual(ability["zones"], ["VC"])

    def test_continuous_and_attack_skills_preserve_timing_and_duration(self):
        ability, _ = compile_skill(
            '[CONT](VC):If you have a card named "Any soul name" in your soul, this unit gets [Power] +1000.',
            0,
        )
        self.assertEqual(ability["conditions"], ["SOUL_HAS=Any soul name"])
        self.assertEqual(ability["timing"], "CONT")
        ability, _ = compile_skill(
            "[AUTO](VC)[Limit-Break 4](This ability is active if you have four or more damage):When this unit attacks a vanguard, this unit gets [Power] +5000 until end of that battle.",
            0,
        )
        self.assertEqual(ability["conditions"], ["DAMAGE>=4", "ATTACK_TARGET_VANGUARD"])
        self.assertEqual(ability["effects"], ["BATTLE_POWER SELF 5000"])

    def test_rule_type_references_and_nested_reminders_do_not_create_skills(self):
        text = "[ACT](RC):[Soul-Blast 1] Choose a [CONT] of a unit, and remove it. [AUTO]:When this unit is placed on (GC), draw a card."
        self.assertEqual(len(printed_skills(text)), 2)
        text = "[CONT]:Sentinel (You may only have up to four cards with <br>[CONT]:Sentinel<br> in a deck.)<br>[AUTO]:When this unit is placed on (GC), draw a card."
        skills = printed_skills(text)
        self.assertEqual(len(skills), 2)
        self.assertEqual(compile_skill(skills[0], 0)[0]["effects"], ["SENTINEL"])

    def test_names_and_keyword_conditions_are_compiled_without_card_specific_dispatch(
        self,
    ):
        text = '[AUTO](RC):When this unit attacks, if you have a vanguard with "Arbitrary archetype" in its card name, this unit gets [Power] +3000 until end of that battle.'
        ability, _ = compile_skill(text, 0)
        self.assertEqual(
            ability["conditions"], ["VG_NAME_CONTAINS=Arbitrary archetype"]
        )
        text = '[AUTO](RC):[Soul-Blast 1] When this unit boosts ([Boost]) a unit named "Arbitrary name", you may pay the cost. If you do, the boosted ([Boost]) unit gets [Power] +5000 until end of that battle.'
        ability, _ = compile_skill(text, 0)
        self.assertEqual(ability["conditions"], ["BOOSTED_NAME=Arbitrary name"])
        self.assertEqual(ability["effects"], ["BATTLE_POWER BOOSTED 5000"])
        import json

        negative = compile_skill(text.replace("a unit named", "a unit not named"), 0)[0]
        self.assertEqual(
            json.loads(negative["conditions"][0].removeprefix("BOOSTED_FILTER ")),
            {"excluded_names": ["Arbitrary name"]},
        )

    def test_guard_clan_cost_and_whole_protection_clause_are_preserved(self):
        text = "[AUTO]:[Choose a <Kagero> from your hand, and discard it] When this unit is placed on (GC), you may pay the cost. If you do, choose one of your <Kagero> that is being attacked, and that unit cannot be hit until end of that battle."
        ability, _ = compile_skill(text, 0)
        self.assertEqual(ability["timing"], "ON_GUARD")
        self.assertEqual(ability["zones"], ["GC"])
        self.assertEqual(ability["cost"], "DISCARD CLAN=Kagero")
        self.assertEqual(ability["effects"], ["PREVENT_HIT;CLAN=Kagero"])
        self.assertTrue(ability["optional"])
        import json

        extended = compile_skill(text + " Draw a card.", 0)[0]
        self.assertEqual(
            json.loads(extended["effects"][0].removeprefix("CLAUSE "))["cost"],
            "DISCARD CLAN=Kagero",
        )
        self.assertEqual(extended["effects"][1], "DRAW 1")
        self.assertIsNone(compile_skill(text + " Perform an unknown action.", 0)[0])

    def test_granted_skills_and_multi_target_actions_preserve_their_entire_body(self):
        import json

        text = """[ACT](VC):[Counter-Blast 2] This unit gets "[AUTO](VC):When this unit's attack hits a vanguard, choose up to two of your opponent's rear-guards, and retire them." until end of turn."""
        ability, _ = compile_skill(text, 0)
        grant = json.loads(ability["effects"][0].removeprefix("GRANT_SELF_TURN "))
        self.assertEqual(grant["timing"], "ON_HIT")
        self.assertEqual(grant["conditions"], ["ATTACK_TARGET_VANGUARD"])
        selection = json.loads(grant["effects"][0].removeprefix("CHOOSE_UNITS "))
        self.assertEqual(selection["count"], 2)
        self.assertTrue(selection["up_to"])
        self.assertTrue(selection["opponent"])
        self.assertEqual(selection["actions"], [{"kind": "retire"}])
        self.assertIsNone(
            compile_skill(
                text.replace("retire them.", "retire them. Perform an unknown action."),
                0,
            )[0]
        )

    def test_selected_target_delayed_retirement_is_not_a_second_independent_selection(
        self,
    ):
        import json

        text = "[AUTO](VC/RC):When this unit attacks a vanguard, choose another of your <Great Nature> rear-guards, and you may have that unit get [Power] +4000 until end of turn. If you do, at the beginning of your end phase, retire that unit."
        ability, _ = compile_skill(text, 0)
        selection = json.loads(ability["effects"][0].removeprefix("CHOOSE_UNITS "))
        self.assertTrue(selection["other"])
        self.assertTrue(selection["up_to"])
        self.assertEqual(
            selection["actions"],
            [
                {"kind": "power", "amount": 4000},
                {"kind": "end_turn", "draw": 0, "retire": True},
            ],
        )

    def test_main_phase_and_independent_actions_keep_their_timing_and_order(self):
        text = "[AUTO](VC):At the beginning of your main phase, [Soul-Charge 1], and this unit gets [Power] +2000 until end of turn."
        ability, _ = compile_skill(text, 0)
        self.assertEqual(ability["timing"], "MAIN_START")
        self.assertEqual(ability["conditions"], ["OWN_TURN"])
        self.assertEqual(ability["effects"], ["SOUL_CHARGE 1", "POWER SELF 2000"])
        # A requirement does not silently extend into the next independent sentence.
        text = "[AUTO](VC):When this unit attacks, if you have a <Kagero> vanguard, draw a card. This unit gets [Power] +2000 until end of turn."
        import json

        ability = compile_skill(text, 0)[0]
        scoped = json.loads(ability["effects"][0].removeprefix("CLAUSE "))
        self.assertEqual(scoped["conditions"], ["VG_CLAN=Kagero"])
        self.assertEqual(ability["effects"][1], "POWER SELF 2000")

    def test_balanced_costs_preserve_filtered_resources_and_embedded_rest_symbols(self):
        import json

        for resource in ["[Counter-Blast 1]-<Kagero>]", "[Counter-Blast 1-<Kagero>]"]:
            text = (
                "[ACT](RC):"
                + resource
                + " This unit gets [Power] +4000 until end of turn."
            )
            ability, _ = compile_skill(text, 0)
            self.assertEqual(
                json.loads(ability["cost"].split(" FILTER=")[1]), {"clan": "Kagero"}
            )
        text = "[ACT](RC):[Counter-Blast 1 & [Rest] this unit] This unit gets [Power] +4000 until end of turn."
        self.assertEqual(compile_skill(text, 0)[0]["cost"], "CB1 & REST SELF")
        text = text.replace("[Rest] this unit", "Rest] this unit")
        self.assertEqual(compile_skill(text, 0)[0]["cost"], "CB1 & REST SELF")
        self.assertIsNone(
            compile_skill(text.replace("Rest] this unit", "Unknown cost"), 0)[0]
        )
        text = '[ACT](VC):[Counter-Blast 1-card with "A & B" in its card name] Draw a card.'
        ability, _ = compile_skill(text, 0)
        self.assertEqual(
            json.loads(ability["cost"].split(" FILTER=")[1]), {"name_contains": "A & B"}
        )

    def test_catalog_build_has_no_hand_authored_input(self):
        import tempfile, shutil, json
        from pathlib import Path
        from unittest.mock import patch
        import compile_card_effects as compiler

        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            (root / "assets").mkdir()
            shutil.copy2(
                compiler.ROOT / "assets/official_era_cards.json",
                root / "assets/official_era_cards.json",
            )
            with patch.object(compiler, "ROOT", root):
                generated, report = compiler.build()
            self.assertEqual(len(json.loads(generated)["cards"]), 1734)
            audit = json.loads(report)
            self.assertNotIn("override_cards", audit["summary"])
            self.assertEqual(len(audit["printings"]), 2083)
            self.assertEqual(
                sum(len(p["skills"]) for p in audit["printings"]),
                audit["summary"]["printing_skills"],
            )
            self.assertEqual(
                set(json.loads(generated)["printings"]),
                {p["card_number"] for p in audit["printings"]},
            )

    def test_whole_skill_and_payment_are_required(self):
        skill = "[ACT](VC/RC):[Counter-Blast 2] This unit gets [Power] +4000 until end of turn."
        ability, _ = compile_skill(skill, 0)
        self.assertEqual(ability["cost"], "CB2")
        self.assertEqual(ability["zones"], ["VC", "RC"])
        self.assertEqual(
            compile_skill(skill + " Draw a card.", 0)[0]["effects"],
            ["POWER SELF 4000", "DRAW 1"],
        )
        for unsupported in [
            skill + " Perform an unknown action.",
            skill.replace("Counter-Blast 2", "Soul-Blast 2 & Unknown cost"),
            skill.replace(
                "This unit gets", "If you have six cards in soul, this unit gets"
            ),
        ]:
            self.assertIsNone(compile_skill(unsupported, 0)[0])

    def test_damage_exchange_and_non_triggering_reveal_are_distinct(self):
        import json

        text = "[AUTO]:[Choose an <Angel Feather> from your hand, and put it into your damage zone] When this unit is placed on (RC), if you have an <Angel Feather> vanguard, you may pay the cost. If you do, choose a card from your damage zone, and put it into your hand."
        ability, _ = compile_skill(text, 0)
        payment = json.loads(ability["cost"].removeprefix("PAY_MOVE_CARD "))
        self.assertEqual((payment["from"], payment["to"]), ("hand", "damage"))
        result = json.loads(ability["effects"][0].removeprefix("MOVE_CARD "))
        self.assertEqual((result["from"], result["to"]), ("damage", "hand"))
        self.assertEqual(result["filter"], {})
        text = "[ACT](RC):[Put this unit into your soul] Put the top card of your deck into your damage zone, and at the end of that turn, choose a card from your damage zone, return it to your deck, and shuffle your deck."
        ability, _ = compile_skill(text, 0)
        self.assertEqual(ability["effects"][0], "REVEAL_TOP_DAMAGE NO_TRIGGER")
        result = json.loads(ability["effects"][1].removeprefix("END_TURN_MOVE_CARD "))
        self.assertEqual(
            (result["from"], result["to"], result["shuffle"]), ("damage", "deck", True)
        )

    def test_live_count_scaling_and_grants_keep_their_predicates(self):
        import json

        text = '[CONT](RC):During your turn, this unit gets [Power] +2000 for each card named "Arbitrary name" face up in your damage zone.'
        ability, _ = compile_skill(text, 0)
        self.assertIn("OWN_TURN", ability["conditions"])
        scale = json.loads(ability["effects"][0].removeprefix("POWER_PER_COUNT "))
        self.assertEqual(scale["amount"], 2000)
        self.assertEqual(scale["query"]["filter"]["name"], "Arbitrary name")
        self.assertTrue(scale["query"]["face_up"])
        text = '[CONT](RC):If the number of <Dark Irregulars> in your soul is six or more, this unit gets "[AUTO](RC):[Put this unit into your soul]At the end of the battle that this unit boosted([Boost]) a <Dark Irregulars>, you may pay the cost. If you do, draw a card".'
        ability, _ = compile_skill(text, 0)
        grant = json.loads(ability["effects"][0].removeprefix("CONT_GRANT "))
        self.assertEqual(grant["ability"]["timing"], "BATTLE_END_BOOST")
        self.assertEqual(grant["ability"]["effects"], ["DRAW 1"])
        condition = json.loads(ability["conditions"][0].removeprefix("COUNT "))
        self.assertEqual(condition["min"], 6)

    def test_deck_call_keeps_window_rest_and_remainder_policy(self):
        import json

        text = "[AUTO](RC):[Counter-Blast 1 & Choose another of your <Gold Paladin> rear-guards, and retire it] When an attack hits a vanguard during the battle that this unit boosted ([Boost]) a <Gold Paladin>, you may pay the cost. If you do, look at the top card of your deck, search for up to one <Gold Paladin> from among them, call it to an open (RC) as [Rest], and put the rest on the bottom of your deck."
        ability, _ = compile_skill(text, 0)
        call = json.loads(ability["effects"][0].removeprefix("SEARCH_CALL "))
        self.assertEqual(
            (call["top"], call["rest"], call["open_only"], call["bottom_rest"]),
            (1, True, True, True),
        )
        self.assertEqual(call["filter"], {"clan": "Gold Paladin"})
        self.assertIsNone(compile_skill(text + " Perform an unknown action.", 0)[0])

    def test_granted_skills_stay_inside_the_enclosing_ability(self):
        text = '[CONT](VC):This unit gets "[AUTO](VC):When this unit attacks, draw a card.".<br>[ACT](RC):[Counter-Blast 1] This unit gets [Power] +1000 until end of turn.'
        skills = printed_skills(text)
        self.assertEqual(len(skills), 2)
        self.assertTrue(
            compile_skill(skills[0], 0)[0]["effects"][0].startswith("CONT_GRANT ")
        )
        self.assertIsNone(
            compile_skill(
                skills[0].replace("draw a card.", "Perform an unknown action."), 0
            )[0]
        )
        self.assertIsNotNone(compile_skill(skills[1], 1)[0])

    def test_forerunner_and_older_ridden_upon_wording_preserve_conditions(self):
        modern = "[AUTO]:Forerunner (When a unit of the same clan rides this unit, you may call this unit to (RC))"
        legacy = "[AUTO]:When another &lt;Kagero&gt; rides this unit, you may call this card to a (RC)."
        ability, _ = compile_skill(modern, 0)
        self.assertEqual(ability["conditions"], ["RIDING_SAME_CLAN"])
        ability, _ = compile_skill(printed_skills(legacy)[0], 0)
        import json

        self.assertEqual(
            json.loads(ability["conditions"][0].removeprefix("RIDER_FILTER ")),
            {"clan": "Kagero"},
        )
        self.assertEqual(ability["effects"], ["CALL RIDDEN_SELF"])
        exclusion = '[AUTO]:When a <Murakumo> not named "Stealth Dragon, Magatsu Breath" rides this unit, you may call this card to (RC).'
        ability, _ = compile_skill(exclusion, 0)
        self.assertEqual(
            json.loads(ability["conditions"][0].removeprefix("RIDER_FILTER "))[
                "excluded_names"
            ],
            ["Stealth Dragon, Magatsu Breath"],
        )

    def test_named_ride_chains_preserve_rider_and_search_names(self):
        text = '[AUTO]:When a card named "Blaster Javelin" rides this unit, search your deck for up to one card named "Blaster Dark", reveal it to your opponent, put it into your hand, and shuffle your deck.'
        ability, _ = compile_skill(text, 0)
        import json

        self.assertEqual(
            json.loads(ability["conditions"][0].removeprefix("RIDER_FILTER ")),
            {"name": "Blaster Javelin"},
        )
        self.assertEqual(
            json.loads(ability["effects"][0].removeprefix("SEARCH_CALL "))["filter"],
            {"name": "Blaster Dark"},
        )

    def test_top_inspection_preserves_the_choice_to_keep_or_bottom(self):
        import json

        for suffix, destination, optional in [
            ("the top or the bottom", "deck_bottom", True),
            ("top", "deck_top", False),
        ]:
            ability, reason = compile_skill(
                "[AUTO]:When this unit is placed on (VC) or (RC), look at the top card of your deck, and put that card on "
                + suffix
                + " of your deck.",
                0,
            )
            self.assertIsNotNone(ability, reason)
            plan = json.loads(ability["effects"][0].removeprefix("SEARCH_CALL "))
            self.assertEqual(
                (plan["top"], plan["destination"], plan["up_to"]),
                (1, destination, optional),
            )

    def test_search_destinations_and_windows_are_not_discarded(self):
        import json

        for zone in ["hand", "soul", "drop zone"]:
            text = (
                "[ACT](VC):Look at up to ten cards from the top of your deck, search for up to one <Granblue> from among them, put it into your "
                + zone
                + ", and shuffle your deck."
            )
            ability, reason = compile_skill(text, 0)
            self.assertIsNotNone(ability, reason)
            plan = json.loads(ability["effects"][0].removeprefix("SEARCH_CALL "))
            self.assertEqual(
                (plan["destination"], plan["top"], plan["filter"], plan["shuffle"]),
                (zone.replace(" zone", ""), 10, {"clan": "Granblue"}, True),
            )

    def test_opponent_chooses_its_own_retirements(self):
        import json

        text = "[ACT](VC):[Counter-Blast 1] Your opponent chooses two of his or her rear-guards, and retires them."
        ability, reason = compile_skill(text, 0)
        self.assertIsNotNone(ability, reason)
        plan = json.loads(ability["effects"][0].removeprefix("CHOOSE_UNITS "))
        self.assertTrue(plan["chooser_opponent"])
        self.assertTrue(plan["opponent"])
        self.assertTrue(plan["rear_only"])
        self.assertEqual(plan["count"], 2)
        self.assertIsNone(
            compile_skill(text.replace("retires them", "does an unknown action"), 0)[0]
        )

    def test_effect_retirement_watchers_keep_the_controller_requirement(self):
        import json

        text = "[AUTO](RC):When your opponent's rear-guard is put into the drop zone due to an effect from one of your cards, draw a card."
        ability, reason = compile_skill(text, 0)
        self.assertIsNotNone(ability, reason)
        event = json.loads(ability["conditions"][0].removeprefix("WATCH "))
        self.assertTrue(event["by_own_effect"])
        self.assertTrue(event["opponent"])
        self.assertEqual(ability["effects"], ["DRAW 1"])

    def test_independent_actions_after_counterblast_compile_in_order(self):
        ability, reason = compile_skill(
            "[AUTO](VC):[Counter-Blast 2] When this unit attacks a vanguard, you may pay the cost. If you do, [Soul-Charge 1], choose one of your <Bermuda Triangle> rear-guards, return it to your hand, and this unit gets [Power] +5000 until end of that battle.",
            0,
        )
        self.assertIsNotNone(ability, reason)
        self.assertEqual(ability["cost"], "CB2")
        self.assertEqual(ability["effects"][0], "SOUL_CHARGE 1")
        self.assertTrue(ability["effects"][1].startswith("CHOOSE_UNITS "))
        self.assertEqual(ability["effects"][2], "BATTLE_POWER SELF 5000")

    def test_broken_grant_enclosure_is_one_skill_and_keeps_its_cost(self):
        text = "[CONT](RC):If you have an <Angel Feather> vanguard, this unit gets <br>[ACT](RC):[Put this unit into your soul & Choose an <Angel Feather> from your hand, and put it into your damage zone] Choose a card from your damage zone, and put it into your hand<br>."
        skills = printed_skills(text)
        self.assertEqual(len(skills), 1)
        ability, reason = compile_skill(skills[0], 0)
        self.assertIsNotNone(ability, reason)
        self.assertTrue(ability["effects"][0].startswith("CONT_GRANT "))

    def test_attack_step_and_source_deck_move_preserve_battle_duration(self):
        ability, reason = compile_skill(
            "[AUTO](VC):At the beginning of your attack step, if this unit's [Power] is 14000 or greater, this unit gets [Critical] +1 until end of that battle.",
            0,
        )
        self.assertIsNotNone(ability, reason)
        self.assertEqual(ability["timing"], "ATTACK_START")
        self.assertEqual(ability["effects"], ["BATTLE_CRITICAL SELF +1"])
        ability, reason = compile_skill(
            "[ACT](RC):[Soul-Blast 1] Draw a card, and put this unit on the top of your deck.",
            0,
        )
        self.assertIsNotNone(ability, reason)
        self.assertEqual(ability["effects"], ["DRAW 1", "MOVE SELF DECK_TOP"])

    def test_named_boost_target_may_include_a_comma(self):
        ability, reason = compile_skill(
            '[AUTO](RC):When this unit boosts a card named "Great Silver Wolf, Garmore", the boosted unit gets [Power] +5000 until end of that battle.',
            0,
        )
        self.assertIsNotNone(ability, reason)
        self.assertEqual(
            ability["conditions"], ["BOOSTED_NAME=Great Silver Wolf, Garmore"]
        )
        self.assertEqual(ability["effects"], ["BATTLE_POWER BOOSTED 5000"])

    def test_top_deck_payment_and_hand_reveal_are_explicit_costs(self):
        for prefix, expected in [
            (
                "Put two cards from the top of your deck into your drop zone",
                "PAY_DECK_TOP drop & PAY_DECK_TOP drop",
            ),
            ("Bind one card face up from the top of your deck", "PAY_DECK_TOP bind"),
            (
                "Choose a grade 3 <Kagero> unit from your hand, and reveal it",
                "REVEAL_HAND ",
            ),
        ]:
            a, reason = compile_skill("[ACT](RC):[" + prefix + "] Draw a card.", 0)
            self.assertIsNotNone(a, reason)
            if expected.endswith(" "):
                self.assertTrue(a["cost"].startswith(expected))
                self.assertEqual(
                    json.loads(a["cost"].removeprefix(expected)),
                    {"min_grade": 3, "max_grade": 3, "clan": "Kagero"},
                )
            else:
                self.assertEqual(a["cost"], expected)

    def test_non_field_auto_uses_its_declared_zone(self):
        a, reason = compile_skill(
            "[AUTO]Soul:When another of your grade 3 or greater <Oracle Think Tank> is placed on (VC), you may call this card to (RC).",
            0,
        )
        self.assertIsNotNone(a, reason)
        self.assertEqual(
            (a["timing"], a["zones"], a["effects"]),
            ("WATCH", ["SOUL"], ["CALL_SOURCE"]),
        )
        self.assertTrue(a["optional"])

    def test_reveal_and_move_cost_binds_the_source_card(self):
        for position in ["top", "bottom"]:
            a, reason = compile_skill(
                "[ACT](Hand):[Reveal this card to your opponent, and put it on the "
                + position
                + " of your deck] Draw a card.",
                0,
            )
            self.assertIsNotNone(a, reason)
            self.assertEqual(a["zones"], ["HAND"])
            self.assertEqual(a["cost"], "REVEAL_SOURCE_DECK_" + position.upper())

    def test_permanent_and_aura_clans_are_distinct_rules(self):
        a, reason = compile_skill("[CONT]:This card is also a <Gold Paladin>.", 0)
        self.assertIsNotNone(a, reason)
        self.assertEqual(a["effects"], ["ADDITIONAL_CLAN Gold Paladin"])
        a, reason = compile_skill(
            '[CONT](VC):All of your rear-guards with "Я" in its card name is also a <Link Joker>, and during your turn get [Power] +4000.',
            0,
        )
        self.assertIsNotNone(a, reason)
        self.assertTrue(a["effects"][0].startswith("CLAN_AURA "))
        power = json.loads(a["effects"][1].removeprefix("CONT_GRANT "))
        self.assertEqual(power["ability"]["conditions"], ["OWN_TURN"])
        self.assertEqual(power["ability"]["effects"], ["POWER SELF 4000"])
        self.assertTrue(power["rear_only"])

    def test_quintet_reveal_and_guard_is_one_dependent_operation(self):
        a, reason = compile_skill(
            "[AUTO]:[Counter-Blast 1] When this unit is placed on (GC) from hand, if you have an <Aqua Force> vanguard, you may pay the cost. If you do, reveal five cards from the top of your deck. Call all <Aqua Force> to (GC) at [Rest] from among them, and put the rest into your drop zone.",
            0,
        )
        self.assertIsNotNone(a, reason)
        self.assertEqual(a["cost"], "CB1")
        self.assertTrue(a["optional"])
        self.assertEqual(len(a["effects"]), 1)
        plan = json.loads(a["effects"][0].removeprefix("SEARCH_CALL "))
        self.assertEqual(
            (plan["top"], plan["count"], plan["destination"]), (5, 5, "guardian")
        )
        self.assertTrue(plan["reveal"] and plan["auto_select"] and plan["drop_rest"])
        self.assertFalse(plan["up_to"])

    def test_same_column_and_delayed_call_return_are_retained(self):
        a, reason = compile_skill(
            "[ACT](RC):Search your deck for up to one grade 1 or less <Shadow Paladin>, call it to (RC) in the same column as this unit, and shuffle your deck.",
            0,
        )
        self.assertIsNotNone(a, reason)
        self.assertTrue(
            json.loads(a["effects"][0].removeprefix("SEARCH_CALL "))["same_column"]
        )
        a, reason = compile_skill(
            '[ACT](RC):Search your deck for up to one card named "Example", call it to (RC), shuffle your deck, and at the end of that turn, return that unit to your hand.',
            0,
        )
        self.assertIsNotNone(a, reason)
        actions = json.loads(a["effects"][0].removeprefix("SEARCH_CALL "))["actions"]
        self.assertEqual(
            actions,
            [
                {
                    "kind": "end_turn_move",
                    "to": "hand",
                    "bottom": False,
                    "shuffle": False,
                }
            ],
        )

    def test_called_card_count_is_a_runtime_condition(self):
        a, reason = compile_skill(
            "[ACT](VC):Choose up to three <Bermuda Triangle> from your hand, and call them to separate open (RC). If you called three cards, this unit gets [Power] +10000 until end of that battle.",
            0,
        )
        self.assertIsNotNone(a, reason)
        clause = json.loads(a["effects"][1].removeprefix("CLAUSE "))
        self.assertEqual(clause["conditions"], ["LAST_CALLED 3"])
        self.assertEqual(clause["effects"], ["BATTLE_POWER SELF 10000"])

    def test_hand_reveal_count_is_distinct_from_trigger_checks(self):
        a, reason = compile_skill(
            '[ACT](VC):Choose up to three cards named "Example" from your hand, and reveal them. If you reveal three cards, choose a card from your damage zone, and turn it face up.',
            0,
        )
        self.assertIsNotNone(a, reason)
        reveal = json.loads(a["effects"][0].removeprefix("REVEAL_CARDS "))
        self.assertEqual(
            (reveal["count"], reveal["up_to"], reveal["filter"]),
            (3, True, {"name": "Example"}),
        )
        clause = json.loads(a["effects"][1].removeprefix("CLAUSE "))
        self.assertEqual(clause["conditions"], ["LAST_REVEALED 3"])

    def test_unlock_watcher_retains_opponent_end_phase(self):
        a, reason = compile_skill(
            "[AUTO](RC):During your opponent's end phase, when an opponent's locked card is unlocked, lock that unit.",
            0,
        )
        self.assertIsNotNone(a, reason)
        self.assertEqual(a["timing"], "WATCH")
        self.assertIn("OPPONENT_TURN", a["conditions"])
        watch = next(
            json.loads(x.removeprefix("WATCH "))
            for x in a["conditions"]
            if x.startswith("WATCH ")
        )
        self.assertEqual((watch["kind"], watch["opponent"]), ("unlocked", True))

    def test_unsupported_reveal_continuation_does_not_compile_as_quintet(self):
        a, _ = compile_skill(
            "[AUTO]:[Counter-Blast 1] When this unit is placed on (GC) from hand, you may pay the cost. If you do, reveal five cards from the top of your deck. Call all <Aqua Force> to (GC) at [Rest] from among them, and do an unknown action.",
            0,
        )
        self.assertIsNone(a)


if __name__ == "__main__":
    unittest.main()
