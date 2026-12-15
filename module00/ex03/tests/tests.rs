use m00_ex03::{apply_damage, fight, heal, respawn_hp, MAX_HP};

#[test]
fn damage_saturates() {
    assert_eq!(apply_damage(MAX_HP, 30), 70);
    assert_eq!(apply_damage(10, 25), 0);
    assert_eq!(apply_damage(0, u32::MAX), 0);
}

#[test]
fn heal_is_capped() {
    assert_eq!(heal(50, 10, MAX_HP), 60);
    assert_eq!(heal(95, 10, MAX_HP), 100);
    assert_eq!(heal(u32::MAX - 1, 5, u32::MAX), u32::MAX);
}

#[test]
fn respawn_is_half() {
    assert_eq!(respawn_hp(100), 50);
    assert_eq!(respawn_hp(99), 49);
    assert_eq!(respawn_hp(1), 0);
}

#[test]
fn player_wins() {
    assert_eq!(fight(100, 30, 10, 5), Some((3, 90, 0)));
}

#[test]
fn player_loses() {
    assert_eq!(fight(10, 100, 1, 6), Some((2, 0, 98)));
}

#[test]
fn one_shot() {
    assert_eq!(fight(1, 5, 50, 1000), Some((1, 1, 0)));
}

#[test]
fn harmless_player_still_dies() {
    assert_eq!(fight(10, 10, 0, 5), Some((2, 0, 10)));
}

#[test]
fn nobody_can_hurt_anybody() {
    assert_eq!(fight(5, 5, 0, 0), None);
}
