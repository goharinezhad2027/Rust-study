



fn add_os(text: &mut String) {
    text.push_str(" Operating System");
}

fn print_text(text: &str) {
    println!("{}", text);
}

fn main() {
    let mut language = String::from("Rust");

    print_text(&language);

    add_os(&mut language);

    print_text(&language);

}