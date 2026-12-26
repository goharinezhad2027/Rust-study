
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
    let a = process{
        pid:10,
        name:String::from("process 1"),
        is_running:true
    } ;
    print_str(&a.name);
    println!("Pid:{}",a.pid);
    println!("process name:{}",a.name);
    println!("is process Running:{}",a.is_running);

}

struct process {
    pid:u32,
    name:String,
    is_running:bool

}