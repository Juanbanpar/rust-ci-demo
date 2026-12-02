/// Converts text into a lowercase ASCII slug.
///
/// Runs of non-alphanumeric characters become a single separator between words.
///
/// ```
/// assert_eq!(rust_ci_demo::slugify("Hello, Rust CI!"), "hello-rust-ci");
/// ```
pub fn slugify(text: &str) -> String {
    let mut slug = String::new();
    let mut separator_pending = false;

    for byte in text.bytes() {
        if byte.is_ascii_alphanumeric() {
            if separator_pending {
                slug.push('-');
            }
            slug.push(char::from(byte.to_ascii_lowercase()));
            separator_pending = false;
        } else {
            separator_pending = !slug.is_empty();
        }
    }

    slug
}

#[cfg(test)]
mod tests {
    use super::slugify;

    #[test]
    fn trims_and_collapses_separators() {
        assert_eq!(slugify("  Rust___CI 2026! "), "rust-ci-2026");
    }

    #[test]
    fn returns_empty_without_ascii_letters_or_digits() {
        assert!(slugify("❄️ ...").is_empty());
    }
}
