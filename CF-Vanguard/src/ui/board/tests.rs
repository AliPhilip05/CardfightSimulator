use super::*;

#[test]
fn each_front_circle_aligns_with_its_back_circle() {
    let layout = BattlefieldLayout::new(Rect::new(16.0, 74.0, 1408.0, 681.0));
    for cpu in [true, false] {
        let front = [
            layout.rear_center(1, cpu),
            layout.vanguard_center(cpu),
            layout.rear_center(3, cpu),
        ];
        let back = [0, 2, 4].map(|slot| layout.rear_center(slot, cpu));
        for (front, back) in front.into_iter().zip(back) {
            assert_eq!(front.x, back.x);
            let expected = if cpu {
                CPU_FRONT_Y
            } else {
                TABLE_HEIGHT - CPU_FRONT_Y
            };
            assert_eq!(front.y, expected);
            let expected = if cpu {
                CPU_BACK_Y
            } else {
                TABLE_HEIGHT - CPU_BACK_Y
            };
            assert_eq!(back.y, expected);
        }
    }
    assert_eq!(
        layout.vanguard_center(true).x,
        layout.vanguard_center(false).x
    );
}

#[test]
fn shrinking_the_table_preserves_unit_and_guardian_hit_areas() {
    let layout = BattlefieldLayout::new(Rect::new(16.0, 74.0, 744.0, 440.0));
    for cpu in [true, false] {
        for slot in 0..5 {
            let center = layout.point(layout.rear_center(slot, cpu));
            assert_eq!(layout.rear_at(center, cpu), Some(slot));
            assert_eq!(layout.rear_at(center, !cpu), None);
            assert!(!layout.vanguard_at(center, cpu));
        }
        assert!(layout.vanguard_at(layout.point(layout.vanguard_center(cpu)), cpu));
    }
    let center = layout.guardian_center();
    assert!(layout.guardian_at(layout.point(center)));
    assert!(!layout.guardian_at(layout.point(center + GUARDIAN_RADII)));
}

#[test]
fn overlapping_damage_stays_in_one_pocket_and_each_exposed_strip_is_clickable() {
    for size in [
        vec2(MIN_WIDTH, TABLE_HEIGHT),
        vec2(1330.0, 662.0),
        vec2(744.0, 440.0),
    ] {
        let layout = BattlefieldLayout::new(Rect::new(0.0, 0.0, size.x, size.y));
        for cpu in [true, false] {
            let pocket = layout.rect(layout.damage_center(cpu), DAMAGE_POCKET);
            for count in 1..=6 {
                for index in 0..count {
                    let card = layout.damage_card(index, cpu);
                    assert!(card.w > card.h, "damage cards must stay sideways");
                    let strip = vec2(
                        card.center().x,
                        if cpu {
                            card.bottom() - DAMAGE_STEP * layout.scale * 0.5
                        } else {
                            card.top() + DAMAGE_STEP * layout.scale * 0.5
                        },
                    );
                    assert_eq!(layout.damage_at(strip, count, cpu), Some(index));
                    assert_eq!(layout.damage_at(strip, 0, cpu), None);
                    assert_eq!(layout.damage_at(strip, count, !cpu), None);
                    assert!(pocket.contains(card.point()));
                    assert!(pocket.contains(vec2(card.right(), card.bottom())));
                    assert!(layout.bounds.contains(card.point()));
                    assert!(layout.bounds.contains(vec2(card.right(), card.bottom())));
                    if index + 1 < count {
                        assert!(card.overlaps(&layout.damage_card(index + 1, cpu)));
                    }
                }
                let top = layout.damage_card(count - 1, cpu);
                assert_eq!(layout.damage_at(top.center(), count, cpu), Some(count - 1));
            }
        }
    }
}

#[test]
fn guardian_accepts_cards_on_both_halves_of_the_complete_circle() {
    let layout = BattlefieldLayout::new(Rect::new(0.0, 0.0, MIN_WIDTH, TABLE_HEIGHT));
    let center = layout.guardian_center();
    for y in [-35.0, 35.0] {
        assert!(layout.guardian_at(layout.point(center + vec2(0.0, y))));
    }
    assert!(!layout.guardian_at(layout.point(center + vec2(0.0, 60.0))));
}
