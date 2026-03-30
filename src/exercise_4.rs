pub fn run() {
    let mut buffer = TextBuffer::new();
    Command::Insert {
        idx: 0,
        s: String::from("hello world"),
    }
    .call(&mut buffer);
    let preview = Command::Preview { n: 5 }.call(&mut buffer);
    println!("Preview: {}", preview.unwrap());

    Command::DeleteRange { start: 6, end: 7 }.call(&mut buffer);
    let preview = Command::Preview { n: 10 }.call(&mut buffer);
    println!("Preview: {}", preview.unwrap());

    Command::ReplaceWord {
        from: String::from("hello"),
        to: String::from("holá"),
    }
    .call(&mut buffer);
    let preview = Command::Preview { n: 9 }.call(&mut buffer);
    println!("Preview: {}", preview.unwrap());
}

struct TextBuffer {
    content: String,
}

impl TextBuffer {
    pub fn new() -> Self {
        TextBuffer {
            content: String::new(),
        }
    }

    /// if char idx is out of bounds, this function returns
    /// the last byte's idx
    fn char_idx_to_byte_idx(&self, n: usize) -> usize {
        let mut char_count = 0;
        let mut end_byte = self.content.len();

        for (byte_idx, _) in self.content.char_indices() {
            if char_count == n {
                end_byte = byte_idx;
                break;
            }
            char_count += 1;
        }

        end_byte
    }

    /// inserts str slice into content at idx using char indexing
    fn insert(&mut self, idx: usize, s: &str) {
        let byte_idx = self.char_idx_to_byte_idx(idx);
        self.content.insert_str(byte_idx, s);
    }

    /// Removes chars from start to end. Start inclusive. End exclusive.
    fn delete_range(&mut self, start: usize, end: usize) {
        let start_byte_idx = self.char_idx_to_byte_idx(start);
        let end_byte_idx = self.char_idx_to_byte_idx(end);
        self.content.replace_range(start_byte_idx..end_byte_idx, "");
    }

    /// Returns a reference to the first n chars in content
    fn preview(&self, n: usize) -> &str {
        if n == 0 {
            return "";
        }

        let end_byte = self.char_idx_to_byte_idx(n);
        &self.content[..end_byte]
    }

    /// Finds all occurrences of "from" and replace them with "to"
    fn replace_word(&mut self, from: &str, to: &str) {
        self.content = self.content.replace(from, to);
    }
}

enum Command {
    Insert { idx: usize, s: String },
    DeleteRange { start: usize, end: usize },
    Preview { n: usize },
    ReplaceWord { from: String, to: String },
}

impl Command {
    fn call(self, buffer: &mut TextBuffer) -> Option<String> {
        match self {
            Command::Insert { idx, s } => {
                buffer.insert(idx, &s);
                None
            }
            Command::DeleteRange { start, end } => {
                buffer.delete_range(start, end);
                None
            }
            Command::Preview { n } => Some(buffer.preview(n).to_string()),
            Command::ReplaceWord { from, to } => {
                buffer.replace_word(&from, &to);
                None
            }
        }
    }
}

#[cfg(test)]
mod test_text_buffer {
    use super::*;

    #[test]
    fn test_new() {
        let buffer = TextBuffer::new();
        assert_eq!(buffer.content, "");
    }

    #[test]
    fn test_insert() {
        let mut buffer = TextBuffer::new();

        // insert at the start
        buffer.insert(0, "tést");
        assert_eq!(buffer.content, "tést");

        // insert at the middle
        buffer.insert(2, "mpe");
        assert_eq!(buffer.content, "témpest");
    }

    #[test]
    fn test_delete_range() {
        let mut buffer = TextBuffer::new();
        buffer.insert(0, "somé body once told me the world is gonna roll me");

        // delete from the beginning
        buffer.delete_range(0, 4);
        assert_eq!(
            buffer.content,
            " body once told me the world is gonna roll me"
        );

        // delete from the middle
        buffer.delete_range(6, 11);
        assert_eq!(buffer.content, " body told me the world is gonna roll me");
    }

    #[test]
    fn test_preview() {
        let mut buffer = TextBuffer::new();
        buffer.insert(0, "test");
        let preview = buffer.preview(3);
        assert_eq!(preview, "tes");
    }

    #[test]
    fn test_replace_word() {
        let mut buffer = TextBuffer::new();
        buffer.insert(
            0,
            "The duck walked up to the lemonade stand and said to the man",
        );
        buffer.replace_word("the", "this");
        assert_eq!(
            buffer.content,
            "The duck walked up to this lemonade stand and said to this man"
        );
    }
}
