use cipher_core::{ErrorCode, ErrorDomain, Result, make_error};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CivilDate {
    pub year: i32,
    pub month: i32,
    pub day: i32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LocalTimePolicy {
    Reject,
    EarlierFold,
    LaterFold,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CalendarIdentity<'a> {
    pub timezone_name: &'a str,
    pub timezone_database_version: &'a str,
    pub calendar_version: &'a str,
    pub local_time_policy: LocalTimePolicy,
}

pub fn days_from_civil(date: CivilDate) -> Result<i64> {
    if !(1..=9999).contains(&date.year) || !(1..=12).contains(&date.month) {
        return Err(calendar_error(
            ErrorCode::OutOfRange,
            "civil date is outside supported year/month range",
        ));
    }
    const MONTH_DAYS: [i32; 12] = [31, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];
    let mut maximum = MONTH_DAYS[(date.month - 1) as usize];
    if date.month == 2 && leap_year(date.year) {
        maximum = 29;
    }
    if date.day < 1 || date.day > maximum {
        return Err(calendar_error(
            ErrorCode::OutOfRange,
            "civil day is invalid for its month",
        ));
    }
    let year = i64::from(date.year) - i64::from(date.month <= 2);
    let era = if year >= 0 { year } else { year - 399 } / 400;
    let year_of_era = year - era * 400;
    let adjusted_month = i64::from(date.month) + if date.month > 2 { -3 } else { 9 };
    let day_of_year = (153 * adjusted_month + 2) / 5 + i64::from(date.day) - 1;
    let day_of_era = year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + day_of_year;
    Ok(era * 146_097 + day_of_era - 719_468)
}

pub fn civil_from_days(mut days: i64) -> Result<CivilDate> {
    if !(-719_162..=2_932_896).contains(&days) {
        return Err(calendar_error(
            ErrorCode::OutOfRange,
            "day count is outside supported civil range",
        ));
    }
    days += 719_468;
    let era = if days >= 0 { days } else { days - 146_096 } / 146_097;
    let day_of_era = days - era * 146_097;
    let year_of_era =
        (day_of_era - day_of_era / 1460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let mut year = year_of_era + era * 400;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let month_prime = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * month_prime + 2) / 5 + 1;
    let month = month_prime + if month_prime < 10 { 3 } else { -9 };
    year += i64::from(month <= 2);
    Ok(CivilDate {
        year: year as i32,
        month: month as i32,
        day: day as i32,
    })
}

pub fn civil_to_unix_nanoseconds(
    date: CivilDate,
    hour: i32,
    minute: i32,
    second: i32,
    nanosecond: i32,
) -> Result<i64> {
    if !(0..=23).contains(&hour)
        || !(0..=59).contains(&minute)
        || !(0..=59).contains(&second)
        || !(0..1_000_000_000).contains(&nanosecond)
    {
        return Err(calendar_error(
            ErrorCode::OutOfRange,
            "UTC time-of-day component is invalid",
        ));
    }
    let days = days_from_civil(date)?;
    let value = i128::from(days) * 86_400
        + i128::from(hour) * 3600
        + i128::from(minute) * 60
        + i128::from(second);
    let nanoseconds = value * 1_000_000_000 + i128::from(nanosecond);
    i64::try_from(nanoseconds).map_err(|_| {
        calendar_error(
            ErrorCode::Overflow,
            "UTC civil timestamp exceeds signed nanosecond range",
        )
    })
}

const fn leap_year(year: i32) -> bool {
    year % 4 == 0 && (year % 100 != 0 || year % 400 == 0)
}

fn calendar_error(code: ErrorCode, message: &str) -> cipher_core::Error {
    make_error(code, ErrorDomain::Time, message, false, "")
}
