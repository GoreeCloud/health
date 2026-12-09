//! Health data foundation. In-memory, synthetic development only.
//! This crate is not an authorization boundary, medical device, or persistence layer.
#![forbid(unsafe_code)]

use std::collections::BTreeMap;

/// Values use fixed-point thousandths of their declared unit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Metric {
    Steps,
    Distance,
    HeartRate,
    BodyMass,
    Hydration,
    ActiveDuration,
    ActiveEnergy,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unit {
    Count,
    Meter,
    Kilometer,
    Mile,
    BeatsPerMinute,
    Kilogram,
    Pound,
    Milliliter,
    Liter,
    Second,
    Minute,
    Kilocalorie,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Method {
    Manual,
    Device,
    Imported,
    Derived,
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Identifier(String);

impl Identifier {
    pub fn new(value: &str) -> Result<Self, Error> {
        if value.is_empty()
            || value.len() > 128
            || !value
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"._-:".contains(&b))
        {
            return Err(Error::InvalidIdentifier);
        }
        Ok(Self(value.to_owned()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    InvalidIdentifier,
    InvalidTime,
    InvalidOffset,
    InvalidInterval,
    InvalidValue,
    IncompatibleUnit,
    Overflow,
    WrongProfile,
    SourceConflict,
}

/// UTC milliseconds. Local offset is the source-record offset, not an inferred time zone.
/// Limit the initial format to [1970-01-01, 2100-01-01).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Window {
    start_ms: i64,
    end_ms: i64,
    offset_minutes: i16,
}

impl Window {
    pub fn new(start_ms: i64, end_ms: i64, offset_minutes: i16) -> Result<Self, Error> {
        const LIMIT: i64 = 4_102_444_800_000;
        if start_ms < 0 || end_ms < start_ms || end_ms >= LIMIT {
            return Err(Error::InvalidTime);
        }
        if !(-840..=840).contains(&offset_minutes) {
            return Err(Error::InvalidOffset);
        }
        Ok(Self {
            start_ms,
            end_ms,
            offset_minutes,
        })
    }

    pub fn start_ms(self) -> i64 {
        self.start_ms
    }
    pub fn end_ms(self) -> i64 {
        self.end_ms
    }
    pub fn offset_minutes(self) -> i16 {
        self.offset_minutes
    }

    fn overlaps(self, other: Self) -> bool {
        self.start_ms < other.end_ms && other.start_ms < self.end_ms
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Quantity {
    pub milli: u64,
    pub unit: Unit,
}

impl Quantity {
    pub fn normalize(self, metric: Metric) -> Result<Self, Error> {
        use Metric::*;
        use Unit::*;
        let (unit, numerator, denominator) = match (metric, self.unit) {
            (Steps, Count) => {
                if self.milli % 1000 != 0 {
                    return Err(Error::InvalidValue);
                }
                (Count, 1, 1)
            }
            (Distance, Meter) => (Meter, 1, 1),
            (Distance, Kilometer) => (Meter, 1000, 1),
            (Distance, Mile) => (Meter, 1_609_344, 1000),
            (HeartRate, BeatsPerMinute) => (BeatsPerMinute, 1, 1),
            (BodyMass, Kilogram) => (Kilogram, 1, 1),
            (BodyMass, Pound) => (Kilogram, 45_359_237, 100_000_000),
            (Hydration, Milliliter) => (Milliliter, 1, 1),
            (Hydration, Liter) => (Milliliter, 1000, 1),
            (ActiveDuration, Second) => (Second, 1, 1),
            (ActiveDuration, Minute) => (Second, 60, 1),
            (ActiveEnergy, Kilocalorie) => (Kilocalorie, 1, 1),
            _ => return Err(Error::IncompatibleUnit),
        };
        let scaled = (self.milli as u128 * numerator + denominator / 2) / denominator;
        let milli = u64::try_from(scaled).map_err(|_| Error::Overflow)?;
        // Structural validation only; not clinical thresholds.
        if matches!(metric, HeartRate | BodyMass) && milli == 0 {
            return Err(Error::InvalidValue);
        }
        Ok(Self { milli, unit })
    }
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct SourceKey {
    pub provider: Identifier,
    pub record: Identifier,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ObservationInput {
    pub profile: Identifier,
    pub source: SourceKey,
    pub metric: Metric,
    pub original: Quantity,
    pub window: Window,
    pub method: Method,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Observation {
    input: ObservationInput,
    normalized: Quantity,
}

impl Observation {
    pub fn validate(input: ObservationInput) -> Result<Self, Error> {
        let is_point = input.window.start_ms == input.window.end_ms;
        match input.metric {
            Metric::HeartRate | Metric::BodyMass | Metric::Hydration if !is_point => {
                return Err(Error::InvalidInterval);
            }
            Metric::Steps | Metric::Distance | Metric::ActiveDuration | Metric::ActiveEnergy
                if is_point =>
            {
                return Err(Error::InvalidInterval)
            }
            _ => {}
        }
        let normalized = input.original.normalize(input.metric)?;
        if input.metric == Metric::ActiveDuration
            && normalized.milli > (input.window.end_ms - input.window.start_ms) as u64
        {
            return Err(Error::InvalidValue);
        }
        Ok(Self { input, normalized })
    }

    pub fn original(&self) -> &ObservationInput {
        &self.input
    }
    pub fn normalized(&self) -> Quantity {
        self.normalized
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IngestOutcome {
    Inserted,
    ExactReplay,
}

/// A single-profile ledger. Callers must authenticate and authorize before constructing or
/// accessing it. No persistence, synchronization, consent enforcement, or clinical validation.
pub struct Ledger {
    profile: Identifier,
    records: BTreeMap<SourceKey, Observation>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StepSummary {
    /// Sum of fully contained, non-overlapping records only.
    pub unambiguous_steps: u64,
    pub accepted_records: usize,
    /// Records excluded because they intersect another record.
    pub overlap_records: usize,
    /// Records intersecting the query but not entirely contained by it.
    pub boundary_records: usize,
    /// Accepted coverage in milliseconds; not inferred wear time.
    pub accepted_coverage_ms: u64,
}

impl Ledger {
    pub fn new(profile: Identifier) -> Self {
        Self {
            profile,
            records: BTreeMap::new(),
        }
    }

    pub fn ingest(&mut self, input: ObservationInput) -> Result<IngestOutcome, Error> {
        if input.profile != self.profile {
            return Err(Error::WrongProfile);
        }
        let observation = Observation::validate(input)?;
        let key = observation.input.source.clone();
        if let Some(existing) = self.records.get(&key) {
            return if existing == &observation {
                Ok(IngestOutcome::ExactReplay)
            } else {
                Err(Error::SourceConflict)
            };
        }
        self.records.insert(key, observation);
        Ok(IngestOutcome::Inserted)
    }

    pub fn records(&self) -> impl Iterator<Item = &Observation> {
        self.records.values()
    }

    /// Conservative interval aggregation. Exclude every record overlapping another
    /// candidate, including boundary-crossing records. Adjacent intervals are independent.
    /// O(n log n) sort + linear overlap scan, never prorate or invent steps.
    pub fn summarize_steps(&self, window: Window) -> Result<StepSummary, Error> {
        if window.start_ms == window.end_ms {
            return Err(Error::InvalidInterval);
        }
        let mut candidates: Vec<&Observation> = self
            .records
            .values()
            .filter(|r| r.input.metric == Metric::Steps && r.input.window.overlaps(window))
            .collect();
        candidates.sort_by_key(|r| (r.input.window.start_ms, r.input.window.end_ms));
        let mut overlaps = vec![false; candidates.len()];
        let mut previous_max: Option<usize> = None;
        for (i, record) in candidates.iter().enumerate() {
            let current = record.input.window;
            if let Some(j) = previous_max {
                let prior = candidates[j].input.window;
                if current.start_ms < prior.end_ms {
                    overlaps[j] = true;
                    overlaps[i] = true;
                }
                if current.end_ms > prior.end_ms {
                    previous_max = Some(i);
                }
            } else {
                previous_max = Some(i);
            }
        }
        let mut result = StepSummary {
            unambiguous_steps: 0,
            accepted_records: 0,
            overlap_records: 0,
            boundary_records: 0,
            accepted_coverage_ms: 0,
        };
        for (record, overlap) in candidates.into_iter().zip(overlaps) {
            let w = record.input.window;
            let boundary = w.start_ms < window.start_ms || w.end_ms > window.end_ms;
            if boundary {
                result.boundary_records += 1;
            }
            if overlap {
                result.overlap_records += 1;
            }
            if boundary || overlap {
                continue;
            }
            result.unambiguous_steps = result
                .unambiguous_steps
                .checked_add(record.normalized.milli / 1000)
                .ok_or(Error::Overflow)?;
            result.accepted_coverage_ms = result
                .accepted_coverage_ms
                .checked_add((w.end_ms - w.start_ms) as u64)
                .ok_or(Error::Overflow)?;
            result.accepted_records += 1;
        }
        Ok(result)
    }
}
