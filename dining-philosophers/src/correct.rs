/*
Simulating the behavior of the dining philosophers problem
*/

use std::{sync::{Arc, Mutex}, thread::{self, JoinHandle}, time::Duration};

use crate::objects::{Chopstick};
use crate::globals::{N, ITERS, SLEEP_TIME, MEALS};

fn own_chopsticks(t_id: i32, mut id_1: i32, mut id_2: i32, chopsticks: Arc<Vec<Mutex<Chopstick>>>) {
    if id_1 < 0 && id_1 >= N {
        println!("No id_1 {id_1} exists");
        return
    }
    if id_2 < 0 && id_2 >= N {
        println!("No id_2 {id_2} exists");
        return
    }

    // If last philospher change order that we try to own chopsticks
    // to prevent deadlock
    if t_id == N - 1 {
        let tmp = id_2;
        id_2 = id_1;
        id_1 = tmp;
    }

    println!("thread {t_id} acquiring chopstick {id_1}...");
    let mut c1 = chopsticks[id_1 as usize].lock().unwrap();
    c1.owned = true;

    println!("thread {t_id} acquiring chopstick {id_2}...");
    let mut c2 = chopsticks[id_2 as usize].lock().unwrap();
    c2.owned = true;

    let mut secs = SLEEP_TIME;
    if secs == -1 {
        secs = rand::random_range(1..10);
    }

    println!("thread {t_id} sleeping for {secs} sec(s)");
    thread::sleep(Duration::from_secs(secs as u64));

    c1.owned = false;
    c2.owned = false;
}

/// This can deadlock. It is possible that each thread picks up the chopstick 
/// to the left of it, and then each thread is indefinitely blocked waiting 
/// to pick up the chopstick to the right of it!
fn init(chopsticks: Arc<Vec<Mutex<Chopstick>>>) -> Vec<JoinHandle<()>> {
    let mut res: Vec<JoinHandle<()>> = vec![];

    for t_id in 0..N {
        let cs = chopsticks.clone();
        res.push(thread::spawn(move || {
            let mut id_1 = t_id - 1;
            let id_2 = t_id;

            if id_1 < 0 {
                id_1 = N-1;
            }


            for _ in 0..MEALS {
                own_chopsticks(t_id, id_1, id_2, cs.clone());
            }
        }))
    }

    res
}

pub fn entry_point() {
    let mut j = 0;
    while j < ITERS || ITERS == -1 {
        if j == ITERS && ITERS >= 0 {
            break;
        }

        println!("iteration {j}");
        let mut chopsticks: Vec<Mutex<Chopstick>> = vec![];
        for i in 0..N {
            chopsticks.push(Mutex::new(Chopstick { id: i, owned: false }));
        }

        let chopsticks = Arc::new(chopsticks);
        let handles = init(chopsticks);

        for handle in handles { 
            handle.join().unwrap();
        }

        j += 1;
    }
}
