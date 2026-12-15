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
        todo!()
    }
}

impl Command {
    pub fn verb(&self) -> &'static str {
        todo!()
    }

    /// The RFC line, without the trailing newline.
    pub fn to_line(&self) -> String {
        todo!()
    }

    pub fn changes_world(&self) -> bool {
        todo!()
    }

    pub fn is_social(&self) -> bool {
        todo!()
    }
}
