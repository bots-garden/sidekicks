use yaml_probe::edit::remove_agent;
fn main() {
    let mut args = std::env::args().skip(1);
    let content = std::fs::read_to_string(args.next().unwrap()).unwrap();
    match remove_agent(&content, &args.next().unwrap()) {
        Ok(out) => print!("{out}"),
        Err(e) => eprintln!("ERROR: {e}"),
    }
}
