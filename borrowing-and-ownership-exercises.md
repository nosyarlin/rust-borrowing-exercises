# Rust Borrowing and Ownership Practice

This practice set is designed to help you internalize Rust borrowing and ownership through small, focused exercises in increasing difficulty.

## How to Use This File

For each exercise:

1. Write your first attempt quickly.
2. Compile early and often.
3. Read compiler errors carefully.
4. Explain each error in your own words (as comments or notes).
5. Fix issues with borrowing and references first, before using `clone()`.

### Practice Rules

- Prefer `&str` over `String` for read-only string inputs.
- Prefer borrowing over cloning.
- Use `clone()` only when you can explain why it is necessary.
- Aim to understand:
  - move semantics
  - immutable vs mutable borrows
  - lifetimes inferred by the compiler

---

## Exercise 1: Ownership Moves vs Clones (Easy)

Build a tiny program that passes a `String` through different functions.

### Requirements

- Create these functions:
  - `fn consume(s: String)` prints and drops `s`
  - `fn borrow(s: &String)` prints without taking ownership
  - `fn mutate(s: &mut String)` appends `"!"`
- In `main`, call them in different orders.
- Intentionally trigger compiler errors (for learning), then fix them.

### What to Practice

- Calling `consume` moves ownership.
- Borrowing with `&` allows read-only access.
- Mutable borrowing with `&mut` allows mutation but must be exclusive.

### Success Criteria

- You can predict which calls compile and which do not.
- You can fix move/borrow errors without blindly cloning.

---

## Exercise 2: Word Counter with References (Easy-Medium)

Write functions that work with borrowed string slices.

### Requirements

- Implement:
  - `fn word_count(text: &str) -> usize`
  - `fn longest_word(text: &str) -> &str`
- Use `split_whitespace`.
- `longest_word` must return a slice referencing the original input.

### Add Tests For

- empty input
- one word
- multiple words
- punctuation cases

### What to Practice

- `&str` borrowing patterns.
- Returning borrowed references safely.
- Avoiding allocation and unnecessary owned `String` values.

### Success Criteria

- No cloning needed for normal cases.
- Tests pass and returned `&str` clearly comes from input.

---

## Exercise 3: Mini Library System (Medium)

Create a small model of a library and practice borrowing from collections.

### Data Model

```rust
struct Book { id: u32, title: String, is_checked_out: bool }
struct Library { books: Vec<Book> }
```

### Requirements

Implement these methods:

- `add_book(&mut self, title: String) -> u32`
- `checkout(&mut self, id: u32) -> Result<(), String>`
- `return_book(&mut self, id: u32) -> Result<(), String>`
- `find_by_title(&self, query: &str) -> Vec<&Book>`

### Constraints

- Do not clone books in `find_by_title`.
- Use `iter()` for read-only traversal.
- Use `iter_mut()` for mutation.

### What to Practice

- Borrowing from `Vec<T>`.
- Choosing between immutable and mutable iteration.
- Returning references tied to `&self`.

### Success Criteria

- You can mutate checkout state safely.
- Search returns references, not owned copies.

---

## Exercise 4: Text Buffer Command Engine (Medium-Hard)

Build a mini text buffer with methods that expose clear borrowing behavior.

### Data Model

```rust
struct TextBuffer { content: String }
```

### Requirements

Implement:

- `insert(&mut self, idx: usize, s: &str)`
- `delete_range(&mut self, start: usize, end: usize)`
- `preview(&self, n: usize) -> &str`
- `replace_word(&mut self, from: &str, to: &str)`

Then add a simple command runner:

- define an `enum Command`
- execute commands one by one against `TextBuffer`

### Constraints

- Avoid `clone()` unless absolutely necessary.
- Design APIs around borrowed inputs (`&str`) and `&mut self`.

### What to Practice

- Exclusive mutable borrows during edits.
- Shared immutable borrows for read-only previews.
- API design that cooperates with ownership rules.

### Success Criteria

- Buffer operations compile cleanly with minimal cloning.
- You can explain why each method takes `&self` or `&mut self`.

---

## Reflection Checklist (After Each Exercise)

- What values were moved?
- What values were borrowed immutably?
- What values were borrowed mutably?
- Where did the borrow start and end?
- Did you use `clone()`? If yes, was it really necessary?
- Could the function signature be improved to borrow instead of own?

## Optional Stretch Goal

After finishing all 4 exercises, refactor at least one exercise to reduce ownership friction:

- convert `String` parameters to `&str` where ownership is not needed
- reduce clones
- improve method signatures for clearer borrowing intent
