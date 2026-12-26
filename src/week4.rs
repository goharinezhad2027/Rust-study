struct Process {
    pid:u32,
    name:String,
    is_running:bool
}
enum ProcessState{
    Running,
    Stopping,
    Waiting
}
impl Process {


    fn show_info(&self){

        println!("pid:{}", self.pid);
        println!("Pid:{}", self.name);
        println!("Pid:{}", self.is_running);

    }
    fn stop(&mut self){
        self.is_running = false;
    }
}


fn main(){


    let mut a  = Process{
        pid:12,
        name:String::from("process 1"),
        is_running:true
    };

    let

    a.show_info();
    a.stop();
    a.show_info();
}