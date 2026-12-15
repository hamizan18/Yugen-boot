// Convert a validated Gregorian date and time to milliseconds on a continuous
// calendar scale. The epoch is arbitrary; only differences are used.
pub fn milliseconds(
    year: u16,
    month: u8,
    day: u8,
    hour: u8,
    minute: u8,
    second: u8,
    nanosecond: u32,
) -> u64 {
    let year = u64::from(year);
    let previous_year = year - 1;
    let leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
    let month_days = [0_u64, 31, 59, 90, 120, 151, 181, 212, 243, 273, 304, 334];
    let days = 365 * previous_year + previous_year / 4 - previous_year / 100
        + previous_year / 400
        + month_days[usize::from(month - 1)]
        + u64::from(day - 1)
        + u64::from(leap && month > 2);
    (((days * 24 + u64::from(hour)) * 60 + u64::from(minute)) * 60 + u64::from(second)) * 1000
        + u64::from(nanosecond / 1_000_000)
}

#[cfg(test)]
mod tests {
    use super::milliseconds as ms;

    #[test]
    fn calendar_rollovers_and_fractional_seconds() {
        assert_eq!(
            ms(2024, 3, 1, 0, 0, 0, 0) - ms(2024, 2, 29, 23, 59, 59, 0),
            1000
        );
        assert_eq!(
            ms(2100, 3, 1, 0, 0, 0, 0) - ms(2100, 2, 28, 23, 59, 59, 0),
            1000
        );
        assert_eq!(
            ms(2026, 1, 1, 0, 0, 0, 0) - ms(2025, 12, 31, 23, 59, 59, 0),
            1000
        );
        assert_eq!(
            ms(2026, 1, 1, 0, 0, 1, 125_000_000) - ms(2026, 1, 1, 0, 0, 0, 875_000_000),
            250
        );
    }
}
