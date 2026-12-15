use std::sync::{Arc, atomic::{AtomicBool, Ordering}};

mod deadlock;
mod objects;
mod correct;
mod globals;


fn main() {
    //deadlock::entry_point();
    correct::entry_point();
}
