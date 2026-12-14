/*
Simulating the behavior of the dining philosophers problem
*/

use std::{sync::{Arc, Mutex}, thread::{self, JoinHandle}, time::Duration};

const N: i32 = 5;
const SLEEP_TIME: u64 = 0;
const ITERS: i32 = 100;

fn own_chopsticks(t_id: i32, id_1: i32, id_2: i32, chopsticks: Arc<Vec<Mutex<Chopstick>>>) {
    if id_1 < 0 && id_1 >= N {
        println!("No id_1 {id_1} exists");
        return
    }
    if id_2 < 0 && id_2 >= N {
        println!("No id_2 {id_2} exists");
        return
    }

    println!("thread {t_id} acquiring chopstick {id_1}...");
    let mut c1 = chopsticks[id_1 as usize].lock().unwrap();
    c1.owned = true;

    println!("thread {t_id} acquiring chopstick {id_2}...");
    let mut c2 = chopsticks[id_2 as usize].lock().unwrap();
    c2.owned = true;

    println!("thread {t_id} sleeping for {SLEEP_TIME} sec(s)");
    thread::sleep(Duration::from_secs(SLEEP_TIME));

    c1.owned = false;
    c2.owned = false;
}

/// This can deadlock. It is possible that each thread picks up the chopstick 
/// to the left of it, and then each thread is indefinitely blocked waiting 
/// to pick up the chopstick to the right of it!
fn deadlock(chopsticks: Arc<Vec<Mutex<Chopstick>>>) -> Vec<JoinHandle<()>> {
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

struct Chopstick {
    id: i32,
    owned: bool,
}

fn main() {
    for j in 0..ITERS {
        println!("iteration {j}");
        let mut chopsticks: Vec<Mutex<Chopstick>> = vec![];
        for i in 0..N {
            chopsticks.push(Mutex::new(Chopstick { id: i, owned: false }));
        }

        let chopsticks = Arc::new(chopsticks);
        let handles = deadlock(chopsticks);

        for handle in handles { 
            handle.join().unwrap();
        }
    }
}
