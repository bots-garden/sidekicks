use yaml_probe::validate::validate;
fn main() {
    for file in std::env::args().skip(1) {
        let content = std::fs::read_to_string(&file).unwrap();
        let problems = validate(&content);
        if problems.is_empty() {
            println!("{file}: ok");
        }
        for p in problems {
            println!(
                "{file}:{}:{}  [{}] {} {}",
                p.line,
                p.column,
                p.path,
                p.message,
                p.hint.unwrap_or_default()
            );
        }
    }
}
