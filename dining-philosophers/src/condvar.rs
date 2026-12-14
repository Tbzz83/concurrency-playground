use std::{sync::{Arc, Condvar, Mutex, atomic::{AtomicBool, Ordering}}, thread::{self, JoinHandle}, time::Duration};
use crate::objects::Chopstick;
use crate::globals::{N, ITERS, SLEEP_TIME};

fn own_chopsticks(t_id: i32, id_1: i32, id_2: i32, chopsticks: Arc<Vec<(Mutex<Chopstick>, Condvar, AtomicBool)>>) {
    if id_1 < 0 && id_1 >= N {
        println!("No id_1 {id_1} exists");
        return
    }
    if id_2 < 0 && id_2 >= N {
        println!("No id_2 {id_2} exists");
        return
    }

    let (cl_2, ccv_2, c_is_owned_2) = &chopsticks[id_2 as usize];
    let (cl_1, ccv_1, c_is_owned_1) = &chopsticks[id_1 as usize];

    let mut c_mg_1 = cl_1.lock().unwrap();
    while !c_is_owned_2.load(Ordering::Relaxed) {
        c_mg_1 = ccv_2.wait(c_mg_1).unwrap();
    }

    // Acquired 1 and 2
    c_is_owned_1.store(true, Ordering::Relaxed);

    let mut c_mg_2 = cl_2.lock().unwrap();

    // Acquired 2 and 1
    c_is_owned_2.store(true, Ordering::Relaxed);
}


/// This can deadlock. It is possible that each thread picks up the chopstick 
/// to the left of it, and then each thread is indefinitely blocked waiting 
/// to pick up the chopstick to the right of it!
fn init(chopsticks: Arc<Vec<(Mutex<Chopstick>, Condvar, AtomicBool)>>) -> Vec<JoinHandle<()>> {
    let mut res: Vec<JoinHandle<()>> = vec![];

    for t_id in 0..N {
        let cs = chopsticks.clone();
        res.push(thread::spawn(move || {
            let mut id_1 = t_id - 1;
            let id_2 = t_id;

            if id_1 < 0 {
                id_1 = N-1;
            }

            own_chopsticks(t_id, id_1, id_2, cs);
        }))
    }

    res
}

pub fn entry_point() {
    for j in 0..ITERS {
        println!("iteration {j}");
        let mut chopsticks: Vec<(Mutex<Chopstick>, Condvar, AtomicBool)> = vec![];
        for i in 0..N {
            //chopsticks.push((Mutex::new(Chopstick { id: i, owned: false },Condvar::new())));
            chopsticks.push((Mutex::new(Chopstick{id: i, owned: false}), Condvar::new(), false.into()));
        }

        let chopsticks = Arc::new(chopsticks);
        let handles = init(chopsticks);

        for handle in handles { 
            handle.join().unwrap();
        }
    }
}
