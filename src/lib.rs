//! any-range
//! =========
//! [![crates.io version](https://img.shields.io/crates/v/any-range.svg)](https://crates.io/crates/any-range)
//! [![license: Apache 2.0](https://gitlab.com/leonhard-llc/ops/-/raw/main/license-apache-2.0.svg)](https://gitlab.com/leonhard-llc/ops/-/raw/main/any-range/LICENSE)
//! [![unsafe forbidden](https://gitlab.com/leonhard-llc/ops/-/raw/main/unsafe-forbidden.svg)](https://github.com/rust-secure-code/safety-dance/)
//! [![pipeline status](https://gitlab.com/leonhard-llc/ops/badges/main/pipeline.svg)](https://gitlab.com/leonhard-llc/ops/-/pipelines)
//!
//! `AnyRange<T>` enum can hold any `Range*<T>` type.
//!
//! # Use Cases
//! - Store any kind of range in a struct without adding a type parameter
//!
//! # Features
//! - `no_std`, depends only on `core`
//! - `forbid(unsafe_code)`
//! - 100% test coverage
//!
//! # Limitations
//! - Uses more bytes than a plain `Range<T>`.
//!   The alignment of `T` determines how many extra bytes the enum uses.
//!
//! # Alternatives
//! - [`anyrange`](https://crates.io/crates/anyrange)
//!   - Should be called `ToRange`
//!   - Doesn't support `RangeInclusive` or `RangeToInclusive`
//!   - Unmaintained
//!
//! # Example
//! ```
//! use any_range::AnyRange;
//! let r = AnyRange::from(3..5);
//! assert!(r.contains(&3));
//! assert_eq!("de", &"abcdefg"[r.bounds()]);
//! ```
//!
//! # Cargo Geiger Safety Report
//! # Changelog
//! - v0.1.4 - Add `bounds` method for slicing
//! - v0.1.3 - Implement `Hash`, `PartialOrd`, `Ord`
//! - v0.1.2 - Increase test coverage
//! - v0.1.1 - Update docs
//! - v0.1.0 - Initial version
#![forbid(unsafe_code)]

use core::fmt::Debug;
use core::ops::{Bound, Range, RangeFrom, RangeFull, RangeInclusive, RangeTo, RangeToInclusive};
use std::cmp::Ordering;
use std::ops::RangeBounds;

/// An enum that can hold any Range* type.
///
/// # Example
/// ```
/// use any_range::AnyRange;
/// let r = AnyRange::from(3..5);
/// assert!(r.contains(&3));
/// assert_eq!("de", &"abcdefg"[r.bounds()]);
/// ```
#[derive(Clone, PartialEq, Eq, Hash)]
pub enum AnyRange<T> {
    Range(Range<T>),
    RangeFrom(RangeFrom<T>),
    RangeFull(RangeFull),
    RangeInclusive(RangeInclusive<T>),
    RangeTo(RangeTo<T>),
    RangeToInclusive(RangeToInclusive<T>),
    Custom(Bound<T>, Bound<T>),
}

impl<T: Clone + PartialOrd + PartialEq> AnyRange<T> {
    /// Returns the bounds, useful for slicing.
    /// # Example
    /// ```
    /// use any_range::AnyRange;
    /// let r = AnyRange::from(1..3usize);
    /// assert_eq!("bc", &"abcd"[r.bounds()]);
    /// ```
    #[must_use]
    pub fn bounds(&self) -> (Bound<T>, Bound<T>) {
        (self.start_bound().cloned(), self.end_bound().cloned())
    }
}

impl<T: PartialOrd + PartialEq> AnyRange<T> {
    /// Returns true if item is contained in the range.
    pub fn contains(&self, value: &T) -> bool {
        RangeBounds::contains(self, value)
    }
}

impl<T> AnyRange<T> {
    /// Returns the start value as a Bound.
    pub fn start_bound(&self) -> Bound<&T> {
        RangeBounds::start_bound(self)
    }
    /// Returns the end value as a Bound.
    pub fn end_bound(&self) -> Bound<&T> {
        RangeBounds::end_bound(self)
    }
    /// Take bounds out of range
    pub fn take_bounds(self) -> (Bound<T>, Bound<T>) {
        match self {
            Self::Range(range) => (Bound::Included(range.start), Bound::Excluded(range.end)),
            Self::RangeFrom(range) => (Bound::Included(range.start), Bound::Unbounded),
            Self::RangeFull(_) => (Bound::Unbounded, Bound::Unbounded),
            Self::RangeInclusive(range) => {
                let (start, end) = range.into_inner();
                (Bound::Included(start), Bound::Included(end))
            }
            Self::RangeTo(range) => (Bound::Unbounded, Bound::Excluded(range.end)),
            Self::RangeToInclusive(range) => (Bound::Unbounded, Bound::Included(range.end)),
            Self::Custom(start, end) => (start, end),
        }
    }
    /// Map inner value(s) to another value
    pub fn map<U, F: Fn(T) -> U>(self, map_fn: F) -> AnyRange<U> {
        match self {
            Self::Range(range) => AnyRange::Range(Range {
                start: map_fn(range.start),
                end: map_fn(range.end),
            }),
            Self::RangeFrom(range_from) => AnyRange::RangeFrom(RangeFrom {
                start: map_fn(range_from.start),
            }),
            Self::RangeFull(range_full) => AnyRange::RangeFull(range_full),
            Self::RangeInclusive(range_inclusive) => {
                let (start, end) = range_inclusive.into_inner();
                AnyRange::RangeInclusive(RangeInclusive::new(map_fn(start), map_fn(end)))
            }
            Self::RangeTo(range_to) => AnyRange::RangeTo(RangeTo {
                end: map_fn(range_to.end),
            }),
            Self::RangeToInclusive(range_to_inclusive) => {
                AnyRange::RangeToInclusive(RangeToInclusive {
                    end: map_fn(range_to_inclusive.end),
                })
            }
            Self::Custom(bound_start, bound_end) => AnyRange::Custom(
                match bound_start {
                    Bound::Included(x) => Bound::Included(map_fn(x)),
                    Bound::Excluded(x) => Bound::Excluded(map_fn(x)),
                    Bound::Unbounded => Bound::Unbounded,
                },
                match bound_end {
                    Bound::Included(x) => Bound::Included(map_fn(x)),
                    Bound::Excluded(x) => Bound::Excluded(map_fn(x)),
                    Bound::Unbounded => Bound::Unbounded,
                },
            ),
        }
    }
    /// Map references to inner value(s) to another value
    pub fn map_ref<U, F: Fn(&T) -> U>(&self, map_fn: F) -> AnyRange<U> {
        match self {
            Self::Range(range) => AnyRange::Range(Range {
                start: map_fn(&range.start),
                end: map_fn(&range.end),
            }),
            Self::RangeFrom(range_from) => AnyRange::RangeFrom(RangeFrom {
                start: map_fn(&range_from.start),
            }),
            Self::RangeFull(range_full) => AnyRange::RangeFull(*range_full),
            Self::RangeInclusive(range_inclusive) => AnyRange::RangeInclusive(RangeInclusive::new(
                map_fn(range_inclusive.start()),
                map_fn(range_inclusive.end()),
            )),
            Self::RangeTo(range_to) => AnyRange::RangeTo(RangeTo {
                end: map_fn(&range_to.end),
            }),
            Self::RangeToInclusive(range_to_inclusive) => {
                AnyRange::RangeToInclusive(RangeToInclusive {
                    end: map_fn(&range_to_inclusive.end),
                })
            }
            Self::Custom(bound_start, bound_end) => AnyRange::Custom(
                match bound_start {
                    Bound::Included(x) => Bound::Included(map_fn(&x)),
                    Bound::Excluded(x) => Bound::Excluded(map_fn(&x)),
                    Bound::Unbounded => Bound::Unbounded,
                },
                match bound_end {
                    Bound::Included(x) => Bound::Included(map_fn(&x)),
                    Bound::Excluded(x) => Bound::Excluded(map_fn(&x)),
                    Bound::Unbounded => Bound::Unbounded,
                },
            ),
        }
    }

    fn order(&self) -> u8 {
        match self {
            Self::Range(_) => 0,
            Self::RangeFrom(_) => 1,
            Self::RangeFull(_) => 2,
            Self::RangeInclusive(_) => 3,
            Self::RangeTo(_) => 4,
            Self::RangeToInclusive(_) => 5,
            Self::Custom(..) => 6,
        }
    }
}
impl<T> RangeBounds<T> for AnyRange<T> {
    fn start_bound(&self) -> Bound<&T> {
        match self {
            Self::Range(r) => r.start_bound(),
            Self::RangeFrom(r) => r.start_bound(),
            Self::RangeFull(r) => r.start_bound(),
            Self::RangeInclusive(r) => r.start_bound(),
            Self::RangeTo(r) => r.start_bound(),
            Self::RangeToInclusive(r) => r.start_bound(),
            Self::Custom(start, ..) => start.as_ref(),
        }
    }
    fn end_bound(&self) -> Bound<&T> {
        match self {
            Self::Range(r) => r.end_bound(),
            Self::RangeFrom(r) => r.end_bound(),
            Self::RangeFull(r) => r.end_bound(),
            Self::RangeInclusive(r) => r.end_bound(),
            Self::RangeTo(r) => r.end_bound(),
            Self::RangeToInclusive(r) => r.end_bound(),
            Self::Custom(.., end) => end.as_ref(),
        }
    }
}
impl<T> From<Range<T>> for AnyRange<T> {
    fn from(r: Range<T>) -> Self {
        Self::Range(r)
    }
}
impl<T> From<RangeFrom<T>> for AnyRange<T> {
    fn from(r: RangeFrom<T>) -> Self {
        Self::RangeFrom(r)
    }
}
impl<T> From<RangeFull> for AnyRange<T> {
    fn from(r: RangeFull) -> Self {
        Self::RangeFull(r)
    }
}
impl<T> From<RangeInclusive<T>> for AnyRange<T> {
    fn from(r: RangeInclusive<T>) -> Self {
        Self::RangeInclusive(r)
    }
}
impl<T> From<RangeTo<T>> for AnyRange<T> {
    fn from(r: RangeTo<T>) -> Self {
        Self::RangeTo(r)
    }
}
impl<T> From<RangeToInclusive<T>> for AnyRange<T> {
    fn from(r: RangeToInclusive<T>) -> Self {
        Self::RangeToInclusive(r)
    }
}
impl<T: Debug> Debug for AnyRange<T> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> Result<(), core::fmt::Error> {
        match self {
            AnyRange::Range(r) => write!(f, "AnyRange({r:?})"),
            AnyRange::RangeFrom(r) => write!(f, "AnyRange({r:?})"),
            AnyRange::RangeFull(r) => write!(f, "AnyRange({r:?})"),
            AnyRange::RangeInclusive(r) => write!(f, "AnyRange({r:?})"),
            AnyRange::RangeTo(r) => write!(f, "AnyRange({r:?})"),
            AnyRange::RangeToInclusive(r) => write!(f, "AnyRange({r:?})"),
            AnyRange::Custom(start_bound, end_bound) => {
                write!(f, "AnyRange({start_bound:?}..{end_bound:?})")
            }
        }
    }
}
impl<T: PartialOrd> PartialOrd for AnyRange<T> {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        match (self, other) {
            (AnyRange::Range(a), AnyRange::Range(b)) if a.start == b.start => {
                a.end.partial_cmp(&b.end)
            }
            (AnyRange::Range(a), AnyRange::Range(b)) => a.start.partial_cmp(&b.start),
            (AnyRange::RangeFrom(a), AnyRange::RangeFrom(b)) => a.start.partial_cmp(&b.start),
            (AnyRange::RangeFull(_), AnyRange::RangeFull(_)) => Some(Ordering::Equal),
            (AnyRange::RangeInclusive(a), AnyRange::RangeInclusive(b))
                if a.start() == b.start() =>
            {
                a.end().partial_cmp(b.end())
            }
            (AnyRange::RangeInclusive(a), AnyRange::RangeInclusive(b)) => {
                a.start().partial_cmp(b.start())
            }
            (AnyRange::RangeTo(a), AnyRange::RangeTo(b)) => a.end.partial_cmp(&b.end),
            (AnyRange::RangeToInclusive(a), AnyRange::RangeToInclusive(b)) => {
                a.end.partial_cmp(&b.end)
            }
            (a, b) => a.order().partial_cmp(&b.order()),
        }
    }
}
impl<T: PartialOrd + Eq + Debug> Ord for AnyRange<T> {
    fn cmp(&self, other: &Self) -> Ordering {
        PartialOrd::partial_cmp(self, other).unwrap()
    }
}
