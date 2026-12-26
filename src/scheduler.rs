
#[derive(Clone, Copy, PartialEq)]
enum Scheduler {
    Fifo,
    Sjf,
    Stcf,
}
#[derive(Clone, Copy, PartialEq)]
struct Job {
    arrival_time: u32,
    length: u32,
    remained_length: u32,
    state: JobState,
}
#[derive(Clone, Copy, PartialEq)]
enum JobState {
    Ready,
    Running,
    Done,
    Blocked,
}

fn times(jobs: Vec<Job>, scheduler: Scheduler) -> (Vec<u32>, Vec<u32>) {
    match scheduler {
        Scheduler::Fifo => times_in_fifo(jobs),
        Scheduler::Sjf => times_in_sjf(jobs),
        Scheduler::Stcf => times_in_stcf(jobs)
    }
}

fn times_in_sjf(mut jobs: Vec<Job>) -> (Vec<u32>, Vec<u32>) {
    let mut current_cpu_time = 0;
    let mut response_times = Vec::with_capacity(jobs.len());
    let mut turnaround_times = Vec::with_capacity(jobs.len());

    while !jobs.is_empty() {
        match next_ready_job_index(&jobs, current_cpu_time) {
            Some(index) => {
                let job = &mut jobs[index];
                job.state = JobState::Running;
                response_times.push(current_cpu_time - job.arrival_time);
                current_cpu_time += job.length;
                turnaround_times.push(current_cpu_time - job.arrival_time);
                job.state = JobState::Done;
                jobs.remove(index);
            }
            None => {
                // The CPU is idle until the next arrival.
                current_cpu_time = jobs.iter().map(|job| job.arrival_time).min().unwrap();
            }
        }
    }
    (response_times, turnaround_times)
}
fn times_in_stcf(mut jobs: Vec<Job>) -> (Vec<u32>, Vec<u32>) {
    
    let cpu_scheduling_pick_time = 1;
    let mut current_cpu_time = 0;
    let mut response_times = Vec::with_capacity(jobs.len());
    let mut turnaround_times = Vec::with_capacity(jobs.len());


    while !jobs.is_empty() {
        

        match next_ready_job_index_frcm(&jobs,current_cpu_time){
            Some(index)=>{
                let job = &mut jobs[index];
                if job.state == JobState::Ready
                {
                    response_times.push(current_cpu_time - job.arrival_time);
                }
                job.state = JobState::Running;
                job.remained_length -= cpu_scheduling_pick_time;
                current_cpu_time += cpu_scheduling_pick_time;
                job.state = JobState::Blocked;
                if job.remained_length == 0
                {
                    job.state = JobState::Done;
                    turnaround_times.push(current_cpu_time-job.arrival_time);
                    jobs.remove(index);
                }

            }
            None => {
                current_cpu_time = jobs.iter().map(|job| job.arrival_time).min().unwrap();
            }
        }
    }
    return (response_times, turnaround_times)
}
fn times_in_fifo(mut jobs: Vec<Job>) -> (Vec<u32>, Vec<u32>) {
    jobs.sort_by_key(|job| job.arrival_time);
    let mut current_cpu_time = 0;
    let mut response_times = Vec::with_capacity(jobs.len());
    let mut turnaround_times = Vec::with_capacity(jobs.len());
    for job in &mut jobs {
        current_cpu_time = current_cpu_time.max(job.arrival_time);
        job.state = JobState::Running;
        response_times.push(current_cpu_time - job.arrival_time);
        current_cpu_time += job.length;
        turnaround_times.push(current_cpu_time - job.arrival_time);
        job.state = JobState::Done;
    }
    (response_times, turnaround_times)
}

fn next_ready_job_index(jobs: &[Job], current_time: u32) -> Option<usize> {
    jobs.iter()
        .enumerate()
        .filter(|(_, job)| job.arrival_time <= current_time)
        .min_by_key(|(_, job)| job.length)
        .map(|(index, _)| index)
}

fn next_ready_job_index_frcm(jobs: &[Job],current_time:u32)->Option<usize>{
    jobs.iter()
    .enumerate()
    .filter(|(_,job)| job.remained_length > 0 && job.arrival_time <= current_time)
    .min_by_key(|(_, job)| job.remained_length)
    .map(|(index,_)| index)
}

fn main() {
    let jobs = vec![
        Job {
            arrival_time: 0,
            length: 800,
            remained_length: 800,
            state: JobState::Ready,
        },
        Job {
            arrival_time: 1,
            length: 400,
            remained_length: 400,
            state: JobState::Ready,
        },
        Job {
            arrival_time: 2,
            length: 200,
            remained_length: 200,
            state: JobState::Ready,
        },
          Job {
            arrival_time: 15,
            length: 200,
            remained_length: 200,
            state: JobState::Ready,
        },
    ];

    for (name, scheduler) in [("FIFO", Scheduler::Fifo), ("SJF", Scheduler::Sjf),("STCF",Scheduler::Stcf)] {
        let (response, turnaround) = times(jobs.clone(), scheduler);
        println!("{name}: response times {response:?}, turnaround times {turnaround:?}");
    }

}
