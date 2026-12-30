use crate::reader::{digits, push_two, push_u64, push_year};
use jiff::civil::DateTime;

pub(crate) enum Clock {
  Day,
  Halves([&'static str; 2]),
}

#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Place {
  Joined,
  JoinedOrCodeLast,
  Before,
  BeforeMinus,
  After,
}

pub(crate) struct Ago {
  pub(crate) now: &'static str,
  pub(crate) minutes: [&'static str; 2],
  pub(crate) hours: [&'static str; 2],
  pub(crate) yesterday: &'static str,
  pub(crate) two_days: &'static str,
  pub(crate) days: &'static str,
  pub(crate) last_week: &'static str,
}

/// In a pattern, `%d` is the day, `%M` `%m` `%n` the month in full, short and as two digits, `%y` the year,
/// `%W` `%w` the weekday in full and short. In `ago`, `%` is the number.
pub(crate) struct Locale {
  pub(crate) group: &'static str,
  pub(crate) point: char,
  pub(crate) groups_four: bool,
  pub(crate) percent: &'static str,
  pub(crate) none_is_one: bool,
  pub(crate) signs: [&'static str; 6],
  pub(crate) place: Place,
  pub(crate) months: [&'static str; 12],
  pub(crate) short_months: [&'static str; 12],
  pub(crate) weekdays: [&'static str; 7],
  pub(crate) short_weekdays: [&'static str; 7],
  pub(crate) date: &'static str,
  pub(crate) full: &'static str,
  pub(crate) day: &'static str,
  pub(crate) day_full: &'static str,
  pub(crate) short: &'static str,
  pub(crate) brief: &'static str,
  pub(crate) dated: &'static str,
  pub(crate) month: &'static str,
  pub(crate) clock: Clock,
  pub(crate) at: &'static str,
  pub(crate) today: &'static str,
  pub(crate) ago: Ago,
}

const EN: Locale = Locale {
  group: ",",
  point: '.',
  groups_four: true,
  percent: "%",
  none_is_one: false,
  signs: ["€", "£", "US$", "$", "NZ$", "¥"],
  place: Place::JoinedOrCodeLast,
  months: ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"],
  short_months: ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"],
  weekdays: ["Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday", "Sunday"],
  short_weekdays: ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"],
  date: "%d %M",
  full: "%d %M %y",
  day: "%W %d %M",
  day_full: "%W %d %M %y",
  short: "%w %d %m",
  brief: "%d %m",
  dated: "%d %m %y",
  month: "%M %y",
  clock: Clock::Halves([" am", " pm"]),
  at: ", ",
  today: "today",
  ago: Ago {
    now: "just now",
    minutes: ["% minute ago", "% minutes ago"],
    hours: ["% hour ago", "% hours ago"],
    yesterday: "yesterday",
    two_days: "2 days ago",
    days: "% days ago",
    last_week: "last week",
  },
};
const EN_GB: Locale = Locale {
  signs: ["€", "£", "US$", "A$", "NZ$", "JP¥"],
  place: Place::Joined,
  short_months: ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sept", "Oct", "Nov", "Dec"],
  day_full: "%W, %d %M %y",
  clock: Clock::Day,
  at: " at ",
  ago: Ago { now: "now", ..EN.ago },
  ..EN
};
const EN_IE: Locale = Locale { day: "%W, %d %M", day_full: "%W %d %M %y", short: "%w, %d %m", ..EN_GB };
const EN_US: Locale = Locale {
  signs: ["€", "£", "$", "A$", "NZ$", "¥"],
  short_months: EN.short_months,
  date: "%M %d",
  full: "%M %d, %y",
  day: "%W, %M %d",
  day_full: "%W, %M %d, %y",
  short: "%w, %m %d",
  brief: "%m %d",
  dated: "%m %d, %y",
  clock: Clock::Halves([" AM", " PM"]),
  ..EN_GB
};
const DE: Locale = Locale {
  group: ".",
  point: ',',
  groups_four: true,
  percent: "\u{a0}%",
  none_is_one: false,
  signs: ["€", "£", "$", "AU$", "NZ$", "¥"],
  place: Place::After,
  months: ["Januar", "Februar", "März", "April", "Mai", "Juni", "Juli", "August", "September", "Oktober", "November", "Dezember"],
  short_months: ["Jan.", "Feb.", "März", "Apr.", "Mai", "Juni", "Juli", "Aug.", "Sept.", "Okt.", "Nov.", "Dez."],
  weekdays: ["Montag", "Dienstag", "Mittwoch", "Donnerstag", "Freitag", "Samstag", "Sonntag"],
  short_weekdays: ["Mo.", "Di.", "Mi.", "Do.", "Fr.", "Sa.", "So."],
  date: "%d. %M",
  full: "%d. %M %y",
  day: "%W, %d. %M",
  day_full: "%W, %d. %M %y",
  short: "%w, %d. %m",
  brief: "%d. %m",
  dated: "%d. %m %y",
  month: "%M %y",
  clock: Clock::Day,
  at: " um ",
  today: "heute",
  ago: Ago {
    now: "jetzt",
    minutes: ["vor % Minute", "vor % Minuten"],
    hours: ["vor % Stunde", "vor % Stunden"],
    yesterday: "gestern",
    two_days: "vorgestern",
    days: "vor % Tagen",
    last_week: "letzte Woche",
  },
};
const ES: Locale = Locale {
  group: ".",
  point: ',',
  groups_four: false,
  percent: "\u{a0}%",
  none_is_one: false,
  signs: ["€", "GBP", "US$", "AUD", "NZD", "JPY"],
  place: Place::After,
  months: ["enero", "febrero", "marzo", "abril", "mayo", "junio", "julio", "agosto", "septiembre", "octubre", "noviembre", "diciembre"],
  short_months: ["ene", "feb", "mar", "abr", "may", "jun", "jul", "ago", "sept", "oct", "nov", "dic"],
  weekdays: ["lunes", "martes", "miércoles", "jueves", "viernes", "sábado", "domingo"],
  short_weekdays: ["lun", "mar", "mié", "jue", "vie", "sáb", "dom"],
  date: "%d de %M",
  full: "%d de %M de %y",
  day: "%W, %d de %M",
  day_full: "%W, %d de %M de %y",
  short: "%w, %d %m",
  brief: "%d %m",
  dated: "%d %m %y",
  month: "%M de %y",
  clock: Clock::Day,
  at: " a las ",
  today: "hoy",
  ago: Ago {
    now: "ahora",
    minutes: ["hace % minuto", "hace % minutos"],
    hours: ["hace % hora", "hace % horas"],
    yesterday: "ayer",
    two_days: "anteayer",
    days: "hace % días",
    last_week: "la semana pasada",
  },
};
const FR: Locale = Locale {
  group: "\u{202f}",
  point: ',',
  groups_four: true,
  percent: "\u{a0}%",
  none_is_one: true,
  signs: ["€", "£GB", "$US", "$AU", "$NZ", "JPY"],
  place: Place::After,
  months: ["janvier", "février", "mars", "avril", "mai", "juin", "juillet", "août", "septembre", "octobre", "novembre", "décembre"],
  short_months: ["janv.", "févr.", "mars", "avr.", "mai", "juin", "juil.", "août", "sept.", "oct.", "nov.", "déc."],
  weekdays: ["lundi", "mardi", "mercredi", "jeudi", "vendredi", "samedi", "dimanche"],
  short_weekdays: ["lun.", "mar.", "mer.", "jeu.", "ven.", "sam.", "dim."],
  date: "%d %M",
  full: "%d %M %y",
  day: "%W %d %M",
  day_full: "%W %d %M %y",
  short: "%w %d %m",
  brief: "%d %m",
  dated: "%d %m %y",
  month: "%M %y",
  clock: Clock::Day,
  at: " à ",
  today: "aujourd\u{2019}hui",
  ago: Ago {
    now: "maintenant",
    minutes: ["il y a % minute", "il y a % minutes"],
    hours: ["il y a % heure", "il y a % heures"],
    yesterday: "hier",
    two_days: "avant-hier",
    days: "il y a % jours",
    last_week: "la semaine dernière",
  },
};
const NL: Locale = Locale {
  group: ".",
  point: ',',
  groups_four: true,
  percent: "%",
  none_is_one: false,
  signs: ["€", "£", "US$", "AU$", "NZ$", "JP¥"],
  place: Place::BeforeMinus,
  months: ["januari", "februari", "maart", "april", "mei", "juni", "juli", "augustus", "september", "oktober", "november", "december"],
  short_months: ["jan", "feb", "mrt", "apr", "mei", "jun", "jul", "aug", "sep", "okt", "nov", "dec"],
  weekdays: ["maandag", "dinsdag", "woensdag", "donderdag", "vrijdag", "zaterdag", "zondag"],
  short_weekdays: ["ma", "di", "wo", "do", "vr", "za", "zo"],
  date: "%d %M",
  full: "%d %M %y",
  day: "%W %d %M",
  day_full: "%W %d %M %y",
  short: "%w %d %m",
  brief: "%d %m",
  dated: "%d %m %y",
  month: "%M %y",
  clock: Clock::Day,
  at: " om ",
  today: "vandaag",
  ago: Ago {
    now: "nu",
    minutes: ["% minuut geleden", "% minuten geleden"],
    hours: ["% uur geleden", "% uur geleden"],
    yesterday: "gisteren",
    two_days: "eergisteren",
    days: "% dagen geleden",
    last_week: "vorige week",
  },
};
const PT: Locale = Locale {
  group: ".",
  point: ',',
  groups_four: true,
  percent: "%",
  none_is_one: true,
  signs: ["€", "£", "US$", "AU$", "NZ$", "JP¥"],
  place: Place::Before,
  months: ["janeiro", "fevereiro", "março", "abril", "maio", "junho", "julho", "agosto", "setembro", "outubro", "novembro", "dezembro"],
  short_months: ["jan.", "fev.", "mar.", "abr.", "mai.", "jun.", "jul.", "ago.", "set.", "out.", "nov.", "dez."],
  weekdays: ["segunda-feira", "terça-feira", "quarta-feira", "quinta-feira", "sexta-feira", "sábado", "domingo"],
  short_weekdays: ["seg.", "ter.", "qua.", "qui.", "sex.", "sáb.", "dom."],
  date: "%d de %M",
  full: "%d de %M de %y",
  day: "%W, %d de %M",
  day_full: "%W, %d de %M de %y",
  short: "%w, %d de %m",
  brief: "%d de %m",
  dated: "%d de %m de %y",
  month: "%M de %y",
  clock: Clock::Day,
  at: " às ",
  today: "hoje",
  ago: Ago {
    now: "agora",
    minutes: ["há % minuto", "há % minutos"],
    hours: ["há % hora", "há % horas"],
    yesterday: "ontem",
    two_days: "anteontem",
    days: "há % dias",
    last_week: "semana passada",
  },
};
const PT_PT: Locale = Locale {
  group: "\u{a0}",
  groups_four: false,
  none_is_one: false,
  place: Place::After,
  short_weekdays: ["segunda", "terça", "quarta", "quinta", "sexta", "sábado", "domingo"],
  short: "%w, %d/%n",
  brief: "%d/%n",
  dated: "%d/%n/%y",
  ..PT
};

impl Locale {
  pub(crate) fn of(tag: &str) -> &'static Locale {
    let code = |part: &str| <[u8; 2]>::try_from(part.as_bytes()).unwrap_or_default().map(|b| b.to_ascii_lowercase());
    let (language, rest) = tag.split_once('-').unwrap_or((tag, ""));
    match (&code(language), &code(rest.rsplit('-').next().unwrap_or(""))) {
      (b"de", _) => &DE,
      (b"es", _) => &ES,
      (b"fr", _) => &FR,
      (b"nl", _) => &NL,
      (b"pt", b"pt") => &PT_PT,
      (b"pt", _) => &PT,
      (b"en", b"gb") => &EN_GB,
      (b"en", b"ie") => &EN_IE,
      (b"en", b"us") => &EN_US,
      _ => &EN,
    }
  }
  pub(crate) fn one(&self, n: i64) -> bool {
    n.unsigned_abs() == 1 || n == 0 && self.none_is_one
  }
  pub(crate) fn sign(&self, currency: &str) -> Option<&'static str> {
    let at = ["EUR", "GBP", "USD", "AUD", "NZD", "JPY"].iter().position(|c| *c == currency)?;
    Some(self.signs[at])
  }
  pub(crate) fn write_date(&self, pattern: &str, at: DateTime, o: &mut String) {
    let mut pieces = pattern.split('%');
    o.push_str(pieces.next().unwrap_or(""));
    let (month, weekday) = ((at.month() - 1) as usize, at.weekday().to_monday_zero_offset() as usize);
    for piece in pieces {
      match piece.as_bytes()[0] {
        b'd' => push_u64(at.day() as u64, o),
        b'M' => o.push_str(self.months[month]),
        b'm' => o.push_str(self.short_months[month]),
        b'n' => push_two(at.month(), o),
        b'y' => push_year(at.year(), o),
        b'W' => o.push_str(self.weekdays[weekday]),
        _ => o.push_str(self.short_weekdays[weekday]),
      }
      o.push_str(&piece[1..]);
    }
  }
  pub(crate) fn write_time(&self, hour: i8, minute: i8, o: &mut String) {
    let shown = match (&self.clock, hour) {
      (Clock::Day, h) => h,
      (Clock::Halves(_), 0 | 12) => 12,
      (Clock::Halves(_), h) => h % 12,
    };
    push_u64(shown as u64, o);
    o.push(':');
    push_two(minute, o);
    if let Clock::Halves(halves) = &self.clock {
      o.push_str(halves[usize::from(hour >= 12)]);
    }
  }
  pub(crate) fn write_grouped(&self, n: u64, o: &mut String) {
    if n < if self.groups_four { 1_000 } else { 10_000 } {
      return push_u64(n, o);
    }
    let mut buf = [0u8; 20];
    let digits = digits(n, &mut buf);
    let first = (digits.len() - 1) % 3 + 1;
    o.push_str(&digits[..first]);
    for at in (first..digits.len()).step_by(3) {
      o.push_str(self.group);
      o.push_str(&digits[at..at + 3]);
    }
  }
  pub(crate) fn write_places(&self, n: u64, places: usize, o: &mut String) {
    let (whole, rest) = 10u64.checked_pow(places as u32).map_or((0, n), |unit| (n / unit, n % unit));
    self.write_grouped(whole, o);
    if places > 0 {
      o.push(self.point);
      let from = o.len();
      push_u64(rest, o);
      let short = places - (o.len() - from);
      o.insert_str(from, &"0".repeat(short));
    }
  }
}
