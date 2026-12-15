use m03_ex01::{parse_line, ProtoError, ServerMessage};

fn ok(s: &str) -> ServerMessage {
    ServerMessage::Ok(s.into())
}

fn evt(scope: &str, kind: &str, args: &[&str]) -> ServerMessage {
    ServerMessage::Evt {
        scope: scope.into(),
        kind: kind.into(),
        args: args.iter().map(|s| s.to_string()).collect(),
    }
}

#[test]
fn oks() {
    assert_eq!(parse_line("OK"), Ok(ok("")));
    assert_eq!(parse_line("OK\n"), Ok(ok("")));
    assert_eq!(
        parse_line("OK room=loc.bakery\n"),
        Ok(ok("room=loc.bakery"))
    );
    assert_eq!(parse_line("OK hello proto=1\r\n"), Ok(ok("hello proto=1")));
    let json = r#"OK { "npc": "guard", "dialogue": "Stay safe, traveler." }"#;
    assert_eq!(
        parse_line(json),
        Ok(ok(
            r#"{ "npc": "guard", "dialogue": "Stay safe, traveler." }"#
        ))
    );
}

#[test]
fn errs() {
    assert_eq!(
        parse_line("ERR NOT_FOUND no such item\n"),
        Ok(ServerMessage::Err {
            code: "NOT_FOUND".into(),
            reason: "no such item".into()
        })
    );
    assert_eq!(parse_line("ERR"), Err(ProtoError::MissingField("code")));
    assert_eq!(
        parse_line("ERR NOT_FOUND"),
        Err(ProtoError::MissingField("reason"))
    );
}

#[test]
fn evts() {
    assert_eq!(
        parse_line("EVT GLOBAL CHAT alice Hello everyone\n"),
        Ok(evt("GLOBAL", "CHAT", &["alice", "Hello", "everyone"]))
    );
    assert_eq!(
        parse_line("EVT ROOM PRESENCE LEAVE alice"),
        Ok(evt("ROOM", "PRESENCE", &["LEAVE", "alice"]))
    );
    assert_eq!(parse_line("EVT ROOM TICK"), Ok(evt("ROOM", "TICK", &[])));
    assert_eq!(parse_line("EVT"), Err(ProtoError::MissingField("scope")));
    assert_eq!(
        parse_line("EVT ROOM"),
        Err(ProtoError::MissingField("type"))
    );
}

#[test]
fn bad_lines() {
    assert_eq!(parse_line(""), Err(ProtoError::EmptyLine));
    assert_eq!(parse_line("\n"), Err(ProtoError::EmptyLine));
    assert_eq!(
        parse_line("OKAY"),
        Err(ProtoError::UnknownPrefix("OKAY".into()))
    );
    assert_eq!(
        parse_line("ok fine"),
        Err(ProtoError::UnknownPrefix("ok".into()))
    );
    assert_eq!(
        parse_line("HELLO there"),
        Err(ProtoError::UnknownPrefix("HELLO".into()))
    );
}

#[test]
fn roundtrip() {
    for line in [
        "OK",
        "OK room=loc.bakery",
        "OK hello proto=1",
        "ERR NOT_FOUND no such item",
        "EVT ROOM PRESENCE ENTER alice",
        "EVT ROOM TICK",
    ] {
        let msg = parse_line(line).map_err(|e| e.to_string());
        assert_eq!(msg.map(|m| m.to_line()), Ok(line.to_string()));
    }
}

#[test]
fn errors_display_something() {
    assert!(!ProtoError::EmptyLine.to_string().is_empty());
    assert!(ProtoError::UnknownPrefix("X".into())
        .to_string()
        .contains('X'));
    assert!(ProtoError::MissingField("code")
        .to_string()
        .contains("code"));
}
