mod args;
mod hash;
mod tests;
mod worker;

use args::parse_args;
use worker::spawn_workers;

fn main() {
    let args = parse_args();
    let (rx, stop) = spawn_workers(&args);

    let mut count = 0;

    for (num, hash) in rx.iter() {
        println!("{num}, \"{hash}\"");
        count += 1;
        if count >= args.results {
            stop.store(true, std::sync::atomic::Ordering::Relaxed);
            break;
        }
    }

    eprintln!("Found {count} matching hashes.");
}
