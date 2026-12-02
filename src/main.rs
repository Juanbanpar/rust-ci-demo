fn main() {
    let text = std::env::args().skip(1).collect::<Vec<_>>().join(" ");
    println!("{}", rust_ci_demo::slugify(&text));
}
