use m02_ex00::Player;

#[test]
fn new_player() {
    let p = Player::new("alice");
    assert_eq!(p.name(), "alice");
    assert_eq!(p.hp(), Player::START_HP);
    assert_eq!(p.max_hp(), 100);
    assert!(p.is_alive());
}

#[test]
fn damage_and_heal() {
    let mut p = Player::new("bob");
    p.take_damage(30);
    assert_eq!(p.hp(), 70);
    p.heal(10);
    assert_eq!(p.hp(), 80);
    p.heal(1000);
    assert_eq!(p.hp(), 100);
    p.take_damage(u32::MAX);
    assert_eq!(p.hp(), 0);
    assert!(!p.is_alive());
}

#[test]
fn respawn_weaker() {
    let mut p = Player::new("carol");
    p.take_damage(100);
    p.respawn();
    assert_eq!(p.hp(), 50);
    assert!(p.is_alive());
}

#[test]
fn display() {
    let mut p = Player::new("alice");
    assert_eq!(p.to_string(), "alice [100/100 HP]");
    p.take_damage(58);
    assert_eq!(format!("{p}"), "alice [42/100 HP]");
    p.take_damage(42);
    assert_eq!(p.to_string(), "alice [0/100 HP] (dead)");
}
