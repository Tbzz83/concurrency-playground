mod deadlock;
mod objects;
mod condvar;
mod globals;

fn main() {
    deadlock::entry_point();
}
