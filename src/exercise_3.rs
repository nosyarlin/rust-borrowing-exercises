use std::sync::atomic::{AtomicUsize, Ordering};

pub fn run() {
    // Create Library
    let books = vec![
        Book::new("You Are The Apple Of My Eye"),
        Book::new("Twilight"),
    ];
    let mut library = Library::new(books);
    println!("Created library");

    // Add books
    library.add_book("New Moon");
    library.add_book("Breaking Dawn");
    library.add_book("Eclipse");
    println!("Added books");

    // Find by title
    let id_to_borrow: u32;
    {
        let search_results = library.find_by_title("moon");
        let book_result = search_results
            .first()
            .expect("Should have found at least one book");
        id_to_borrow = book_result.id;
    }
    println!("Found book, id: {}", id_to_borrow);

    // Checkout book
    library
        .checkout(id_to_borrow)
        .expect("Should be able to checkout");
    println!("Book checked out");
    // checking out the same book again should fail
    library.checkout(id_to_borrow).unwrap_or_else(|err| {
        eprintln!("Unable to checkout book: {err}");
    });

    // Return book
    library
        .return_book(id_to_borrow)
        .expect("Should be able to return book");
    println!("Book returned");
    // able to checkout book again after it has been returned
    library.checkout(id_to_borrow).unwrap_or_else(|err| {
        eprintln!("Unable to checkout book: {err}");
    });
    println!("Book checked out");
}

static NEXT_BOOK_ID: AtomicUsize = AtomicUsize::new(0);
#[derive(Debug)]
struct Book {
    id: u32,
    title: String,
    lowercase_title: String,
    is_checked_out: bool,
}
impl Book {
    pub fn new(title: &str) -> Self {
        Self {
            id: NEXT_BOOK_ID.fetch_add(1, Ordering::SeqCst) as u32,
            title: title.to_string(),
            lowercase_title: title.to_lowercase(),
            is_checked_out: false,
        }
    }
}
struct Library {
    books: Vec<Book>,
}

impl Library {
    pub fn new(books: Vec<Book>) -> Self {
        Self { books }
    }

    fn add_book(&mut self, title: &str) -> u32 {
        let new_book = Book::new(title);
        let id = new_book.id;
        self.books.push(new_book);
        id
    }

    fn checkout(&mut self, id: u32) -> Result<(), String> {
        let book_option = self.books.iter_mut().find(|book| book.id == id);
        match book_option {
            Some(book) => {
                if book.is_checked_out {
                    Err(format!(
                        "Book is not available, id: {}, title: {}",
                        id, book.title
                    ))
                } else {
                    book.is_checked_out = true;
                    Ok(())
                }
            }
            None => Err(format!("Book not found, id: {}", id)),
        }
    }

    fn return_book(&mut self, id: u32) -> Result<(), String> {
        let book_option = self.books.iter_mut().find(|book| book.id == id);
        match book_option {
            Some(book) => {
                book.is_checked_out = false;
                Ok(())
            }
            None => Err(format!("Book not found, id: {}", id)),
        }
    }

    fn find_by_title(&self, query: &str) -> Vec<&Book> {
        let lowercase_query = query.to_lowercase();
        self.books
            .iter()
            .filter(|book| book.lowercase_title.contains(&lowercase_query))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_new_library() {
        let mut library = Library::new(Vec::new());
        assert_eq!(library.books.len(), 0);

        library = Library::new(vec![Book::new("Book 1")]);
        assert_eq!(library.books.len(), 1);
        assert_eq!(library.books[0].title, "Book 1");
    }

    #[test]
    fn test_add_book() {
        let mut library = Library::new(Vec::new());
        library.add_book("Book 1");
        assert_eq!(library.books.len(), 1);
        assert_eq!(library.books[0].title, "Book 1");
    }

    #[test]
    fn test_checkout() {
        let mut library = Library::new(vec![Book::new("Book 1")]);
        let book = &library.books[0];
        let book_id = book.id;

        // happy case
        let mut result = library.checkout(book_id);
        assert!(result.is_ok());

        // book not available
        result = library.checkout(book_id);
        assert!(result.is_err());

        // book not found
        result = library.checkout(book_id + 1);
        assert!(result.is_err());
    }

    #[test]
    fn test_return_book() {
        let mut library = Library::new(vec![Book::new("title")]);
        let book = &library.books[0];
        let book_id = book.id;
        let mut result = library.checkout(book_id);
        assert!(result.is_ok());

        // happy case
        result = library.return_book(book_id);
        assert!(result.is_ok());

        // book not found
        result = library.return_book(book_id + 1);
        assert!(result.is_err());
    }

    #[test]
    fn test_find_by_title() {
        // empty library
        let mut library = Library::new(Vec::new());
        let mut search_result = library.find_by_title("test");
        assert_eq!(search_result.len(), 0);

        // found no books
        library.add_book("Book title 1");
        search_result = library.find_by_title("test");
        assert_eq!(search_result.len(), 0);

        // found one book
        search_result = library.find_by_title("book");
        assert_eq!(search_result.len(), 1);
        assert_eq!(search_result[0].title, "Book title 1");

        // found two books
        library.add_book("book title 2");
        library.add_book("this should not be returned!");
        search_result = library.find_by_title("book");
        assert_eq!(search_result.len(), 2);

        let book_1_search_result = search_result
            .iter()
            .filter(|book| book.title == "Book title 1")
            .collect::<Vec<&&Book>>();
        assert_eq!(book_1_search_result.first().unwrap().title, "Book title 1");

        let book_2_search_result = search_result
            .iter()
            .filter(|book| book.title == "book title 2")
            .collect::<Vec<&&Book>>();
        assert_eq!(book_2_search_result.first().unwrap().title, "book title 2");
    }
}
