struct Process {
    pid:u32,
    name:String,
    is_running:bool
}

impl Process {


    fn showInfo(&self){

        println!("pid:{}", self.pid);
        println!("Pid:{}", self.name);
        println!("Pid:{}", self.is_running);

    }
}


fn main(){


    let a  = Process{
        pid:12,
        name:String::from("process 1"),
        is_running:true
    };

    a.showInfo();
}