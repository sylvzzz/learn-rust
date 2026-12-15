use m02_ex02::{Channel, Command};

fn all() -> Vec<Command> {
    vec![
        Command::Connect {
            name: "alice".into(),
        },
        Command::Look,
        Command::Move("north".into()),
        Command::Chat {
            channel: Channel::Room,
            text: "hi all".into(),
        },
        Command::Take("item.herbs".into()),
        Command::Drop("rusty sword".into()),
        Command::Attack("bandit".into()),
        Command::Who,
        Command::Quit,
    ]
}

#[test]
fn channels() {
    assert_eq!(Channel::Global.as_str(), "GLOBAL");
    assert_eq!(Channel::Room.as_str(), "ROOM");
    assert_eq!(Channel::Group.as_str(), "GROUP");
}

#[test]
fn verbs() {
    let verbs: Vec<&str> = all().iter().map(|c| c.verb()).collect();
    assert_eq!(
        verbs,
        ["CONNECT", "LOOK", "MOVE", "CHAT", "TAKE", "DROP", "ATTACK", "WHO", "QUIT"]
    );
}

#[test]
fn lines() {
    let lines: Vec<String> = all().iter().map(|c| c.to_line()).collect();
    assert_eq!(
        lines,
        [
            "CONNECT alice",
            "LOOK",
            "MOVE north",
            "CHAT ROOM hi all",
            "TAKE item.herbs",
            "DROP rusty sword",
            "ATTACK bandit",
            "WHO",
            "QUIT",
        ]
    );
    let global = Command::Chat {
        channel: Channel::Global,
        text: "Hello everyone".into(),
    };
    assert_eq!(global.to_line(), "CHAT GLOBAL Hello everyone");
}

#[test]
fn categories() {
    let world: Vec<bool> = all().iter().map(|c| c.changes_world()).collect();
    assert_eq!(
        world,
        [false, false, true, false, true, true, true, false, false]
    );
    let social: Vec<bool> = all().iter().map(|c| c.is_social()).collect();
    assert_eq!(
        social,
        [false, false, false, true, false, false, false, true, false]
    );
}
