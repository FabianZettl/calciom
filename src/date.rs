// Game calendar: a season has 365 days and runs from 1 July (day 0) to 30 June (day 364), like the contracts and
// loans of European football (Fabian 28.12.2026; before that day 0 was 1 August, saisonjuli.rs converts those saves).
// 1 August 2026 (day 31) is a Saturday, and every date keeps its weekday in every season. `abs` = season * 365 + day.
pub const START_YEAR: i32 = 2026;
pub const SEASON_DAYS: u32 = 365;
/// A new career begins on 1 August, a month into the season.
pub const KARRIERE_START: u32 = 31;
fn wd_t() -> [&'static str; 7] { [crate::inhalt::t("kalender.wt.0"), crate::inhalt::t("kalender.wt.1"), crate::inhalt::t("kalender.wt.2"), crate::inhalt::t("kalender.wt.3"), crate::inhalt::t("kalender.wt.4"), crate::inhalt::t("kalender.wt.5"), crate::inhalt::t("kalender.wt.6")] }
fn wd_long_t() -> [&'static str; 7] { [crate::inhalt::t("training.tag.0"), crate::inhalt::t("training.tag.1"), crate::inhalt::t("training.tag.2"), crate::inhalt::t("training.tag.3"), crate::inhalt::t("training.tag.4"), crate::inhalt::t("training.tag.5"), crate::inhalt::t("training.tag.6")] }
fn mon_t() -> [&'static str; 12] { [crate::inhalt::t("r.be.dienste.monat.0"), crate::inhalt::t("r.be.dienste.monat.1"), crate::inhalt::t("kalender.monat.2"), crate::inhalt::t("r.be.dienste.monat.3"), crate::inhalt::t("kalender.monat.4"), crate::inhalt::t("kalender.monat.5"), crate::inhalt::t("kalender.monat.6"), crate::inhalt::t("r.be.dienste.monat.7"), crate::inhalt::t("r.be.dienste.monat.8"), crate::inhalt::t("r.be.dienste.monat.9"), crate::inhalt::t("r.be.dienste.monat.10"), crate::inhalt::t("r.be.dienste.monat.11")] }
const MLEN: [u32; 12] = [31, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];

/// (year, month 1-12, day 1-31) of a season day; shortcut: no 29 Feb (seasons are 365 days, as in the original).
pub fn ymd(season: u32, day: u32) -> (i32, u32, u32) {
    let mut y = START_YEAR + season as i32;
    let (mut m, mut d) = (7u32, 1u32);
    let mut left = day;
    loop {
        let rest = MLEN[m as usize - 1] - d + 1;
        if left < rest { d += left; break; }
        left -= rest;
        d = 1;
        m += 1;
        if m > 12 { m = 1; y += 1; }
    }
    (y, m, d)
}
/// The weeks and 30-day months in which offers, dice and reports run are counted from the first day of a career, not
/// from 1 July 2026: so a career from before the change keeps its month, and with it the offers and keys made in it.
pub fn seit_start(abs: u32) -> u32 { abs.saturating_sub(KARRIERE_START) }
/// The Saturday of the week from Wednesday to Tuesday around a season day (1 July is a Wednesday).
pub fn samstag(day: u32) -> u32 { day / 7 * 7 + 3 }
/// 0 = Monday
pub fn weekday(day: u32) -> usize { ((2 + day) % 7) as usize }
pub fn wd(day: u32) -> &'static str { wd_t()[weekday(day)] }
pub fn wd_long(day: u32) -> &'static str { wd_long_t()[weekday(day)] }
pub fn long(season: u32, day: u32) -> String {
    let (y, m, d) = ymd(season, day);
    // Portuguese has no dot after the day: "Sáb, 1 ago 2026"
    if crate::inhalt::sprache() == crate::inhalt::Sprache::Pt { return format!("{}, {} {} {}", wd(day), d, mon_t()[m as usize - 1], y); }
    format!("{}, {}. {} {}", wd(day), d, mon_t()[m as usize - 1], y)
}
pub fn short(season: u32, day: u32) -> String {
    let (y, m, d) = ymd(season, day);
    // Portuguese: dd/mm/yyyy
    if crate::inhalt::sprache() == crate::inhalt::Sprache::Pt { return format!("{:02}/{:02}/{}", d, m, y); }
    format!("{:02}.{:02}.{}", d, m, y)
}
pub fn month_name(m: u32) -> &'static str { mon_t()[m as usize - 1] }
pub fn season_label(season: u32) -> String {
    let y = START_YEAR + season as i32;
    format!("{}/{:02}", y, (y + 1) % 100)
}

#[cfg(test)]
mod t {
    use super::*;
    #[test]
    fn calendar() {
        assert_eq!(ymd(0, 0), (2026, 7, 1));
        assert_eq!(ymd(0, KARRIERE_START), (2026, 8, 1));
        assert_eq!(wd(KARRIERE_START), "Sa"); // 1 Aug 2026 is a Saturday (original screenshot)
        assert_eq!(ymd(0, 184), (2027, 1, 1));
        assert_eq!((weekday(0), weekday(184), weekday(364)), (2, 4, 2)); // 1 Jul, 1 Jan and 30 Jun as before the change
        assert_eq!(ymd(0, 364), (2027, 6, 30));
        assert_eq!(ymd(1, 0), (2027, 7, 1));
    }
}
