//! module00/ex01 — numbers

/// "Fizz", "Buzz", "FizzBuzz" or the number itself.
pub fn fizz_buzz(n: u32) -> String {
    if n % 5 == 0 && n % 3 == 0 {
        // allocates on the heap for the var that recives this
        return "FizzBuzz".to_string();
    } else if n % 5 == 0 {
        return "Buzz".to_string();
    } else if n % 3 == 0 {
        return "Fizz".to_string();        
    }
    return n.to_string();
}

/// Steps for `n` to reach 1 with the Collatz rules. `None` for 0.
/// had to put mut on parameter
/// the thing with mut was this:
/// we can have as much mut as we can, but not &mut
/// rust uses this as the main rules to avoid data races
/// 
/// option means there could be a value, but get ready to 
/// recieve none if it happens
pub fn collatz_steps(mut n: u64) -> Option<u32> {
    if n == 0
    {
        return None;
    }

    let mut steps = 0;

    while n != 1 {
        if n % 2 == 0 {
            n = n / 2;
        } else {
            n = 3 * n + 1;
        }
        steps += 1;
    }

    Some(steps)
}

/// True if `n` is prime. Must be fast for every u32.
pub fn is_prime(mut n: u32) -> bool {
    if n == 0 || n == 1 {
        return false;
    }
    let original: u32 = n;

    n -= 1;
    while n > 1 {
        if original % n == 0 {
            return false;
        }
        n -= 1;
    }
    return true;
}
