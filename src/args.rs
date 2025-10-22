use std::env;

pub struct Args {
    pub zeros: usize,
    pub results: usize,
    pub threads: usize,
}

pub fn parse_args() -> Args {
    let mut zeros = None;
    let mut results = None;
    let mut threads = None;

    let mut args = env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "-N" => zeros = args.next().and_then(|v| v.parse().ok()),
            "-F" => results = args.next().and_then(|v| v.parse().ok()),
            "-T" => threads = args.next().and_then(|v| v.parse().ok()),
            _ => {}
        }
    }

    Args {
        zeros: zeros.expect("Missing -N <zeros>"),
        results: results.expect("Missing -F <results>"),
        threads: threads.unwrap_or_else(num_cpus::get),
    }
}
