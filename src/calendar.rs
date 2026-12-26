struct Gregorian {
    year: i64,
    month: Month,
    day: u8,
}

#[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord)]
enum Month {
    Jan = 1,
    Feb = 2,
    Mar = 3,
    Apr = 4,
    May = 5,
    Jun = 6,
    Jul = 7,
    Aug = 8,
    Sep = 9,
    Oct = 10,
    Nov = 11,
    Dec = 12,
}

impl Gregorian {}

fn is_leap_year(year: i64) -> bool {
    let mut r = year % 400;
    if r == 0 {
        return true;
    }

    r %= 100;
    if r == 0 {
        return false;
    }

    r %= 4;
    if r == 0 {
        return true;
    }

    return false;
}

fn days_in_month(m: Month) -> u16 {
    use Month::*;
    match m {
        Jan => 31,
        Feb => 28,
        Mar => 31,
        Apr => 30,
        May => 31,
        Jun => 30,
        Jul => 31,
        Aug => 31,
        Sep => 30,
        Oct => 31,
        Nov => 30,
        Dec => 31,
    }
}

fn days_since_year_start(year: i64, m: Month) -> u16 {
    use Month::*;
    let mut days = match m {
        Jan => 0,
        Feb => 31,
        Mar => 59,
        Apr => 90,
        May => 120,
        Jun => 151,
        Jul => 181,
        Aug => 212,
        Sep => 243,
        Oct => 273,
        Nov => 304,
        Dec => 334,
    };

    if (m > Feb) && is_leap_year(year) {
        days += 1
    }
    days
}
