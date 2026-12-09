use health_core::*;

fn id(s: &str) -> Identifier {
    Identifier::new(s).unwrap()
}
fn window(a: i64, b: i64) -> Window {
    Window::new(a, b, 0).unwrap()
}
fn steps(
    profile: &str,
    provider: &str,
    record: &str,
    a: i64,
    b: i64,
    count: u64,
) -> ObservationInput {
    ObservationInput {
        profile: id(profile),
        source: SourceKey {
            provider: id(provider),
            record: id(record),
        },
        metric: Metric::Steps,
        original: Quantity {
            milli: count * 1000,
            unit: Unit::Count,
        },
        window: window(a, b),
        method: Method::Imported,
    }
}
#[test]
fn exact_replay_is_idempotent() {
    let mut l = Ledger::new(id("synthetic"));
    let x = steps("synthetic", "device-a", "1", 0, 10, 12);
    assert_eq!(l.ingest(x.clone()), Ok(IngestOutcome::Inserted));
    assert_eq!(l.ingest(x), Ok(IngestOutcome::ExactReplay));
    assert_eq!(l.records().count(), 1);
}
#[test]
fn conflicting_replay_preserves_original() {
    let mut l = Ledger::new(id("synthetic"));
    l.ingest(steps("synthetic", "device-a", "1", 0, 10, 12))
        .unwrap();
    assert_eq!(
        l.ingest(steps("synthetic", "device-a", "1", 0, 10, 13)),
        Err(Error::SourceConflict)
    );
    assert_eq!(l.records().next().unwrap().original().original.milli, 12000);
}
#[test]
fn profile_isolation_rejects_wrong_profile() {
    let mut l = Ledger::new(id("synthetic-a"));
    assert_eq!(
        l.ingest(steps("synthetic-b", "device-a", "1", 0, 10, 12)),
        Err(Error::WrongProfile)
    );
    assert_eq!(l.records().count(), 0);
}
#[test]
fn provider_namespace_prevents_collision() {
    let mut l = Ledger::new(id("synthetic"));
    for p in ["a", "b"] {
        l.ingest(steps("synthetic", p, "same", 0, 10, 12)).unwrap();
    }
    assert_eq!(l.records().count(), 2);
    let s = l.summarize_steps(window(0, 20)).unwrap();
    assert_eq!(
        (s.unambiguous_steps, s.overlap_records, s.accepted_records),
        (0, 2, 0)
    );
}
#[test]
fn overlaps_and_adjacent_intervals() {
    let mut l = Ledger::new(id("synthetic"));
    for (r, a, b, c) in [
        ("a", 0, 10, 10),
        ("b", 5, 15, 20),
        ("c", 15, 20, 30),
        ("d", 20, 30, 40),
    ] {
        l.ingest(steps("synthetic", "p", r, a, b, c)).unwrap();
    }
    let s = l.summarize_steps(window(0, 30)).unwrap();
    assert_eq!(
        (
            s.unambiguous_steps,
            s.accepted_records,
            s.overlap_records,
            s.accepted_coverage_ms
        ),
        (70, 2, 2, 15)
    );
}
#[test]
fn nested_intervals_all_flagged() {
    let mut l = Ledger::new(id("synthetic"));
    for (r, a, b) in [("a", 0, 100), ("b", 10, 20), ("c", 30, 40)] {
        l.ingest(steps("synthetic", "p", r, a, b, 1)).unwrap();
    }
    let s = l.summarize_steps(window(0, 100)).unwrap();
    assert_eq!((s.unambiguous_steps, s.overlap_records), (0, 3));
}
#[test]
fn boundary_intersection_not_prorated() {
    let mut l = Ledger::new(id("synthetic"));
    l.ingest(steps("synthetic", "p", "a", 0, 10, 10)).unwrap();
    l.ingest(steps("synthetic", "p", "b", 10, 20, 20)).unwrap();
    let s = l.summarize_steps(window(5, 20)).unwrap();
    assert_eq!(
        (s.unambiguous_steps, s.boundary_records, s.accepted_records),
        (20, 1, 1)
    );
}
#[test]
fn boundary_conflict_excludes_inner_record() {
    let mut l = Ledger::new(id("synthetic"));
    l.ingest(steps("synthetic", "p", "a", 0, 10, 10)).unwrap();
    l.ingest(steps("synthetic", "p", "b", 5, 9, 20)).unwrap();
    let s = l.summarize_steps(window(5, 20)).unwrap();
    assert_eq!(
        (s.unambiguous_steps, s.boundary_records, s.overlap_records),
        (0, 1, 2)
    );
}
#[test]
fn empty_range_has_no_inferred_coverage() {
    let l = Ledger::new(id("synthetic"));
    let s = l.summarize_steps(window(0, 10)).unwrap();
    assert_eq!(
        (
            s.unambiguous_steps,
            s.accepted_coverage_ms,
            s.accepted_records
        ),
        (0, 0, 0)
    );
    assert_eq!(l.summarize_steps(window(0, 0)), Err(Error::InvalidInterval));
}
#[test]
fn units_convert_deterministically() {
    for (metric, unit, raw, canonical, expected) in [
        (
            Metric::Distance,
            Unit::Kilometer,
            1250,
            Unit::Meter,
            1_250_000,
        ),
        (Metric::Distance, Unit::Mile, 1000, Unit::Meter, 1_609_344),
        (Metric::BodyMass, Unit::Pound, 1000, Unit::Kilogram, 454),
        (
            Metric::Hydration,
            Unit::Liter,
            500,
            Unit::Milliliter,
            500_000,
        ),
        (
            Metric::ActiveDuration,
            Unit::Minute,
            1500,
            Unit::Second,
            90_000,
        ),
    ] {
        assert_eq!(
            Quantity { milli: raw, unit }.normalize(metric),
            Ok(Quantity {
                milli: expected,
                unit: canonical
            })
        );
    }
}
#[test]
fn raw_unit_and_offset_preserved() {
    let mut x = steps("synthetic", "p", "a", 0, 10, 1);
    x.metric = Metric::Distance;
    x.original = Quantity {
        milli: 1000,
        unit: Unit::Mile,
    };
    x.window = Window::new(0, 10, -360).unwrap();
    let record = Observation::validate(x.clone()).unwrap();
    assert_eq!(record.original(), &x);
    assert_eq!(record.original().window.offset_minutes(), -360);
    assert_eq!(record.normalized().milli, 1_609_344);
}
#[test]
fn invalid_values_and_units() {
    assert_eq!(
        Quantity {
            milli: 1,
            unit: Unit::Count
        }
        .normalize(Metric::Steps),
        Err(Error::InvalidValue)
    );
    assert_eq!(
        Quantity {
            milli: 1000,
            unit: Unit::Liter
        }
        .normalize(Metric::Steps),
        Err(Error::IncompatibleUnit)
    );
    assert_eq!(
        Quantity {
            milli: 0,
            unit: Unit::BeatsPerMinute
        }
        .normalize(Metric::HeartRate),
        Err(Error::InvalidValue)
    );
    assert_eq!(
        Quantity {
            milli: u64::MAX,
            unit: Unit::Kilometer
        }
        .normalize(Metric::Distance),
        Err(Error::Overflow)
    );
}
#[test]
fn time_and_identifier_validation() {
    assert_eq!(Window::new(-1, 0, 0), Err(Error::InvalidTime));
    assert_eq!(Window::new(2, 1, 0), Err(Error::InvalidTime));
    assert_eq!(
        Window::new(0, 4_102_444_800_000, 0),
        Err(Error::InvalidTime)
    );
    assert_eq!(Window::new(0, 1, 841), Err(Error::InvalidOffset));
    assert_eq!(Identifier::new(""), Err(Error::InvalidIdentifier));
    assert_eq!(Identifier::new("a\nb"), Err(Error::InvalidIdentifier));
    assert_eq!(
        Identifier::new(&"a".repeat(129)),
        Err(Error::InvalidIdentifier)
    );
}
#[test]
fn structural_interval_validation() {
    assert_eq!(
        Observation::validate(steps("synthetic", "p", "a", 10, 10, 1)),
        Err(Error::InvalidInterval)
    );
    let mut x = steps("synthetic", "p", "b", 0, 1000, 1);
    x.metric = Metric::ActiveDuration;
    x.original = Quantity {
        milli: 2000,
        unit: Unit::Second,
    };
    assert_eq!(Observation::validate(x), Err(Error::InvalidValue));
}
#[test]
fn deterministic_regardless_of_ingest_order() {
    let input = [
        steps("synthetic", "a", "1", 0, 20, 10),
        steps("synthetic", "b", "1", 10, 30, 10),
        steps("synthetic", "a", "2", 30, 50, 12),
    ];
    let mut a = Ledger::new(id("synthetic"));
    let mut b = Ledger::new(id("synthetic"));
    for x in &input {
        a.ingest(x.clone()).unwrap();
    }
    for x in input.iter().rev() {
        b.ingest(x.clone()).unwrap();
    }
    assert_eq!(
        a.summarize_steps(window(0, 50)),
        b.summarize_steps(window(0, 50))
    );
}
#[test]
fn overlap_algorithm_matches_pairwise_oracle() {
    // Exhaustive small interval triples, including equal starts/ends and nested intervals.
    let intervals: Vec<_> = (0..5)
        .flat_map(|a| ((a + 1)..=5).map(move |b| (a, b)))
        .collect();
    for &(a, b) in &intervals {
        for &(c, d) in &intervals {
            for &(e, f) in &intervals {
                let data = [(a, b), (c, d), (e, f)];
                let mut l = Ledger::new(id("synthetic"));
                for (i, (start, end)) in data.iter().enumerate() {
                    l.ingest(steps("synthetic", "p", &i.to_string(), *start, *end, 1))
                        .unwrap();
                }
                let expected = data
                    .iter()
                    .enumerate()
                    .filter(|(i, (s, t))| {
                        data.iter()
                            .enumerate()
                            .any(|(j, (u, v))| i != &j && s < v && u < t)
                    })
                    .count();
                let actual = l.summarize_steps(window(0, 5)).unwrap();
                assert_eq!(actual.overlap_records, expected);
                assert_eq!(actual.accepted_records, 3 - expected);
            }
        }
    }
}
