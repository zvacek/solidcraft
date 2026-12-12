//! A drawing's second length unit (dual dimensioning): each length a dimension reads is written
//! again in this unit, in square brackets after the drawing's own: `34.055 [865.000 mm]`.
//!
//! Off unless a drawing chooses it, so a drawing without it reads as it always did. The second
//! value is worked out from the unrounded measurement, never from the rounded first one (#9418). An
//! angle has no second unit. A dimension with a tolerance or a fit code keeps its single unit for
//! now: converting the tolerance is a follow-up, and a second value between the nominal and its
//! tolerance would read as part of it.

use serde::{Deserialize, Serialize};

use super::is_length_unit;
use crate::display_units::{dimension_unit_mark, unit_scale};
use crate::expr;

/// The most decimal places the second value is written with, as a dimension's own
/// ([`super::dimension::MAX_DECIMALS`]).
pub const MAX_DECIMALS: u8 = super::dimension::MAX_DECIMALS;

/// The drawing's second length unit, and how its values are written.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AlternateLength {
    /// A length unit such as `mm` or `in`.
    pub unit: String,
    /// Decimal places of the second value; none: the dimension's own number of places.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub decimals: Option<u8>,
    /// Whether the second value names its unit (`[865.000 mm]`, the default) or is bare
    /// (`[865.000]`), as a drawing does that says once, in a note, what its brackets hold.
    #[serde(default = "shown", skip_serializing_if = "is_shown")]
    pub show_unit: bool,
}

fn shown() -> bool {
    true
}

fn is_shown(show: &bool) -> bool {
    *show
}

impl AlternateLength {
    /// `Err` with the reason for a unit that isn't a length unit or too many decimal places.
    pub fn validate(&self) -> Result<(), String> {
        if !is_length_unit(&self.unit) {
            return Err("the drawing's second length unit is not a length unit (such as `mm` or `in`)".into());
        }
        if self.decimals.is_some_and(|d| d > MAX_DECIMALS) {
            return Err(format!("the drawing's second length unit has at most {MAX_DECIMALS} decimal places"));
        }
        Ok(())
    }

    /// `mm` (a length in model millimetres) in this unit, in brackets, with these decimals or else
    /// `decimals` (the dimension's own): ` [865.000 mm]`, with its leading space. Empty for a length
    /// that isn't finite or a unit that isn't valid, so the dimension still reads its first value.
    pub fn bracketed(&self, mm: f64, decimals: u8) -> String {
        if !mm.is_finite() || self.validate().is_err() {
            return String::new();
        }
        let places = usize::from(self.decimals.unwrap_or(decimals).min(MAX_DECIMALS));
        let value = mm * unit_scale(&self.unit).0;
        // Never `-0.000`: a length that rounds to nothing is 0.
        let mut number = format!("{value:.places$}");
        if number.starts_with('-') && number[1..].chars().all(|c| c == '0' || c == '.') {
            number.remove(0);
        }
        let mark = if self.show_unit { dimension_unit_mark(expr::Kind::Length, &self.unit, &self.unit, true).ok().flatten() } else { None };
        match mark {
            Some(mark) => format!(" [{number} {mark}]"),
            None => format!(" [{number}]"),
        }
    }
}

/// Four bytes that are the same for the same setting and differ between settings that write
/// differently, `[u8::MAX; 4]` for none: what a cache of drawn dimensions keys on, small enough to
/// add no size to what carries it.
pub fn key(alternate: Option<&AlternateLength>) -> [u8; 4] {
    let Some(a) = alternate else { return [u8::MAX; 4] };
    let canonical = expr::canonical_unit(a.unit.trim());
    let unit = expr::UNITS.iter().position(|(name, ..)| *name == canonical).and_then(|i| u8::try_from(i).ok()).unwrap_or(u8::MAX - 1);
    [unit, a.decimals.unwrap_or(u8::MAX), u8::from(a.show_unit), 0]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mm(decimals: Option<u8>) -> AlternateLength {
        AlternateLength { unit: "mm".into(), decimals, show_unit: true }
    }

    #[test]
    fn a_length_reads_again_in_brackets_in_the_second_unit() {
        // 34.055 in is 864.997 mm: the shop sheet's [865.000] is the bare form at 3 places of 865 mm.
        assert_eq!(mm(None).bracketed(34.055 * 25.4, 3), " [864.997 mm]");
        assert_eq!(mm(Some(1)).bracketed(34.055 * 25.4, 3), " [865.0 mm]");
        let bare = AlternateLength { show_unit: false, ..mm(Some(3)) };
        assert_eq!(bare.bracketed(865.0, 3), " [865.000]");
        let inches = AlternateLength { unit: "in".into(), decimals: Some(3), show_unit: true };
        assert_eq!(inches.bracketed(25.4, 1), " [1.000 in]");
    }

    #[test]
    fn the_second_value_comes_from_the_unrounded_length() {
        // 12.7 mm at 0 places reads 13 in mm; in inches it is 0.500, not 13 mm's 0.512.
        let inches = AlternateLength { unit: "in".into(), decimals: Some(3), show_unit: true };
        assert_eq!(inches.bracketed(12.7, 0), " [0.500 in]");
    }

    #[test]
    fn a_length_that_rounds_to_nothing_has_no_minus_sign() {
        assert_eq!(mm(Some(2)).bracketed(-0.001, 2), " [0.00 mm]");
    }

    #[test]
    fn hostile_settings_never_panic_and_write_nothing() {
        for unit in ["", " mm", "deg", "kg", "nonsense", "\u{0}"] {
            let a = AlternateLength { unit: unit.into(), decimals: None, show_unit: true };
            assert!(a.validate().is_err(), "{unit:?}");
            assert_eq!(a.bracketed(10.0, 2), "");
        }
        assert!(mm(Some(MAX_DECIMALS + 1)).validate().is_err());
        assert_eq!(mm(Some(u8::MAX)).bracketed(10.0, 2), "");
        for v in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            assert_eq!(mm(None).bracketed(v, 2), "");
        }
        assert!(mm(None).bracketed(1e300, 6).len() > 3);
    }

    #[test]
    fn its_key_tells_settings_apart() {
        let inches = AlternateLength { unit: "in".into(), decimals: Some(3), show_unit: true };
        let keys = [
            key(None),
            key(Some(&mm(None))),
            key(Some(&mm(Some(3)))),
            key(Some(&AlternateLength { show_unit: false, ..mm(Some(3)) })),
            key(Some(&inches)),
        ];
        for (i, a) in keys.iter().enumerate() {
            for b in keys.iter().skip(i + 1) {
                assert_ne!(a, b);
            }
        }
        assert_eq!(key(Some(&mm(Some(3)))), key(Some(&mm(Some(3)))));
    }

    #[test]
    fn it_saves_only_what_isnt_the_default() {
        assert_eq!(serde_json::to_value(mm(None)).ok(), Some(serde_json::json!({"unit": "mm"})));
        let read: AlternateLength = serde_json::from_value(serde_json::json!({"unit": "mm"})).unwrap();
        assert_eq!(read, mm(None));
        let bare = AlternateLength { show_unit: false, ..mm(Some(3)) };
        let saved = serde_json::to_value(&bare).unwrap();
        assert_eq!(saved, serde_json::json!({"unit": "mm", "decimals": 3, "show_unit": false}));
        assert!(serde_json::from_value::<AlternateLength>(serde_json::json!({"unit": "mm", "colour": 1})).is_err());
    }
}
