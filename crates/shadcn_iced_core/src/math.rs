//! Arithmetic behind the components, total over its inputs.
//!
//! Every function here is defined for every input: none panics, overflows
//! or gives a value out of its documented range. They depend on nothing
//! but `core`, which lets [Kani](https://model-checking.github.io/kani/)
//! prove those properties for every input (`crates/verify`), on top of the
//! property tests.
//!
//! - [`clamp`] takes the bounds `f32::clamp` panics on: out of order or
//!   `NaN`, as `limits(max, min)` or a value computed by an application
//!   easily gives.
//! - [`days_from_civil`] and [`civil_from_days`] convert the dates of the
//!   proleptic Gregorian calendar, of every `i32` year, to days since
//!   1970-01-01 and back.
//! - [`pages`] lists the pages of a pagination.
//! - [`thumb`] and [`scroll_by`] place the thumb of a scrollbar, and
//!   scroll for its moves.
//! - [`settle`] picks the item a drag of a carousel settles on.

/// Clamps `value` between `a` and `b`, which are swapped when out of order.
/// A `NaN` bound is no bound, and a `NaN` value gives the lower bound (or
/// the upper one if the lower one is `NaN` too).
pub fn clamp(value: f32, a: f32, b: f32) -> f32 {
    let (low, high) = if a > b { (b, a) } else { (a, b) };

    if value.is_nan() {
        return if low.is_nan() { high } else { low };
    }

    // `f32::max` and `f32::min` ignore a `NaN` operand.
    value.max(low).min(high)
}

/// Whether `year` is a leap year of the proleptic Gregorian calendar.
pub const fn is_leap_year(year: i32) -> bool {
    (year % 4 == 0 && year % 100 != 0) || year % 400 == 0
}

/// The number of days of `month` (from 1 to 12) in `year`, or 0 for a month
/// out of that range.
pub const fn days_in_month(year: i32, month: u32) -> u32 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if is_leap_year(year) => 29,
        2 => 28,
        _ => 0,
    }
}

/// The number of days from 1970-01-01 to a date (Howard Hinnant's
/// `days_from_civil`), negative before it.
///
/// For a month out of `1..=12` or a day out of the month, it gives the
/// value of the formula, without panicking: the day of an invalid date is
/// unspecified but finite.
pub const fn days_from_civil(year: i32, month: u32, day: u32) -> i64 {
    // The years start in March, so that February ends them.
    let y = year as i64 - if month <= 2 { 1 } else { 0 };
    let era = y.div_euclid(400);
    let yoe = (y - era * 400) as u32;

    era * ERA + start_of_year(yoe) as i64 + day_of_year(month, day) - EPOCH
}

/// The first day that [`civil_from_days`] gives: January 1st of `i32::MIN`.
pub const MIN_DAYS: i64 = days_from_civil(i32::MIN, 1, 1);

/// The last day that [`civil_from_days`] gives: December 31st of
/// `i32::MAX`.
pub const MAX_DAYS: i64 = days_from_civil(i32::MAX, 12, 31);

/// The date (`year`, `month`, `day`) `days` days after 1970-01-01 (Howard
/// Hinnant's `civil_from_days`). The days out of the years of an `i32`
/// give the first or the last of its dates: the date is always valid.
pub fn civil_from_days(days: i64) -> (i32, u32, u32) {
    let z = days.clamp(MIN_DAYS, MAX_DAYS) + EPOCH;
    let era = z.div_euclid(ERA);
    let (yoe, doy) = year_of_era((z - era * ERA) as u32);
    let (month, day) = month_of_year(doy);
    let year = (era * 400 + yoe as i64 + if month <= 2 { 1 } else { 0 }) as i32;

    (year, month, day)
}

/// The days of an era: 400 years of the Gregorian calendar, which repeats
/// after them.
const ERA: i64 = 146_097;

/// The day of 1970-01-01 from 0000-03-01, the first day of an era.
const EPOCH: i64 = 719_468;

/// The day of an era (from 0 to 146 096) of the first day of its year
/// `yoe` (from 0 to 399), the years starting in March.
const fn start_of_year(yoe: u32) -> u32 {
    yoe * 365 + yoe / 4 - yoe / 100
}

/// The year of the era (from 0 to 399) of the day of an era `doe` (from 0
/// to 146 096), and the day of that year (from 0 to 365).
const fn year_of_era(doe: u32) -> (u32, u32) {
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;

    (yoe, doe - start_of_year(yoe))
}

/// The day of the year (from 0, the years starting in March) of a day of a
/// month, from the formula for any `month` and `day`.
const fn day_of_year(month: u32, day: u32) -> i64 {
    let month = month as i64;

    (153 * (month + if month > 2 { -3 } else { 9 }) + 2) / 5 + day as i64 - 1
}

/// The month (from 1 to 12) and the day of the month of the day of the
/// year `doy` (from 0 to 365, the years starting in March).
const fn month_of_year(doy: u32) -> (u32, u32) {
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };

    (month, day)
}

/// The day of the week of the day `days` days after 1970-01-01 (a
/// Thursday), from 0 (Sunday) to 6 (Saturday).
pub const fn weekday(days: i64) -> u32 {
    // `days + 4`, without overflowing.
    ((days % 7 + 7 + 4) % 7) as u32
}

/// The day (since 1970-01-01) of the cell `index` of the grid of a month,
/// from 0, a week per 7 cells, starting on the Sunday on or before the
/// first day of the month (`year`, `month`, from 1 to 12): `None` before
/// the first date of an `i32` year or after the last one, where
/// [`civil_from_days`] would repeat them.
pub fn month_grid_day(year: i32, month: u32, index: i64) -> Option<i64> {
    grid_day(days_from_civil(year, month, 1), index)
}

/// The day of the cell `index` of a grid of weeks showing the day `first`
/// (see [`month_grid_day`]), from the Sunday on or before it: `None` out of
/// the days of the `i32` years.
fn grid_day(first: i64, index: i64) -> Option<i64> {
    let day = first
        .checked_sub(i64::from(weekday(first)))?
        .checked_add(index)?;

    (MIN_DAYS..=MAX_DAYS).contains(&day).then_some(day)
}

/// The month (`year`, `month`) `months` months after `month` of `year`
/// (possibly negative), from 1 to 12. A month out of `1..=12` counts from
/// January: 0 is the December before, 13 the January after. Past the years
/// of an `i32`, it stays on the first or the last month.
pub fn add_months(year: i32, month: u32, months: i64) -> (i32, u32) {
    const FIRST: i64 = i32::MIN as i64 * 12;
    const LAST: i64 = i32::MAX as i64 * 12 + 11;

    let index = (i64::from(year) * 12 + i64::from(month) - 1)
        .saturating_add(months)
        .clamp(FIRST, LAST);

    (index.div_euclid(12) as i32, index.rem_euclid(12) as u32 + 1)
}

/// The pages of a pagination to show, with `None` standing for an
/// ellipsis: the first and the last pages, and the `siblings` pages on each
/// side of `current` (clamped to the pages), an ellipsis standing for the
/// pages between them, or the page itself when it is the only one.
///
/// The pages count from 1 to `total`, and none is shown for no page.
pub fn pages(current: usize, total: usize, siblings: usize) -> Vec<Option<usize>> {
    let Some((start, end)) = window(current, total, siblings) else {
        return Vec::new();
    };

    let mut pages = Vec::new();

    if start > 1 {
        pages.push(Some(1));
        pages.extend(gap(1, start));
    }

    pages.extend((start..=end).map(Some));

    if end < total {
        pages.extend(gap(end, total));
        pages.push(Some(total));
    }

    pages
}

/// The first and last pages around `current` (clamped to the pages) that
/// [`pages`] shows, `siblings` on each side, or `None` without pages.
pub fn window(current: usize, total: usize, siblings: usize) -> Option<(usize, usize)> {
    if total == 0 {
        return None;
    }

    let current = current.clamp(1, total);
    let start = current.saturating_sub(siblings).max(1);
    let end = current.saturating_add(siblings).min(total);

    Some((start, end))
}

/// What stands between the pages `from` and `to` (`from < to`): nothing
/// when they follow each other, the page between them when there is one,
/// else an ellipsis (`Some(None)`).
pub const fn gap(from: usize, to: usize) -> Option<Option<usize>> {
    match to.saturating_sub(from) {
        0 | 1 => None,
        2 => Some(Some(from + 1)),
        _ => Some(None),
    }
}

/// The thumb of a scrollbar, along its track (Base UI's `ScrollArea`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Thumb {
    /// The length of the thumb, at least the smallest one.
    pub size: f32,
    /// The position of the thumb from the start of the track, padding
    /// included.
    pub offset: f32,
    /// How far the thumb moves for the pointer: Base UI measures the thumb
    /// and the track with `offsetHeight`, which rounds them to whole
    /// pixels. Not positive when the thumb cannot move.
    pub travel: f32,
    /// How far the content scrolls (0 when it fits).
    pub range: f32,
}

/// The thumb of a track of `length` with `padding` on both ends, for a
/// `viewport` over a `content` scrolled by `scroll`. It is `min` long at
/// least, and its offset stays within the track (a `NaN` scroll is 0).
pub fn thumb(
    length: f32,
    viewport: f32,
    content: f32,
    scroll: f32,
    padding: f32,
    min: f32,
) -> Thumb {
    let inner = (length - padding * 2.0).max(0.0);
    let ratio = if content > 0.0 {
        clamp(viewport / content, 0.0, 1.0)
    } else {
        1.0
    };
    // `f32::max` ignores a `NaN` operand.
    let size = (inner * ratio).max(min);
    let range = (content - viewport).max(0.0);
    let room = (length - size - padding * 2.0).max(0.0);

    Thumb {
        size,
        offset: padding + along(scroll, range, room),
        travel: length.round() - size.round() - padding * 2.0,
        range,
    }
}

/// How far along `room` a `scroll` out of `range` is: from 0 to `room`
/// (0 for a `NaN` scroll or no range). An infinite (or `NaN`) range or
/// room is the largest (or none).
pub fn along(scroll: f32, range: f32, room: f32) -> f32 {
    let range = clamp(range, 0.0, f32::MAX);
    let room = clamp(room, 0.0, f32::MAX);

    if range == 0.0 {
        return 0.0;
    }

    // From 0 to 1, rounded down at most: never past the room.
    clamp(scroll, 0.0, range) / range * room
}

/// The scroll, from 0 to `range`, for a thumb moved by `delta` pixels from
/// where it shows `scroll`, `travel` pixels standing for the whole range.
/// A thumb that cannot move (`travel` not positive) keeps the scroll, as
/// does a move that is not finite.
pub fn scroll_by(scroll: f32, delta: f32, travel: f32, range: f32) -> f32 {
    // A `NaN` range or travel is none, an infinite one the largest.
    let range = clamp(range, 0.0, f32::MAX);
    let travel = clamp(travel, 0.0, f32::MAX);
    let scroll = clamp(scroll, 0.0, range);

    if travel == 0.0 || !delta.is_finite() {
        return scroll;
    }

    // A move of the whole travel, or more, scrolls the whole range.
    let moved = clamp(delta / travel, -1.0, 1.0);

    clamp(scroll + moved * range, 0.0, range)
}

/// The item a drag released at `offset` settles on, out of the items up to
/// `last` that start at `starts` (along the track, from the first one): the
/// one starting the nearest, or the next one towards the drag (`moved` from
/// the item `from`) when the drag covers a part (`swipe`, out of 1) of the
/// space to it, like the snaps of Embla. The items can be of any size (the
/// items of a vertical carousel are as tall as their content). Without
/// items, it is 0.
pub fn settle(
    starts: &[f32],
    from: usize,
    last: usize,
    offset: f32,
    moved: f32,
    swipe: f32,
) -> usize {
    let last = last.min(starts.len().saturating_sub(1));
    let from = from.min(last);
    let start = |index: usize| starts.get(index).copied().unwrap_or_default();
    // Between equal infinities too (where the difference is `NaN`).
    let between = |a: f32, b: f32| if a == b { 0.0 } else { (a - b).abs() };
    let distance = |index: usize| between(start(index), offset);

    // The first of the nearest ones, `from` among them (`NaN` distances
    // are the farthest).
    let mut nearest = from;
    for index in 0..=last {
        if distance(index) < distance(nearest)
            || (distance(nearest).is_nan() && !distance(index).is_nan())
        {
            nearest = index;
        }
    }

    if nearest != from {
        return nearest;
    }

    let to = if moved > 0.0 {
        (from + 1).min(last)
    } else if moved < 0.0 {
        from.saturating_sub(1)
    } else {
        from
    };
    let item = between(start(to), start(from)).max(1.0);
    let swipe = clamp(swipe, 0.0, 1.0);

    if to != from && (swipe == 0.0 || moved.abs() >= item * swipe) {
        to
    } else {
        from
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    #[test]
    fn a_drag_settles_on_the_nearest_item_of_its_own_height() {
        // A vertical track of items of 400, 50, 50 and 50px.
        let starts = [0.0, 400.0, 450.0, 500.0];
        let settle = |from, last, offset, moved| settle(&starts, from, last, offset, moved, 0.2);

        // From the second item, dragged by 120px: past the third one.
        assert_eq!(settle(1, 3, 520.0, 120.0), 3);
        // By 40px: most of the way to the third one.
        assert_eq!(settle(1, 3, 440.0, 40.0), 2);
        // By 5px: not enough of a swipe.
        assert_eq!(settle(1, 3, 405.0, 5.0), 1);
        // Back by 100px: a part of the first item is enough.
        assert_eq!(settle(1, 3, 300.0, -100.0), 0);
        // Back by 50px: not enough of the first item.
        assert_eq!(settle(1, 3, 350.0, -50.0), 1);
        // Not past the last item that can be shown.
        assert_eq!(settle(1, 2, 520.0, 120.0), 2);
        // Halfway, the first of the two.
        assert_eq!(settle(3, 3, 425.0, -75.0), 1);
        assert_eq!(super::settle(&[], 3, 5, 10.0, 10.0, 0.2), 0);
        // An item that starts nowhere is the farthest.
        assert_eq!(
            super::settle(&[0.0, f32::NAN, 20.0], 1, 2, 18.0, 0.0, 0.2),
            2
        );
        // Any drag is a swipe, but no drag.
        assert_eq!(super::settle(&starts, 1, 3, 400.0, 0.0, 0.0), 1);
        assert_eq!(super::settle(&starts, 1, 3, 401.0, 1.0, 0.0), 2);
        assert_eq!(super::settle(&starts, 1, 3, 399.0, -1.0, f32::NAN), 0);
        assert_eq!(
            super::settle(&[0.0, 10.0], 0, 1, f32::NAN, f32::NAN, 0.2),
            0
        );
    }

    #[test]
    fn thumb_known_values() {
        // A track of 200px over a content 4 times as tall, scrolled halfway.
        let thumb = thumb(200.0, 100.0, 400.0, 150.0, 1.0, 16.0);
        assert_eq!(thumb.size, 49.5);
        assert_eq!(thumb.range, 300.0);
        assert_eq!(thumb.offset, 1.0 + 0.5 * (200.0 - 49.5 - 2.0));
        assert_eq!(thumb.travel, 200.0 - 50.0 - 2.0);

        // At the ends, and with a `NaN` scroll.
        assert_eq!(
            super::thumb(200.0, 100.0, 400.0, -5.0, 1.0, 16.0).offset,
            1.0
        );
        assert_eq!(
            super::thumb(200.0, 100.0, 400.0, 900.0, 1.0, 16.0).offset,
            1.0 + 148.5
        );
        assert_eq!(
            super::thumb(200.0, 100.0, 400.0, f32::NAN, 1.0, 16.0).offset,
            1.0
        );

        // The smallest thumb, and one too long for its track.
        let small = super::thumb(200.0, 1.0, 10_000.0, 0.0, 1.0, 16.0);
        assert_eq!(small.size, 16.0);
        assert_eq!(small.travel, 182.0);
        let short = super::thumb(10.0, 1.0, 10_000.0, 5_000.0, 1.0, 16.0);
        assert_eq!(short.size, 16.0);
        assert_eq!(short.offset, 1.0);
        assert!(short.travel <= 0.0);

        // A content that fits, or none.
        let fits = super::thumb(200.0, 100.0, 50.0, 10.0, 2.0, 16.0);
        assert_eq!((fits.size, fits.range, fits.offset), (196.0, 0.0, 2.0));
        let empty = super::thumb(200.0, 100.0, 0.0, 10.0, 2.0, 16.0);
        assert_eq!((empty.size, empty.range), (196.0, 0.0));
        let nothing = super::thumb(200.0, 0.0, 0.0, 10.0, 2.0, 16.0);
        assert_eq!((nothing.size, nothing.range), (196.0, 0.0));
        assert_eq!(super::thumb(1.0, 100.0, 400.0, 0.0, 2.0, 0.0).size, 0.0);
    }

    #[test]
    fn scroll_by_known_values() {
        assert_eq!(scroll_by(100.0, 10.0, 50.0, 300.0), 160.0);
        assert_eq!(scroll_by(100.0, -10.0, 50.0, 300.0), 40.0);
        assert_eq!(scroll_by(100.0, 1_000.0, 50.0, 300.0), 300.0);
        assert_eq!(scroll_by(100.0, -1_000.0, 50.0, 300.0), 0.0);
        // A thumb that cannot move keeps the scroll, within the range.
        assert_eq!(scroll_by(100.0, 10.0, 0.0, 300.0), 100.0);
        assert_eq!(scroll_by(100.0, 10.0, -2.0, 300.0), 100.0);
        assert_eq!(scroll_by(500.0, 10.0, f32::NAN, 300.0), 300.0);
        assert_eq!(scroll_by(100.0, 10.0, 50.0, -1.0), 0.0);
        assert_eq!(scroll_by(100.0, 0.0, 0.0, 300.0), 100.0);
        assert_eq!(scroll_by(100.0, f32::INFINITY, 50.0, 300.0), 100.0);
        assert_eq!(scroll_by(100.0, 1e30, f32::INFINITY, 300.0), 100.0);
        assert_eq!(scroll_by(100.0, 10.0, 50.0, f32::NAN), 0.0);
    }

    #[test]
    fn along_known_values() {
        assert_eq!(along(5.0, 10.0, 100.0), 50.0);
        assert_eq!(along(-5.0, 10.0, 100.0), 0.0);
        assert_eq!(along(50.0, 10.0, 100.0), 100.0);
        assert_eq!(along(f32::NAN, 10.0, 100.0), 0.0);
        assert_eq!(along(5.0, 0.0, 100.0), 0.0);
        assert_eq!(along(5.0, -10.0, 100.0), 0.0);
        assert_eq!(along(5.0, f32::NAN, 100.0), 0.0);
        assert_eq!(along(5.0, 10.0, -100.0), 0.0);
        assert_eq!(along(5.0, 10.0, f32::INFINITY), f32::MAX / 2.0);
        assert_eq!(along(f32::INFINITY, f32::INFINITY, 100.0), 100.0);
    }

    #[test]
    fn clamp_known_values() {
        assert_eq!(clamp(0.5, 0.0, 1.0), 0.5);
        assert_eq!(clamp(-1.0, 0.0, 1.0), 0.0);
        assert_eq!(clamp(2.0, 0.0, 1.0), 1.0);
        assert_eq!(clamp(2.0, 1.0, 0.0), 1.0);
        assert_eq!(clamp(-2.0, 1.0, 0.0), 0.0);
        assert_eq!(clamp(f32::NAN, 0.2, 0.8), 0.2);
        assert_eq!(clamp(f32::NAN, f32::NAN, 0.8), 0.8);
        assert_eq!(clamp(0.9, f32::NAN, 0.8), 0.8);
        assert_eq!(clamp(0.7, f32::NAN, 0.8), 0.7);
        assert_eq!(clamp(-5.0, 0.1, f32::NAN), 0.1);
        assert_eq!(clamp(5.0, 0.1, f32::NAN), 5.0);
        assert!(clamp(f32::NAN, f32::NAN, f32::NAN).is_nan());
    }

    #[test]
    fn civil_known_values() {
        assert_eq!(days_from_civil(1970, 1, 1), 0);
        assert_eq!(days_from_civil(2000, 3, 1), 11_017);
        assert_eq!(days_from_civil(1969, 12, 31), -1);
        assert_eq!(civil_from_days(0), (1970, 1, 1));
        assert_eq!(civil_from_days(-1), (1969, 12, 31));
        assert_eq!(civil_from_days(20_742), (2026, 10, 16));
        // The ends of the eras and of their centuries.
        for (year, month, day) in [
            (2000, 2, 29),
            (2000, 3, 1),
            (1900, 2, 28),
            (1900, 3, 1),
            (2100, 2, 28),
            (2400, 2, 29),
            (1600, 2, 29),
            (-400, 2, 29),
            (-1, 12, 31),
            (0, 1, 1),
        ] {
            let days = days_from_civil(year, month, day);
            assert_eq!(civil_from_days(days), (year, month, day));
            assert_eq!(
                civil_from_days(days + 1).2 == 1,
                day == days_in_month(year, month)
            );
        }
        assert_eq!(
            days_from_civil(2000, 2, 29) + 1,
            days_from_civil(2000, 3, 1)
        );
        assert_eq!(
            days_from_civil(2001, 1, 1) - days_from_civil(2000, 1, 1),
            366
        );
        assert_eq!(
            days_from_civil(2101, 1, 1) - days_from_civil(2100, 1, 1),
            365
        );
        assert_eq!(civil_from_days(i64::MIN), (i32::MIN, 1, 1));
        assert_eq!(civil_from_days(i64::MAX), (i32::MAX, 12, 31));
        assert_eq!(weekday(0), 4);
        assert_eq!(weekday(-1), 3);
        assert_eq!(weekday(20_742), 5);
        assert!(weekday(i64::MIN) < 7 && weekday(i64::MAX) < 7);
        assert!(is_leap_year(2000) && is_leap_year(2024) && !is_leap_year(1900));
        assert_eq!(days_in_month(2024, 2), 29);
        assert_eq!(days_in_month(2023, 2), 28);
        assert_eq!(days_in_month(2023, 0), 0);
        assert_eq!(days_in_month(2023, 13), 0);
    }

    #[test]
    fn add_months_known_values() {
        assert_eq!(add_months(2026, 12, 1), (2027, 1));
        assert_eq!(add_months(2026, 1, -1), (2025, 12));
        assert_eq!(add_months(2026, 5, -17), (2024, 12));
        assert_eq!(add_months(2026, 0, 0), (2025, 12));
        assert_eq!(add_months(2026, 13, 0), (2027, 1));
        assert_eq!(add_months(i32::MAX, 12, 1), (i32::MAX, 12));
        assert_eq!(add_months(i32::MIN, 1, -1), (i32::MIN, 1));
        assert_eq!(add_months(0, u32::MAX, i64::MAX), (i32::MAX, 12));
        assert_eq!(add_months(0, 1, i64::MIN), (i32::MIN, 1));
    }

    #[test]
    fn pages_known_values() {
        let some = |pages: &[usize]| pages.iter().copied().map(Some).collect::<Vec<_>>();

        assert_eq!(pages(1, 0, 1), vec![]);
        assert_eq!(pages(1, 1, 1), some(&[1]));
        assert_eq!(
            pages(5, 10, 1),
            vec![Some(1), None, Some(4), Some(5), Some(6), None, Some(10)]
        );
        // A single hidden page shows instead of an ellipsis.
        assert_eq!(pages(4, 7, 1), some(&[1, 2, 3, 4, 5, 6, 7]));
        assert_eq!(pages(1, 4, 1), some(&[1, 2, 3, 4]));
        // No ellipsis between pages that follow each other.
        assert_eq!(
            pages(3, 10, 1),
            vec![Some(1), Some(2), Some(3), Some(4), None, Some(10)]
        );
        assert_eq!(gap(1, 2), None);
        assert_eq!(gap(1, 3), Some(Some(2)));
        assert_eq!(gap(1, 4), Some(None));
        assert_eq!(pages(usize::MAX, 3, usize::MAX), some(&[1, 2, 3]));
    }

    fn any_f32() -> impl Strategy<Value = f32> {
        prop_oneof![
            Just(f32::NAN),
            Just(f32::INFINITY),
            Just(f32::NEG_INFINITY),
            Just(0.0),
            Just(-0.0),
            any::<f32>(),
            -10.0f32..10.0,
        ]
    }

    proptest! {
        // With items of the same size, it moves by the items the drag
        // covers, rounded, and by one for a swipe.
        #[test]
        fn items_of_the_same_size_settle_by_the_rounded_items(
            count in 1usize..12,
            size in 10.0f32..500.0,
            from in 0usize..12,
            moved in -6000.0f32..6000.0,
        ) {
            let starts: Vec<f32> = (0..count).map(|i| i as f32 * size).collect();
            let last = count - 1;
            let from = from.min(last);
            let offset = starts[from] + moved;

            // Away from the halfway points, where rounding is a tie.
            let fraction = (moved / size).abs().fract();
            prop_assume!((fraction - 0.5).abs() > 1e-3);

            let steps = (moved / size).round() as isize;
            let steps = if steps == 0 && moved.abs() >= size * 0.2 {
                moved.signum() as isize
            } else {
                steps
            };
            let expected = (from as isize + steps).clamp(0, last as isize) as usize;

            prop_assert_eq!(settle(&starts, from, last, offset, moved, 0.2), expected);
        }

        // It settles on an item, the nearest one or one next to it.
        #[test]
        fn a_drag_settles_on_an_item_near_it(
            sizes in prop::collection::vec(0.0f32..1000.0, 0..10),
            from in 0usize..12,
            last in 0usize..12,
            offset in -10_000.0f32..10_000.0,
            moved in -10_000.0f32..10_000.0,
        ) {
            let starts: Vec<f32> = sizes
                .iter()
                .scan(0.0, |start, size| {
                    let at = *start;
                    *start += size;
                    Some(at)
                })
                .collect();
            let out = settle(&starts, from, last, offset, moved, 0.2);

            prop_assert!(out <= last.min(starts.len().saturating_sub(1)));

            if let Some(start) = starts.get(out) {
                let best = starts[..=last.min(starts.len() - 1)]
                    .iter()
                    .map(|s| (s - offset).abs())
                    .fold(f32::INFINITY, f32::min);
                let from = from.min(last).min(starts.len() - 1);

                prop_assert!((start - offset).abs() == best || out.abs_diff(from) <= 1);
            }
        }
        #[test]
        fn thumb_stays_in_its_track(
            length in 0.0f32..2000.0,
            viewport in 0.0f32..2000.0,
            content in 0.0f32..10_000.0,
            scroll in any_f32(),
            padding in 0.0f32..10.0,
            min in 0.0f32..50.0,
        ) {
            let thumb = thumb(length, viewport, content, scroll, padding, min);

            prop_assert!(thumb.size.is_finite() && thumb.size >= min);
            prop_assert!(thumb.offset >= padding && thumb.offset.is_finite());
            prop_assert!(thumb.travel.is_finite());
            prop_assert_eq!(thumb.range, (content - viewport).max(0.0));

            if thumb.size + padding * 2.0 <= length {
                prop_assert!(thumb.offset + thumb.size <= length + 1e-3);
            }
        }

        #[test]
        fn scroll_by_stays_in_its_range(
            scroll in any_f32(),
            delta in any_f32(),
            travel in any_f32(),
            range in 0.0f32..1e6,
        ) {
            let out = scroll_by(scroll, delta, travel, range);
            prop_assert!(0.0 <= out && out <= range);
        }

        /// Moving the thumb by the offset it moved gives the scroll back.
        #[test]
        fn scroll_by_inverts_thumb(
            content in 300.0f32..5000.0,
            from in 0.0f32..1.0,
            to in 0.0f32..1.0,
        ) {
            let (length, viewport, padding) = (200.0, 100.0, 1.0);
            let range = content - viewport;
            let a = thumb(length, viewport, content, from * range, padding, 16.0);
            let b = thumb(length, viewport, content, to * range, padding, 16.0);
            let room = length - a.size - 2.0 * padding;
            let out = scroll_by(from * range, b.offset - a.offset, room, range);

            prop_assert!((out - to * range).abs() <= range * 1e-4, "{out} {}", to * range);
        }

        #[test]
        fn clamp_stays_within_the_bounds(value in any_f32(), a in any_f32(), b in any_f32()) {
            let out = clamp(value, a, b);

            if !a.is_nan() || !b.is_nan() {
                prop_assert!(!out.is_nan());
            }
            if !a.is_nan() && !b.is_nan() {
                prop_assert!(a.min(b) <= out && out <= a.max(b));
                prop_assert_eq!(out, clamp(value, b, a));
                // It agrees with `f32::clamp` where that one does not panic.
                if !value.is_nan() {
                    prop_assert_eq!(out, value.clamp(a.min(b), a.max(b)));
                }
            }
        }

        #[test]
        fn civil_round_trips(days in prop_oneof![
            any::<i64>(),
            MIN_DAYS - 10..=MIN_DAYS + 1_000_000,
            MAX_DAYS - 1_000_000..=MAX_DAYS + 10,
            MIN_DAYS..=MAX_DAYS,
            -1_000_000i64..1_000_000,
        ]) {
            let (year, month, day) = civil_from_days(days);

            prop_assert!((1..=12).contains(&month));
            prop_assert!(day >= 1 && day <= days_in_month(year, month));
            prop_assert_eq!(days_from_civil(year, month, day), days.clamp(MIN_DAYS, MAX_DAYS));
        }

        #[test]
        fn civil_days_are_consecutive(year in any::<i32>(), month in 1u32..=12) {
            let first = days_from_civil(year, month, 1);
            let last = days_from_civil(year, month, days_in_month(year, month));
            let (next_year, next_month) = add_months(year, month, 1);

            prop_assert_eq!(last - first + 1, i64::from(days_in_month(year, month)));
            if (next_year, next_month) != (year, month) {
                prop_assert_eq!(days_from_civil(next_year, next_month, 1), last + 1);
            }
            prop_assert_eq!(weekday(last + 1), (weekday(last) + 1) % 7);
        }

        #[test]
        fn add_months_composes(
            year in -1_000_000i32..1_000_000,
            month in 1u32..=12,
            a in -100_000i64..100_000,
            b in -100_000i64..100_000,
        ) {
            let (y, m) = add_months(year, month, a);

            prop_assert!((1..=12).contains(&m));
            prop_assert_eq!(add_months(y, m, b), add_months(year, month, a + b));
            prop_assert_eq!(add_months(y, m, -a), (year, month));
        }

        // The grid of a month shows it whole, from a Sunday, and only
        // dates: at the ends of the `i32` years, its cells past them are
        // none.
        #[test]
        fn month_grids_show_their_month_from_a_sunday(
            year in prop_oneof![
                -1_000_000i32..1_000_000,
                Just(i32::MIN),
                Just(i32::MAX),
            ],
            month in 1u32..=12,
        ) {
            let days: Vec<Option<i64>> =
                (0..42).map(|index| month_grid_day(year, month, index)).collect();
            let dated: Vec<i64> = days.iter().flatten().copied().collect();

            prop_assert!(dated.windows(2).all(|pair| pair[1] == pair[0] + 1));
            for day in 1..=days_in_month(year, month) {
                prop_assert!(dated.contains(&days_from_civil(year, month, day)));
            }
            if let Some(first) = days[0] {
                prop_assert_eq!(weekday(first), 0);
            } else {
                prop_assert_eq!((year, month), (i32::MIN, 1));
            }
            if days[41].is_none() {
                prop_assert_eq!((year, month), (i32::MAX, 12));
            }
        }

        #[test]
        fn pages_are_increasing_and_complete(
            current in prop_oneof![0usize..=60, Just(usize::MAX)],
            total in 0usize..=60,
            siblings in prop_oneof![0usize..=10, Just(usize::MAX)],
        ) {
            let shown = pages(current, total, siblings);

            if total == 0 {
                prop_assert!(shown.is_empty());
                return Ok(());
            }

            let current = current.clamp(1, total);
            let numbers: Vec<usize> = shown.iter().flatten().copied().collect();

            prop_assert_eq!(numbers.first(), Some(&1));
            prop_assert_eq!(numbers.last(), Some(&total));
            prop_assert!(numbers.windows(2).all(|pair| pair[0] < pair[1]));

            // Every sibling of the current page is shown.
            for page in current.saturating_sub(siblings).max(1)..=current.saturating_add(siblings).min(total) {
                prop_assert!(numbers.contains(&page));
            }

            // An ellipsis stands for two pages or more, and only for one.
            for (index, page) in shown.iter().enumerate() {
                match page {
                    None => {
                        let before = shown[index - 1].unwrap();
                        let after = shown[index + 1].unwrap();
                        prop_assert!(after - before > 2, "{shown:?}");
                    }
                    Some(page) => {
                        if let Some(Some(next)) = shown.get(index + 1) {
                            prop_assert_eq!(*next, page + 1, "{:?}", shown);
                        }
                    }
                }
            }

            // At most the siblings, the first and last pages, and an
            // ellipsis on each side.
            prop_assert!(shown.len() <= siblings.saturating_mul(2).saturating_add(5));
        }
    }
}

/// The proofs of Kani, for every input (`cargo kani` in `crates/verify`).
#[cfg(kani)]
mod verification {
    use super::*;

    /// A drag settles on an item that can be shown, for any track of up to
    /// 4 items, and one that ends where it started stays.
    #[kani::proof]
    #[kani::unwind(6)]
    fn settle_stays_in_the_items() {
        let starts: [f32; 4] = kani::any();
        let count: usize = kani::any_where(|count: &usize| *count <= 4);
        let from: usize = kani::any();
        let last: usize = kani::any();
        let offset: f32 = kani::any();
        let moved: f32 = kani::any();
        let swipe = kani::any_where(|swipe: &f32| *swipe > 0.0);

        let starts = &starts[..count];
        let out = settle(starts, from, last, offset, moved, swipe);

        assert!(out <= last.min(count.saturating_sub(1)));

        if moved == 0.0
            && from <= last
            && from < count
            && starts[from].is_finite()
            && offset == starts[from]
        {
            // Unless another item starts at the same place, before it.
            assert!(out == from || starts[out] == starts[from]);
        }
    }

    /// Bounded like a scroll area: lengths of up to a million pixels.
    fn any_length() -> f32 {
        kani::any_where(|length: &f32| (0.0..=1e6).contains(length))
    }

    #[kani::proof]
    fn thumb_stays_in_its_track() {
        let length = any_length();
        let viewport = any_length();
        let content = any_length();
        let padding = kani::any_where(|padding: &f32| (0.0..=100.0).contains(padding));
        let min = kani::any_where(|min: &f32| (0.0..=100.0).contains(min));
        let scroll: f32 = kani::any();

        let thumb = thumb(length, viewport, content, scroll, padding, min);

        assert!(thumb.size.is_finite() && thumb.size >= min);
        assert!(thumb.range >= 0.0 && thumb.range <= content);
        assert!(thumb.offset >= padding && thumb.offset.is_finite());
        assert!(thumb.travel.is_finite());
    }

    /// With [`along`], the thumb ends in its track when it has room.
    #[kani::proof]
    fn along_stays_in_its_room() {
        let scroll: f32 = kani::any();
        let range: f32 = kani::any();
        let room: f32 = kani::any();

        let out = along(scroll, range, room);

        assert!(out >= 0.0);
        if room >= 0.0 {
            assert!(out <= room);
        }
        if range > 0.0 && range < f32::INFINITY && room > 0.0 && room < f32::INFINITY {
            if scroll >= range {
                assert!(out == room);
            }
            if !(scroll > 0.0) {
                assert!(out == 0.0);
            }
        }
    }

    #[kani::proof]
    fn scroll_by_stays_in_its_range() {
        let range = any_length();
        let scroll: f32 = kani::any();
        let delta: f32 = kani::any();
        let travel: f32 = kani::any();

        let out = scroll_by(scroll, delta, travel, range);

        assert!(0.0 <= out && out <= range);

        if !(travel > 0.0) && !scroll.is_nan() && 0.0 <= scroll && scroll <= range {
            assert!(out == scroll);
        }
    }

    #[kani::proof]
    fn clamp_is_total_and_bounded() {
        let value: f32 = kani::any();
        let a: f32 = kani::any();
        let b: f32 = kani::any();

        let out = clamp(value, a, b);

        if !a.is_nan() || !b.is_nan() {
            assert!(!out.is_nan());
        }
        if !a.is_nan() && !b.is_nan() {
            assert!(a.min(b) <= out && out <= a.max(b));
            assert!(out == clamp(value, b, a));
            if !value.is_nan() && a.min(b) <= value && value <= a.max(b) {
                assert!(out == value);
            }
        }
    }

    #[kani::proof]
    fn days_in_month_is_a_month_length() {
        let year: i32 = kani::any();
        let month: u32 = kani::any();
        let days = days_in_month(year, month);

        if (1..=12).contains(&month) {
            assert!((28..=31).contains(&days));
            assert!((days == 29) == (month == 2 && is_leap_year(year)));
        } else {
            assert!(days == 0);
        }
    }

    /// No overflow for any input, valid or not.
    #[kani::proof]
    fn days_from_civil_never_overflows() {
        let _ = days_from_civil(kani::any(), kani::any(), kani::any());
    }

    // The conversions of the dates, in two parts: the days of an era
    // (`civil_from_days` divides the days into eras of 400 years, with
    // `div_euclid`), and the days within an era, proven to be inverse for
    // every day of an era, year of an era, day of a year and day of a
    // month. The leap years repeat with the eras.

    /// The number of days of the year `yoe` of an era (from March).
    fn year_length(yoe: u32) -> u32 {
        // February ends the year: the one of the next calendar year.
        if is_leap_year(yoe as i32 + 1) {
            366
        } else {
            365
        }
    }

    #[kani::proof]
    fn year_of_era_inverts_day_of_era() {
        let doe: u32 = kani::any_where(|doe| (*doe as i64) < ERA);
        let (yoe, doy) = year_of_era(doe);

        assert!(yoe < 400);
        assert!(doy < year_length(yoe));
        assert!(start_of_year(yoe) + doy == doe);
    }

    #[kani::proof]
    fn day_of_era_inverts_year_of_era() {
        let yoe: u32 = kani::any_where(|yoe| *yoe < 400);
        let doy: u32 = kani::any_where(|doy| *doy < year_length(yoe));
        let doe = start_of_year(yoe) + doy;

        assert!((doe as i64) < ERA);
        assert!(year_of_era(doe) == (yoe, doy));
    }

    /// The days of the months, in a leap year or not.
    fn month_length(month: u32, leap: bool) -> u32 {
        days_in_month(if leap { 2000 } else { 2001 }, month)
    }

    #[kani::proof]
    fn month_of_year_inverts_day_of_year() {
        let leap: bool = kani::any();
        let doy: u32 = kani::any_where(|doy| *doy < if leap { 366 } else { 365 });
        let (month, day) = month_of_year(doy);

        assert!((1..=12).contains(&month));
        assert!(day >= 1 && day <= month_length(month, leap));
        assert!(day_of_year(month, day) == doy as i64);
    }

    #[kani::proof]
    fn day_of_year_inverts_month_of_year() {
        let leap: bool = kani::any();
        let month: u32 = kani::any_where(|month| (1..=12).contains(month));
        let day: u32 = kani::any_where(|day| *day >= 1 && *day <= month_length(month, leap));
        let doy = day_of_year(month, day);

        assert!(0 <= doy && doy < if leap { 366 } else { 365 });
        assert!(month_of_year(doy as u32) == (month, day));
    }

    #[kani::proof]
    fn leap_years_repeat_every_era() {
        let year: i32 = kani::any_where(|year| *year <= i32::MAX - 400);

        assert!(is_leap_year(year + 400) == is_leap_year(year));
        assert!(is_leap_year(year) == is_leap_year(year.rem_euclid(400)));
    }

    /// The bounds of `civil_from_days` are the first and last days of the
    /// `i32` years.
    #[kani::proof]
    fn civil_bounds_are_the_ends_of_the_years() {
        assert!(civil_from_days(MIN_DAYS) == (i32::MIN, 1, 1));
        assert!(civil_from_days(MAX_DAYS) == (i32::MAX, 12, 31));
        assert!(civil_from_days(MIN_DAYS - 1) == (i32::MIN, 1, 1));
        assert!(civil_from_days(MAX_DAYS + 1) == (i32::MAX, 12, 31));
        assert!(civil_from_days(0) == (1970, 1, 1));
    }

    #[kani::proof]
    fn weekday_is_a_day_of_the_week() {
        let days: i64 = kani::any();
        let day = weekday(days);

        assert!(day < 7);
        if days < i64::MAX {
            assert!(weekday(days + 1) == (day + 1) % 7);
        }
    }

    /// The cells of a grid of weeks are consecutive days, from the Sunday
    /// on or before its first day, and none is out of the dates of the
    /// `i32` years. With `days_from_civil_never_overflows`, it holds for the
    /// grid of every month.
    #[kani::proof]
    fn grid_days_are_consecutive_and_dated() {
        let first: i64 = kani::any_where(|first| (MIN_DAYS..=MAX_DAYS).contains(first));
        let index: i64 = kani::any_where(|index| (0..42).contains(index));
        let start = first - i64::from(weekday(first));

        assert!(weekday(start) == 0);

        match grid_day(first, index) {
            Some(day) => {
                assert!(day == start + index);
                assert!((MIN_DAYS..=MAX_DAYS).contains(&day));
            }
            None => assert!(start + index < MIN_DAYS || start + index > MAX_DAYS),
        }

        // The first day is in its grid, at its weekday.
        assert!(grid_day(first, i64::from(weekday(first))) == Some(first));
    }

    /// For any day, even out of the dates of the `i32` years.
    #[kani::proof]
    fn grid_day_is_total() {
        let _ = grid_day(kani::any(), kani::any());
    }

    #[kani::proof]
    fn add_months_is_total() {
        let year: i32 = kani::any();
        let month: u32 = kani::any();
        let months: i64 = kani::any();

        let (y, m) = add_months(year, month, months);
        assert!((1..=12).contains(&m));

        // One month forward then back is the identity, away from the ends.
        if (1..=12).contains(&month) && (year, month) != (i32::MAX, 12) {
            let (y, m) = add_months(year, month, 1);
            assert!(add_months(y, m, -1) == (year, month));
        }
        let _ = y;
    }

    /// The window of the pages around the current one, for every
    /// pagination.
    #[kani::proof]
    fn window_holds_the_current_page_and_its_siblings() {
        let current: usize = kani::any();
        let total: usize = kani::any();
        let siblings: usize = kani::any();

        let Some((start, end)) = window(current, total, siblings) else {
            assert!(total == 0);
            return;
        };

        let current = current.clamp(1, total);
        assert!(1 <= start && start <= current && current <= end && end <= total);
        // Every sibling on each side, as far as the pages go.
        assert!(start == 1 || current - start == siblings);
        assert!(end == total || end - current == siblings);
    }

    /// An ellipsis stands for two pages or more, and a single page shows.
    #[kani::proof]
    fn gap_stands_for_the_pages_between() {
        let from: usize = kani::any();
        let to: usize = kani::any_where(|to| *to > from);

        match gap(from, to) {
            None => assert!(to == from + 1),
            Some(Some(page)) => assert!(page == from + 1 && to == from + 2),
            Some(None) => assert!(to - from > 2),
        }
    }
}
