#[cfg(test)]
mod tests {
    use super::super::{args::Args, hash::*, worker::spawn_workers};
    use std::sync::atomic::Ordering;

    #[test]
    fn test_sha256_hex_known_value() {
        let hash = sha256_hex(1);
        assert_eq!(
            hash,
            "6b86b273ff34fce19d6b804eff5a3f5747ada4eaa22f1d49c01e52ddb7875b4b"
        );
    }

    #[test]
    fn test_ends_with_n_zeros() {
        assert!(ends_with_n_zeros("abcd000", 3));
        assert!(ends_with_n_zeros("0000", 3));
        assert!(!ends_with_n_zeros("abc123", 2));
        assert!(ends_with_n_zeros("", 0));
        assert!(ends_with_n_zeros("0", 1));
    }

    #[test]
    fn test_parallel_search_small() {
        let args = Args {
            zeros: 1,
            results: 4,
            threads: 2,
        };
        let (rx, stop) = spawn_workers(&args);

        let results: Vec<_> = rx.iter().take(args.results).collect();
        stop.store(true, Ordering::Relaxed);

        assert_eq!(results.len(), args.results);

        for (_, hash) in &results {
            assert_eq!(hash.len(), 64);
            assert!(ends_with_n_zeros(hash, args.zeros));
        }
    }

    #[test]
    fn test_stop_flag_triggered() {
        let args = Args {
            zeros: 1,
            results: 2,
            threads: 1,
        };
        let (rx, stop) = spawn_workers(&args);

        let _ = rx.iter().take(args.results).collect::<Vec<_>>();
        stop.store(true, Ordering::Relaxed);

        assert!(stop.load(Ordering::Relaxed));
    }
}
