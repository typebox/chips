//! Checks a date of the form `YYYY-MM-DD`, in the calendar. Two dates of this form are in the same
//! order as their bytes, so a caller compares them as bytes and needs no crate for dates.

/// Whether `text` is a date in the calendar: four digits for the year, from `0001` to `9999`, `-`,
/// two digits for the month, from `01` to `12`, `-`, and two digits for the day, from `01` to the
/// last day of that month. February has 29 days in a year that 4 divides, but 28 when 100 divides
/// that year and 400 does not. The rule is the same for each year.
pub fn is_date(text: &[u8]) -> bool {
    if text.len() != 10 || text[4] != b'-' || text[7] != b'-' {
        return false;
    }
    let (Some(year), Some(month), Some(day)) = (
        number(&text[0..4]),
        number(&text[5..7]),
        number(&text[8..10]),
    ) else {
        return false;
    };
    year >= 1 && (1..=12).contains(&month) && (1..=days_in_month(year, month)).contains(&day)
}

/// Whether the date `date` is past on the day `today`: it is before `today`. A date is still good on
/// its own day, so the last day of a waiver and the due date of a debt are not past on that day.
/// Both must be dates that [`is_date`] takes. The waiver and the debt both use this function, so
/// they count the last day in the same way.
pub fn is_past(date: &[u8], today: &[u8]) -> bool {
    date < today
}

/// The value of the digits in `text`, or `None` when one of the bytes is not a digit `0` to `9`.
fn number(text: &[u8]) -> Option<u32> {
    text.iter().try_fold(0, |n, b| {
        b.is_ascii_digit().then(|| n * 10 + u32::from(b - b'0'))
    })
}

/// The number of days in `month` of `year`. The month is from 1 to 12.
fn days_in_month(year: u32, month: u32) -> u32 {
    match month {
        2 if is_leap(year) => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

/// Whether `year` is a leap year: 4 divides it, except when 100 divides it and 400 does not.
fn is_leap(year: u32) -> bool {
    year.is_multiple_of(4) && (!year.is_multiple_of(100) || year.is_multiple_of(400))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_leap_year_rule_is_the_same_in_every_year() {
        for date in [
            "0001-01-01",
            "0004-02-29",
            "2027-03-01",
            "2027-03-31",
            "2000-02-29",
            "2028-02-29",
            "1600-02-29",
            "9999-12-31",
        ] {
            assert!(is_date(date.as_bytes()), "{date} is a date");
        }
    }

    #[test]
    fn a_date_that_is_not_in_the_calendar_is_no_date() {
        for date in [
            "2027-02-29",
            "1900-02-29",
            "2100-02-29",
            "2027-04-31",
            "2027-06-31",
            "2027-09-31",
            "2027-11-31",
            "2027-03-00",
            "2027-03-32",
            "2027-13-01",
            "2027-00-10",
            "0000-01-01",
            "0000-12-31",
        ] {
            assert!(!is_date(date.as_bytes()), "{date} is no date");
        }
    }

    #[test]
    fn a_date_is_past_only_after_its_own_day() {
        assert!(is_past(b"2027-03-31", b"2027-04-01"));
        assert!(!is_past(b"2027-03-31", b"2027-03-31"));
        assert!(!is_past(b"2027-03-31", b"2027-03-30"));
        // The order of the bytes is the order of the days, also across a year and a month.
        assert!(is_past(b"2026-12-31", b"2027-01-01"));
        assert!(is_past(b"2027-02-28", b"2027-03-01"));
    }

    #[test]
    fn a_date_has_the_form_with_two_digits_and_minus_signs() {
        for text in [
            "2027-3-01",
            "2027-03-1",
            "27-03-01",
            "20270301",
            "2027/03/01",
            "2027-03-01 ",
            "2027-03-01\n",
            "+027-03-01",
            "2027-+3-01",
            "2027-03-0x",
            "2027-0-301",
            "\u{FF12}027-03-01",
            "\u{0662}027-03-01",
            "",
        ] {
            assert!(!is_date(text.as_bytes()), "{text:?} is no date");
        }
    }
}
