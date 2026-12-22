//! module02/ex02 — command

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Channel {
    Global,
    Room,
    Group,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Command {
    Connect { name: String },
    Look,
    Move(String),
    Chat { channel: Channel, text: String },
    Take(String),
    Drop(String),
    Attack(String),
    Who,
    Quit,
}

impl Channel {
    pub fn as_str(self) -> &'static str {
        // returns the match
        match self {
            Channel::Global => "GLOBAL",
            Channel::Room => "ROOM",
            Channel::Group => "GROUP",
        }
    }
}

impl Command {
    pub fn verb(&self) -> &'static str {
        match self {
            // { .. } this has fields but i dont gotta name´em rn
            Command::Connect { .. } => "CONNECT",
            Command::Look => "LOOK",
            Command::Move(_) => "MOVE",
            Command::Chat { .. } => "CHAT",
            Command::Take(_) => "TAKE",
            Command::Drop(_) => "DROP",
            Command::Attack(_) => "ATTACK",
            Command::Who => "WHO",
            Command::Quit => "QUIT",
        }
    }

    /// The RFC line, without the trailing newline.
    pub fn to_line(&self) -> String {
        match self {
            Command::Connect { name } => format!("CONNECT {name}"),
            Command::Look => "LOOK".to_string(),
            Command::Move(direction) => format!("MOVE {direction}"),
            Command::Chat { channel, text } => {
                format!("CHAT {} {text}", channel.as_str())
            }
            Command::Take(item) => format!("TAKE {item}"),
            Command::Drop(item) => format!("DROP {item}"),
            Command::Attack(target) => format!("ATTACK {target}"),
            Command::Who => "WHO".to_string(),
            Command::Quit => "QUIT".to_string(),
        }
    }

    pub fn changes_world(&self) -> bool {
        match self {
            Command::Move(_) | Command::Take(_) | Command::Drop(_) | Command::Attack(_) => true,
            // tudo resto ser falso
            Command::Connect { .. }
            | Command::Look
            | Command::Chat { .. }
            | Command::Who
            | Command::Quit => false,
        }
    }

    pub fn is_social(&self) -> bool {
        match self {
            Command::Chat { .. } | Command::Who => true,
            Command::Connect { .. }
            | Command::Look
            | Command::Move(_)
            | Command::Take(_)
            | Command::Drop(_)
            | Command::Attack(_)
            | Command::Quit => false,
        }
    }
}
