use serde_json::Value;
use std::collections::HashMap;
use surface_view::{
  Moment, Money,
  reader::{Look, Reader},
};

#[derive(serde::Deserialize)]
struct Said {
  moments: Vec<i64>,
  numbers: Vec<i64>,
  decimals: Vec<(i64, u8)>,
  percents: Vec<i64>,
  minors: Vec<i64>,
  same: Vec<(String, String)>,
  languages: HashMap<String, HashMap<String, Value>>,
}

fn reader(language: &str, now: i64) -> Reader {
  Reader::new(language, "UTC", Some("UTC"), Moment(now))
}
fn list(v: &Value) -> Vec<&str> {
  v.as_array().unwrap().iter().map(|x| x.as_str().unwrap()).collect()
}

#[test]
fn each_language_is_written_as_intl_writes_it() {
  let all: Said = serde_json::from_str(include_str!("intl.json")).unwrap();
  let regions = all.same.iter().map(|(region, language)| (region, &all.languages[language]));
  for (language, said) in all.languages.iter().chain(regions) {
    let (first, day) = (all.moments[0], 86_400);
    let (this_year, next_year) = (reader(language, first + 364 * day), reader(language, first + 365 * day));
    for (name, look, r) in [
      ("date", Look::Date, &this_year),
      ("full", Look::Date, &next_year),
      ("full", Look::Full, &this_year),
      ("day", Look::Day, &this_year),
      ("dayFull", Look::Day, &next_year),
      ("short", Look::Short, &this_year),
      ("brief", Look::Brief, &next_year),
      ("dated", Look::Dated, &this_year),
      ("month", Look::Month, &this_year),
      ("weekday", Look::Weekday, &this_year),
      ("time", Look::Time, &this_year),
      ("usual", Look::Usual, &this_year),
      ("usualFull", Look::Usual, &next_year),
    ] {
      let got: Vec<String> = all.moments.iter().map(|m| r.moment(Moment(*m), look)).collect();
      assert_eq!(got, list(&said["looks"][name]), "{language} {name}");
    }
    let r = reader(language, first + day / 2);
    let today = format!("{}{}", said["today"].as_str().unwrap(), r.moment(Moment(first), Look::Time));
    assert_eq!(r.moment(Moment(first), Look::Usual), today, "{language} today");
    assert_eq!(r.moment(r.now, Look::Ago), said["now"].as_str().unwrap(), "{language} now");
    for ago in said["ago"].as_array().unwrap() {
      let long = match ago[0].as_str().unwrap() {
        "minute" => 60,
        "hour" => 3_600,
        "day" => day,
        _ => 7 * day,
      };
      let at = Moment(r.now.0 - ago[1].as_i64().unwrap() * long);
      assert_eq!(r.moment(at, Look::Ago), ago[2].as_str().unwrap(), "{language}");
    }
    let numbers: Vec<String> = all.numbers.iter().map(|n| r.number(*n)).collect();
    assert_eq!(numbers, list(&said["numbers"]), "{language}");
    let decimals: Vec<String> = all.decimals.iter().map(|(n, places)| r.decimal(*n, *places)).collect();
    assert_eq!(decimals, list(&said["decimals"]), "{language}");
    let percents: Vec<String> = all.percents.iter().map(|n| r.percent(*n)).collect();
    assert_eq!(percents, list(&said["percents"]), "{language}");
    for (form, write) in [("money", Reader::money as fn(&Reader, &Money) -> String), ("price", Reader::price)] {
      for (currency, want) in said[form].as_object().unwrap() {
        let got: Vec<String> = all.minors.iter().map(|m| write(&r, &Money { minor: *m, currency: currency.clone() })).collect();
        assert_eq!(got, list(want), "{language} {form}");
      }
    }
    let single = [-1, 0, 1, 2, 1_000_000].map(|n| r.count(n, "one", "many").ends_with("one"));
    assert_eq!(Value::from(single.to_vec()), said["single"], "{language}");
  }
}
