use m03_ex00::{parse_hp, parse_pair, sum_hp, ParseError};

#[test]
fn hp_ok() {
    assert_eq!(parse_hp("42"), Ok(42));
    assert_eq!(parse_hp("  100\n"), Ok(100));
    assert_eq!(parse_hp("0"), Ok(0));
}

#[test]
fn hp_errors() {
    assert_eq!(parse_hp(""), Err(ParseError::Empty));
    assert_eq!(parse_hp("   "), Err(ParseError::Empty));
    assert_eq!(parse_hp(" abc "), Err(ParseError::NotANumber("abc".into())));
    assert_eq!(parse_hp("-5"), Err(ParseError::NotANumber("-5".into())));
    assert_eq!(
        parse_hp("99999999999"),
        Err(ParseError::NotANumber("99999999999".into()))
    );
    assert_eq!(parse_hp("101"), Err(ParseError::OutOfRange(101)));
}

#[test]
fn pairs() {
    assert_eq!(parse_pair("alice=80"), Ok(("alice".into(), 80)));
    assert_eq!(parse_pair(" bob = 7 "), Ok(("bob".into(), 7)));
    assert_eq!(parse_pair("alice"), Err(ParseError::MissingSeparator));
    assert_eq!(parse_pair("=80"), Err(ParseError::Empty));
    assert_eq!(parse_pair("alice="), Err(ParseError::Empty));
    assert_eq!(
        parse_pair("alice=x"),
        Err(ParseError::NotANumber("x".into()))
    );
}

#[test]
fn sums() {
    assert_eq!(sum_hp("10, 20,30"), Ok(60));
    assert_eq!(sum_hp("100"), Ok(100));
    assert_eq!(sum_hp(""), Err(ParseError::Empty));
    assert_eq!(sum_hp("10,,20"), Err(ParseError::Empty));
    assert_eq!(sum_hp("10,x,200"), Err(ParseError::NotANumber("x".into())));
    assert_eq!(sum_hp("10,200,x"), Err(ParseError::OutOfRange(200)));
}

#[test]
fn display() {
    assert_eq!(ParseError::Empty.to_string(), "empty input");
    assert_eq!(ParseError::MissingSeparator.to_string(), "missing '='");
    assert_eq!(
        ParseError::NotANumber("x".into()).to_string(),
        "not a number: x"
    );
    assert_eq!(ParseError::OutOfRange(101).to_string(), "out of range: 101");
}

#[test]
fn is_a_std_error() {
    fn boxed() -> Result<u32, Box<dyn std::error::Error>> {
        Ok(parse_hp("nope")?)
    }
    assert_eq!(
        boxed().map_err(|e| e.to_string()),
        Err("not a number: nope".to_string())
    );
}
