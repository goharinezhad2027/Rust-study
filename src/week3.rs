 fn add_os( program: &mut String){
     program.push_str(" os");
 }

 fn print_str(program: &String ){

    println!("{}",program);
 }
fn main() {


    let mut program = String::from("system programing in");

    print_str(&program);

    add_os(&mut program);

    print_str(&program);
}