use rust_ci_demo::slugify;

#[test]
fn normalizing_twice_gives_the_same_slug() {
    let slug = slugify("Release / Candidate 1");

    assert_eq!(slug, "release-candidate-1");
    assert_eq!(slugify(&slug), slug);
}
