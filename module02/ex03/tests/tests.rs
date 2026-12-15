use m02_ex03::{describe_all, longest_description, Describe, Item, Npc, Role, Room};

fn sword() -> Item {
    Item {
        id: "item.sword".into(),
        name: "Rusty Sword".into(),
        weight: 3,
    }
}

fn npc(name: &str, role: Role, hp: u32) -> Npc {
    Npc {
        name: name.into(),
        role,
        hp,
    }
}

fn bakery(exits: &[&str]) -> Room {
    Room {
        id: "loc.bakery".into(),
        name: "Bakery".into(),
        exits: exits.iter().map(|s| s.to_string()).collect(),
    }
}

#[test]
fn items() {
    assert_eq!(sword().name(), "Rusty Sword");
    assert_eq!(sword().describe(), "Rusty Sword (item.sword, 3kg)");
}

#[test]
fn npcs() {
    assert_eq!(
        npc("Bandit", Role::Enemy, 30).describe(),
        "Bandit, an enemy with 30 HP"
    );
    assert_eq!(
        npc("Guard", Role::Dialogue, 50).describe(),
        "Guard, who likes to talk"
    );
    assert_eq!(
        npc("Elder", Role::QuestGiver, 10).describe(),
        "Elder, who has a quest for you"
    );
}

#[test]
fn rooms() {
    assert_eq!(
        bakery(&["north", "west"]).describe(),
        "Bakery. Exits: north, west"
    );
    assert_eq!(bakery(&[]).describe(), "Bakery. Exits: none");
}

#[test]
fn default_headline() {
    assert_eq!(sword().headline(), "== RUSTY SWORD ==");
    assert_eq!(bakery(&[]).headline(), "== BAKERY ==");
}

#[test]
fn static_dispatch() {
    let npcs = vec![
        npc("Guard", Role::Dialogue, 1),
        npc("Bandit", Role::Enemy, 7),
    ];
    assert_eq!(
        describe_all(&npcs),
        vec!["Guard, who likes to talk", "Bandit, an enemy with 7 HP"]
    );
    assert!(describe_all::<Item>(&[]).is_empty());
}

#[test]
fn dynamic_dispatch() {
    let s = sword();
    let g = npc("Guard", Role::Dialogue, 1);
    let r = bakery(&["north"]);
    let mixed: Vec<&dyn Describe> = vec![&s, &g, &r];
    assert_eq!(
        longest_description(&mixed),
        Some("Rusty Sword (item.sword, 3kg)".into())
    );
    assert_eq!(longest_description(&[]), None);
}
