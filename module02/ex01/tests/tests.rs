use m02_ex01::Direction;
use m02_ex01::Direction::*;

#[test]
fn parses_full_and_short_names() {
    assert_eq!(Direction::parse("north"), Some(North));
    assert_eq!(Direction::parse("  SOUTH\n"), Some(South));
    assert_eq!(Direction::parse("E"), Some(East));
    assert_eq!(Direction::parse("w"), Some(West));
    assert_eq!(Direction::parse("Up"), Some(Up));
    assert_eq!(Direction::parse("d"), Some(Down));
}

#[test]
fn rejects_garbage() {
    assert_eq!(Direction::parse(""), None);
    assert_eq!(Direction::parse("nort"), None);
    assert_eq!(Direction::parse("north east"), None);
    assert_eq!(Direction::parse("x"), None);
}

#[test]
fn opposites() {
    for d in Direction::all() {
        assert_ne!(d, d.opposite());
        assert_eq!(d, d.opposite().opposite());
    }
    assert_eq!(North.opposite(), South);
    assert_eq!(East.opposite(), West);
    assert_eq!(Up.opposite(), Down);
}

#[test]
fn display_roundtrip() {
    assert_eq!(Direction::all(), [North, South, East, West, Up, Down]);
    for d in Direction::all() {
        assert_eq!(Direction::parse(&d.to_string()), Some(d));
    }
    assert_eq!(North.to_string(), "north");
}
