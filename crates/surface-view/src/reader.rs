use crate::{
  Moment, Money,
  locale::{Locale, Place},
};
use jiff::{
  Timestamp,
  civil::{Date, DateTime},
  tz::{AmbiguousOffset, TimeZone},
};

#[derive(Clone, Debug)]
pub struct Reader {
  pub language: String,
  zone: TimeZone,
  pub zone_name: String,
  named: bool,
  pub now: Moment,
  now_at: i64,
  now_date: Option<Date>,
}

#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub enum Look {
  Usual,
  Date,
  Time,
  Day,
  Short,
  Ago,
  Full,
  Brief,
  Dated,
  Month,
  Weekday,
  Iso,
}
impl Look {
  pub(crate) fn named(method: &str) -> Option<Look> {
    Some(match method {
      "usual" => Look::Usual,
      "date" => Look::Date,
      "time" => Look::Time,
      "day" => Look::Day,
      "short" => Look::Short,
      "ago" => Look::Ago,
      "full" => Look::Full,
      "brief" => Look::Brief,
      "dated" => Look::Dated,
      "month" => Look::Month,
      "weekday" => Look::Weekday,
      _ => return None,
    })
  }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Unclear {
  Unreadable,
  Skipped,
  Twice,
}
impl std::fmt::Display for Unclear {
  fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    f.write_str(match self {
      Unclear::Unreadable => "date and time could not be parsed",
      Unclear::Skipped => "local time was skipped by a daylight-saving jump",
      Unclear::Twice => "local time occurred twice during a daylight-saving fallback",
    })
  }
}
impl std::error::Error for Unclear {}

pub(crate) fn digits(mut n: u64, buf: &mut [u8; 20]) -> &str {
  let mut i = buf.len();
  loop {
    i -= 1;
    buf[i] = b'0' + (n % 10) as u8;
    n /= 10;
    if n == 0 {
      return std::str::from_utf8(&buf[i..]).unwrap();
    }
  }
}

pub(crate) fn push_u64(n: u64, o: &mut String) {
  if n < 10 {
    o.push((b'0' + n as u8) as char);
    return;
  }
  o.push_str(digits(n, &mut [0; 20]));
}

pub(crate) fn push_i64(n: i64, o: &mut String) {
  if n < 0 {
    o.push('-');
  }
  push_u64(n.unsigned_abs(), o);
}

pub(crate) fn push_i128(n: i128, o: &mut String) {
  if n < 0 {
    o.push('-');
  }
  let mut cur = n.unsigned_abs();
  if cur < 10 {
    o.push((b'0' + cur as u8) as char);
    return;
  }
  let mut buf = [0u8; 39];
  let mut i = buf.len();
  while cur > 0 {
    i -= 1;
    buf[i] = b'0' + (cur % 10) as u8;
    cur /= 10;
  }
  o.push_str(std::str::from_utf8(&buf[i..]).unwrap());
}

#[inline]
pub(crate) fn push_two(n: i8, o: &mut String) {
  let u = n as u8;
  o.push((b'0' + u / 10) as char);
  o.push((b'0' + u % 10) as char);
}

#[inline]
pub(crate) fn push_year(y: i16, o: &mut String) {
  if y < 0 {
    o.push('-');
  }
  let u = y.unsigned_abs();
  if u < 1000 {
    if u < 10 {
      o.push_str("000");
    } else if u < 100 {
      o.push_str("00");
    } else {
      o.push('0');
    }
  }
  push_u64(u as u64, o);
}

impl Reader {
  pub fn new(language: &str, site: &str, theirs: Option<&str>, now: Moment) -> Reader {
    let find = |n: &str| TimeZone::get(n).ok().map(|z| (z, n.to_string()));
    let own = theirs.and_then(find);
    let named = own.is_none();
    let (zone, zone_name) = own.or_else(|| find(site)).unwrap_or((TimeZone::UTC, "UTC".into()));
    let now_date = Timestamp::from_second(now.0).ok().map(|t| zone.to_datetime(t).date());
    Reader { language: language.into(), zone, zone_name, named, now, now_at: now.0, now_date }
  }
  pub fn later(&self, now: Moment) -> Reader {
    let now_date =
      if now.0 == self.now_at { self.now_date } else { Timestamp::from_second(now.0).ok().map(|t| self.zone.to_datetime(t).date()) };
    Reader { now, now_at: now.0, now_date, ..self.clone() }
  }
  pub fn at_place(&self, zone: &str, named: bool) -> Reader {
    Reader { named, ..Reader::new(&self.language, zone, Some(zone), self.now) }
  }
  fn now_date(&self) -> Option<Date> {
    if self.now.0 == self.now_at { self.now_date } else { Timestamp::from_second(self.now.0).ok().map(|t| self.zone.to_datetime(t).date()) }
  }
  pub fn today(&self) -> String {
    self.now_date().unwrap_or_else(|| self.zone.to_datetime(Timestamp::default()).date()).to_string()
  }
  pub fn day(&self, d: &str, end: bool) -> Option<Moment> {
    let d = d.parse::<Date>().ok()?;
    let d = if end { d.tomorrow().ok()? } else { d };
    d.to_zoned_datetime(self.zone.clone()).ok().map(|z| Moment(z.timestamp().as_second()))
  }
  pub fn now() -> Moment {
    Moment(Timestamp::now().as_second())
  }

  pub(crate) fn write_moment(&self, m: Moment, look: Look, o: &mut String) {
    let Ok(t) = Timestamp::from_second(m.0) else { return };
    if look == Look::Iso {
      let dt = TimeZone::UTC.to_datetime(t);
      push_year(dt.year(), o);
      o.push('-');
      push_two(dt.month(), o);
      o.push('-');
      push_two(dt.day(), o);
      o.push('T');
      push_two(dt.hour(), o);
      o.push(':');
      push_two(dt.minute(), o);
      o.push(':');
      push_two(dt.second(), o);
      o.push('Z');
      return;
    }
    if look == Look::Ago {
      self.write_ago(m, o);
      return;
    }
    let dt = self.zone.to_datetime(t);
    let now = self.now_date().unwrap_or_else(|| dt.date());
    let this_year = dt.year() == now.year();
    let l = self.locale();
    match look {
      Look::Date => l.write_date(if this_year { l.date } else { l.full }, dt, o),
      Look::Day => l.write_date(if this_year { l.day } else { l.day_full }, dt, o),
      Look::Full => l.write_date(l.full, dt, o),
      Look::Short => l.write_date(l.short, dt, o),
      Look::Brief => l.write_date(l.brief, dt, o),
      Look::Dated => l.write_date(l.dated, dt, o),
      Look::Month => l.write_date(l.month, dt, o),
      Look::Weekday => l.write_date("%W", dt, o),
      Look::Usual | Look::Time => {
        if look == Look::Usual {
          if dt.date() == now {
            o.push_str(l.today);
          } else {
            l.write_date(if this_year { l.date } else { l.full }, dt, o);
          }
          o.push_str(l.at);
        }
        l.write_time(dt.hour(), dt.minute(), o);
        if self.named {
          let info = self.zone.to_offset_info(t);
          let abbr = info.abbreviation();
          if !abbr.is_empty() {
            o.push(' ');
            o.push_str(abbr);
          }
        }
      }
      Look::Ago | Look::Iso => unreachable!(),
    }
  }
  pub fn moment(&self, m: Moment, look: Look) -> String {
    let mut o = String::new();
    self.write_moment(m, look, &mut o);
    o
  }
  fn write_ago(&self, m: Moment, o: &mut String) {
    let s = self.now.0.saturating_sub(m.0);
    let ago = &self.locale().ago;
    let mut say = |n: i64, words: &str| {
      let (before, after) = words.split_once('%').unwrap_or((words, ""));
      o.push_str(before);
      push_i64(n, o);
      o.push_str(after);
    };
    match s {
      ..-60 => self.write_moment(m, Look::Usual, o),
      -60..60 => o.push_str(ago.now),
      60..3600 => say(s / 60, ago.minutes[usize::from(s / 60 > 1)]),
      3600..86400 => say(s / 3600, ago.hours[usize::from(s / 3600 > 1)]),
      86400..172800 => o.push_str(ago.yesterday),
      172800..259200 => o.push_str(ago.two_days),
      259200..604800 => say(s / 86400, ago.days),
      604800..1209600 => o.push_str(ago.last_week),
      _ => self.write_moment(m, Look::Date, o),
    }
  }
  fn locale(&self) -> &'static Locale {
    Locale::of(&self.language)
  }
  pub(crate) fn write_number(&self, n: i64, o: &mut String) {
    if n < 0 {
      o.push('-');
    }
    self.locale().write_grouped(n.unsigned_abs(), o);
  }
  pub fn number(&self, n: i64) -> String {
    let mut o = String::new();
    self.write_number(n, &mut o);
    o
  }
  pub fn decimal(&self, n: i64, places: u8) -> String {
    let mut o = String::from(if n < 0 { "-" } else { "" });
    self.locale().write_places(n.unsigned_abs(), places.into(), &mut o);
    o
  }
  pub fn percent(&self, n: i64) -> String {
    self.number(n) + self.locale().percent
  }
  pub(crate) fn one(&self, n: i64) -> bool {
    self.locale().one(n)
  }
  pub fn count(&self, n: i64, one: &str, many: &str) -> String {
    let mut o = self.number(n);
    o.push(' ');
    o.push_str(if self.one(n) { one } else { many });
    o
  }
  pub(crate) fn write_money(&self, minor: i64, currency: &str, short: bool, o: &mut String) {
    let places = match currency {
      "JPY" | "BIF" | "CLP" | "DJF" | "GNF" | "ISK" | "KMF" | "KRW" | "PYG" | "RWF" | "UGX" | "UYI" | "VND" | "VUV" | "XAF" | "XOF"
      | "XPF" => 0,
      "BHD" | "IQD" | "JOD" | "KWD" | "LYD" | "OMR" | "TND" => 3,
      "CLF" | "UYW" => 4,
      _ => 2,
    };
    let (mag, unit, l) = (minor.unsigned_abs(), 10u64.pow(places), self.locale());
    let sign = l.sign(currency);
    let minus = if minor < 0 { "-" } else { "" };
    let amount = |o: &mut String| {
      if short && mag % unit == 0 { l.write_grouped(mag / unit, o) } else { l.write_places(mag, places as usize, o) }
    };
    let shown = sign.unwrap_or(currency);
    match l.place {
      Place::After => {
        o.push_str(minus);
        amount(o);
        o.push('\u{a0}');
        o.push_str(shown);
      }
      Place::JoinedOrCodeLast if sign.is_none() => {
        o.push_str(minus);
        amount(o);
        o.push(' ');
        o.push_str(currency);
      }
      place => {
        let late = place == Place::BeforeMinus;
        o.push_str(if late { "" } else { minus });
        o.push_str(shown);
        if sign.is_none() || matches!(place, Place::Before | Place::BeforeMinus) {
          o.push('\u{a0}');
        }
        o.push_str(if late { minus } else { "" });
        amount(o);
      }
    }
  }
  pub fn money(&self, m: &Money) -> String {
    let mut o = String::with_capacity(16);
    self.write_money(m.minor, &m.currency, false, &mut o);
    o
  }
  pub fn price(&self, m: &Money) -> String {
    let mut o = String::with_capacity(16);
    self.write_money(m.minor, &m.currency, true, &mut o);
    o
  }

  pub fn typed(at: &str, zone: &str) -> Result<Moment, Unclear> {
    let (Ok(d), Ok(z)) = (at.parse::<DateTime>(), TimeZone::get(zone)) else { return Err(Unclear::Unreadable) };
    let t = z.to_ambiguous_timestamp(d);
    match t.offset() {
      AmbiguousOffset::Unambiguous { .. } => t.unambiguous().map(|t| Moment(t.as_second())).map_err(|_| Unclear::Unreadable),
      AmbiguousOffset::Gap { .. } => Err(Unclear::Skipped),
      AmbiguousOffset::Fold { .. } => Err(Unclear::Twice),
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;
  const T: Moment = Moment(1_798_070_400);

  #[test]
  fn a_moment_follows_the_readers_zone() {
    let at = |z| Reader::new("en-AU", "Australia/Sydney", z, T).moment(Moment(T.0 - 3600), Look::Usual);
    assert_ne!(at(Some("Australia/Perth")), at(Some("Europe/London")));
    assert!(at(None).ends_with("AEDT"), "{}", at(None));
    assert_eq!(at(Some("Not/AZone")), at(None));
    let mut r = Reader::new("en-AU", "UTC", None, T);
    assert_eq!(r.moment(T, Look::Date), "24 December");
    r.now = Moment(T.0 + 40 * 86_400);
    assert_eq!(r.moment(T, Look::Date), "24 December 2026");
  }
  #[test]
  fn daylight_saving_is_never_guessed() {
    let z = "Australia/Sydney";
    assert_eq!(Reader::typed("2026-10-04T02:30", z), Err(Unclear::Skipped));
    assert_eq!(Reader::typed("2026-04-05T02:30", z), Err(Unclear::Twice));
    assert!(Reader::typed("2026-06-01T09:00", z).is_ok());
  }
  #[test]
  fn a_day_is_as_long_as_it_is_where_the_reader_is() {
    let r = Reader::new("en-AU", "Australia/Sydney", None, T);
    let long = |d| (r.day(d, true).unwrap().0 - r.day(d, false).unwrap().0) / 3600;
    assert_eq!([long("2026-10-04"), long("2026-06-01"), long("2026-04-05")], [23, 24, 25]);
    assert_eq!(r.day("2026-02-30", false), None);
  }
  #[test]
  fn money_keeps_its_own_currency_and_places() {
    let r = Reader::new("en-AU", "UTC", None, T);
    let m = |minor, c: &str| r.money(&Money { minor, currency: c.into() });
    assert_eq!(
      [m(123456789, "AUD"), m(-5, "AUD"), m(1500, "JPY"), m(1000, "CHF"), m(-5, "KWD"), m(12345, "CLF")],
      ["$1,234,567.89", "-$0.05", "¥1,500", "10.00 CHF", "-0.005 KWD", "1.2345 CLF"]
    );
    assert_eq!(r.decimal(-5, 20), "-0.00000000000000000005");
    assert_eq!(r.number(i64::MIN), "-9,223,372,036,854,775,808");
    assert_eq!([r.count(1, "service", "services"), r.count(1200, "service", "services")], ["1 service", "1,200 services"]);
  }
}
