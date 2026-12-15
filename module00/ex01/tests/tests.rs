use m00_ex01::{collatz_steps, fizz_buzz, is_prime};

#[test]
fn fizz_buzz_basics() {
    assert_eq!(fizz_buzz(1), "1");
    assert_eq!(fizz_buzz(3), "Fizz");
    assert_eq!(fizz_buzz(5), "Buzz");
    assert_eq!(fizz_buzz(15), "FizzBuzz");
    assert_eq!(fizz_buzz(0), "FizzBuzz");
    assert_eq!(fizz_buzz(98), "98");
}

#[test]
fn collatz() {
    assert_eq!(collatz_steps(0), None);
    assert_eq!(collatz_steps(1), Some(0));
    assert_eq!(collatz_steps(6), Some(8));
    assert_eq!(collatz_steps(27), Some(111));
}

#[test]
fn small_primes() {
    let primes: Vec<u32> = (0..30).filter(|&n| is_prime(n)).collect();
    assert_eq!(primes, vec![2, 3, 5, 7, 11, 13, 17, 19, 23, 29]);
}

#[test]
fn composite_numbers() {
    assert!(!is_prime(91));
    assert!(!is_prime(65_536));
    assert!(!is_prime(4_294_967_295));
}

#[test]
fn biggest_u32_prime() {
    assert!(is_prime(4_294_967_291));
}
