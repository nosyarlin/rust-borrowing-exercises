pub fn run() {
    let text = "An old silent pond...
A frog jumps into the pond,
splash! Silence again.";

    println!("word count: {}", word_count(text));
    println!("longest word: {}", longest_word(text));
}

fn word_count(text: &str) -> usize {
    text.split_whitespace().count()
}

fn longest_word(text: &str) -> &str {
    let mut longest: Option<&str> = None;
    for word in text.split_whitespace() {
        if let Some(curr) = longest
            && curr.chars().count() > word.chars().count()
        {
            continue;
        }
        longest = Some(word);
    }

    longest.unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_word_count() {
        // empty input
        assert_eq!(word_count(""), 0);
        // one word
        assert_eq!(word_count("hello"), 1);
        // multiple words
        assert_eq!(word_count("this is a robbery"), 4);
        // punctuation cases
        let text = "
            An old silent pond...
            A frog jumps into the pond,
            splash! Silence again.
        ";
        assert_eq!(word_count(text), 13);
    }

    #[test]
    fn test_longest_word() {
        // empty input
        assert_eq!(longest_word(""), "");
        // one word
        assert_eq!(longest_word("hello"), "hello");
        // multiple words
        assert_eq!(longest_word("this is a robbery"), "robbery");
        // punctuation cases
        let text = "
            An old silent pond...
            A frog jumps into the pond,
            splash! Silence again.
        ";
        assert_eq!(longest_word(text), "Silence");
    }
}
