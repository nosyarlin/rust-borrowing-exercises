pub fn run() {
    let mut s = String::from("hello world");
    // borrow doesn't need a clone
    borrow(&s);

    // immutable reference above goes out of scope once borrow ends
    // therefore a mutable reference is allowed here
    // mutate requires a mutable reference
    mutate(&mut s);

    // consume has to be called last
    consume(s);

    // bad example that will not compile
    // consume(s);
    // borrow(s);
    // mutate(&s);
}

fn consume(s: String) {
    println!("{s}");
}

fn borrow(s: &str) {
    println!("{s}");
}

fn mutate(s: &mut String) {
    s.push('!');
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn run_with_no_errors() {
        run();
    }

    #[test]
    fn test_mutate() {
        let mut s = String::from("test");
        mutate(&mut s);
        assert_eq!(s, "test!");
    }
}
