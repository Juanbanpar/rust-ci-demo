#![no_main]

use libfuzzer_sys::fuzz_target;
use rust_ci_demo::slugify;

fuzz_target!(|text: &str| {
    let slug = slugify(text);
    assert!(
        slug.bytes()
            .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-')
    );
    assert!(!slug.starts_with('-'));
    assert!(!slug.ends_with('-'));
    assert!(!slug.contains("--"));
    assert_eq!(slugify(&slug), slug);
});
