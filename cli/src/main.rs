#![forbid(unsafe_code)]
use health_core::*;

fn fixture(provider: &str, record: &str, start: i64, end: i64, count: u64) -> ObservationInput {
    ObservationInput {
        profile: Identifier::new("synthetic-demo").unwrap(),
        source: SourceKey {
            provider: Identifier::new(provider).unwrap(),
            record: Identifier::new(record).unwrap(),
        },
        metric: Metric::Steps,
        original: Quantity {
            milli: count * 1000,
            unit: Unit::Count,
        },
        window: Window::new(start, end, 0).unwrap(),
        method: Method::Imported,
    }
}

fn main() -> std::process::ExitCode {
    let args: Vec<_> = std::env::args().skip(1).collect();
    match args.as_slice() {
        [x] if x == "--version" => {
            println!(
                "gc-health {} (synthetic development preview)",
                env!("CARGO_PKG_VERSION")
            );
        }
        [x] if x == "demo" => {
            let mut ledger = Ledger::new(Identifier::new("synthetic-demo").unwrap());
            let a = fixture("watch", "a", 0, 60_000, 120);
            ledger.ingest(a.clone()).unwrap();
            let replay = ledger.ingest(a).unwrap();
            ledger
                .ingest(fixture("phone", "b", 30_000, 90_000, 100))
                .unwrap();
            ledger
                .ingest(fixture("watch", "c", 90_000, 150_000, 140))
                .unwrap();
            let result = ledger
                .summarize_steps(Window::new(0, 150_000, 0).unwrap())
                .unwrap();
            println!("SYNTHETIC DATA ONLY — no real health records");
            println!("Replay: {:?}", replay);
            println!("Unambiguous steps: {}", result.unambiguous_steps);
            println!("Excluded overlapping records: {}", result.overlap_records);
            println!("Accepted records: {}", result.accepted_records);
            println!("Accepted coverage: {} ms", result.accepted_coverage_ms);
            println!("This is a partial, conservative total; not a daily step count.");
        }
        [] => {
            println!("gc-health: synthetic development preview\nCommands: demo, --version, --help\nNo real-data ingestion or persistence is enabled.");
        }
        [x] if x == "--help" || x == "help" => {
            println!("gc-health demo       Run an in-memory synthetic overlap example\ngc-health --version  Print preview version\nNo real-data ingestion or persistence is enabled.");
        }
        _ => {
            eprintln!("Unsupported command. Use --help.");
            return std::process::ExitCode::from(2);
        }
    }
    std::process::ExitCode::SUCCESS
}
