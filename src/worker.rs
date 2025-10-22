use crate::args::Args;
use crate::hash::{ends_with_n_zeros, sha256_hex};
use crossbeam_channel::{unbounded, Receiver};
use std::sync::{
    atomic::{AtomicBool, AtomicU64, Ordering},
    Arc,
};
use std::thread;

pub fn spawn_workers(args: &Args) -> (Receiver<(u64, String)>, Arc<AtomicBool>) {
    let (tx, rx) = unbounded();
    let counter = Arc::new(AtomicU64::new(1));
    let stop = Arc::new(AtomicBool::new(false));

    for _ in 0..args.threads {
        let tx = tx.clone();
        let counter = Arc::clone(&counter);
        let stop = Arc::clone(&stop);
        let zeros = args.zeros;

        thread::spawn(move || {
            while !stop.load(Ordering::Relaxed) {
                let num = counter.fetch_add(1, Ordering::Relaxed);
                let hash = sha256_hex(num);
                if ends_with_n_zeros(&hash, zeros) && tx.send((num, hash)).is_err() {
                    break; // receiver closed
                }
            }
        });
    }

    drop(tx);

    (rx, stop)
}
