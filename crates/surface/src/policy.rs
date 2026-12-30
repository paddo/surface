use axum::http::HeaderValue;
use serde::{Deserialize, Serialize};
use std::fmt::Write;

#[derive(Deserialize, Serialize, Clone, Debug, Default)]
#[serde(default, deny_unknown_fields)]
struct Listed {
  scripts: Vec<String>,
  styles: Vec<String>,
  images: Vec<String>,
  connections: Vec<String>,
  frames: Vec<String>,
  workers: Vec<String>,
  fonts: Vec<String>,
  trusted_types: Vec<String>,
}

#[derive(Deserialize, Serialize, Clone, Debug, Default)]
#[serde(try_from = "Listed")]
pub struct Policy(Listed);

impl TryFrom<Listed> for Policy {
  type Error = String;
  fn try_from(all: Listed) -> Result<Policy, String> {
    for (name, sources, more) in [
      ("scripts", &all.scripts, &[][..]),
      ("styles", &all.styles, &[]),
      ("images", &all.images, &["data:", "blob:"]),
      ("connections", &all.connections, &["wss://"]),
      ("frames", &all.frames, &[]),
      ("workers", &all.workers, &["blob:"]),
      ("fonts", &all.fonts, &["data:"]),
    ] {
      let known = |s: &str| {
        s.ends_with(':') && more.contains(&s)
          || own(s)
          || s.strip_prefix("https://").is_some_and(elsewhere)
          || more.contains(&"wss://") && s.strip_prefix("wss://").is_some_and(elsewhere)
      };
      if let Some(odd) = sources.iter().find(|s| !known(s)) {
        let more: String = more.iter().map(|m| format!(", `{m}`")).collect();
        return Err(format!(
          "policy: `{odd}` is not a source for `{name}`, which takes an address such as `https://maps.example` or `https://*.maps.example`, a path here such as `/maps/`{more}"
        ));
      }
    }
    let plain = |n: &str| !n.is_empty() && n != "surface" && n.bytes().all(|b| b.is_ascii_alphanumeric() || b"-#=_/@.%".contains(&b));
    if let Some(odd) = all.trusted_types.iter().find(|n| !plain(n)) {
      return Err(format!(
        "policy: `{odd}` is not a name for `trusted_types`, which takes what a script here calls its policy, such as `default`"
      ));
    }
    Ok(Policy(all))
  }
}

fn path(s: &str) -> bool {
  s.bytes().all(|b| b.is_ascii_alphanumeric() || b"/-._~%@+".contains(&b))
}
fn own(source: &str) -> bool {
  source.starts_with('/') && !source.starts_with("//") && path(source)
}
fn elsewhere(rest: &str) -> bool {
  let (at, rest) = rest.split_at(rest.find('/').unwrap_or(rest.len()));
  let (host, port) = at.split_once(':').unwrap_or((at, "443"));
  let named = host.strip_prefix("*.");
  let label =
    |l: &str| !l.is_empty() && !l.starts_with('-') && !l.ends_with('-') && l.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-');
  named.unwrap_or(host).split('.').all(label)
    && named.is_none_or(|n| n.contains('.'))
    && port.bytes().all(|b| b.is_ascii_digit())
    && port.parse::<u16>().is_ok_and(|p| p > 0)
    && path(rest)
}

pub(crate) struct Around<'a> {
  pub(crate) at: &'a str,
  pub(crate) map: &'a str,
  pub(crate) inline: &'a str,
  pub(crate) styles: &'a [String],
  pub(crate) leads: &'a [String],
  pub(crate) connects: &'a [String],
  pub(crate) framed: &'a str,
  pub(crate) frames: bool,
}

impl Policy {
  pub(crate) fn header(&self, a: &Around<'_>) -> String {
    let (at, all) = (a.at, &self.0);
    let listed = |out: &mut String, sources: &[String]| {
      for s in sources {
        out.push(' ');
        out.push_str(if s.starts_with('/') { at } else { "" });
        out.push_str(s);
      }
    };
    let mut out = format!("default-src 'none'; script-src {at}/assets/ 'sha256-{}'{}", a.map, a.inline);
    listed(&mut out, &all.scripts);
    let _ = write!(out, "; style-src {at}/assets/");
    for s in a.styles {
      let _ = write!(out, " {at}{s}");
    }
    listed(&mut out, &all.styles);
    out.push_str("; connect-src 'self'");
    listed(&mut out, &all.connections);
    listed(&mut out, a.connects);
    out.push_str("; manifest-src 'self'; img-src 'self'");
    listed(&mut out, &all.images);
    let _ = write!(out, "; font-src {at}/assets/");
    listed(&mut out, &all.fonts);
    out.push_str("; form-action 'self'");
    listed(&mut out, a.leads);
    out.push_str("; base-uri 'none'");
    if a.frames || !all.frames.is_empty() {
      out.push_str(if a.frames { "; frame-src 'self'" } else { "; frame-src" });
      listed(&mut out, &all.frames);
    }
    if !all.workers.is_empty() {
      let _ = write!(out, "; worker-src {at}/assets/");
      listed(&mut out, &all.workers);
    }
    let _ = write!(out, "; frame-ancestors {}; require-trusted-types-for 'script'; trusted-types surface", a.framed);
    for name in &all.trusted_types {
      let _ = write!(out, " {name}");
    }
    out
  }
}

#[derive(Deserialize, Serialize, Clone, Copy, Debug, Default)]
#[serde(rename_all = "lowercase")]
pub enum Hsts {
  Host,
  Subdomains,
  #[default]
  Preload,
}
impl Hsts {
  pub(crate) fn header(self) -> HeaderValue {
    HeaderValue::from_static(match self {
      Hsts::Host => "max-age=63072000",
      Hsts::Subdomains => "max-age=63072000; includeSubDomains",
      Hsts::Preload => "max-age=63072000; includeSubDomains; preload",
    })
  }
}

#[cfg(test)]
mod tests {
  use super::*;
  use serde_json::json;

  fn header(policy: serde_json::Value) -> String {
    let around = Around {
      at: "https://app.test",
      map: "m",
      inline: " 'sha256-i'",
      styles: &["/brand/".into()],
      leads: &["https://pay.example".into()],
      connects: &["https://api.example".into()],
      framed: "'none'",
      frames: false,
    };
    serde_json::from_value::<Policy>(policy).unwrap().header(&around)
  }

  #[test]
  fn each_list_reaches_its_own_directive() {
    let strict = "default-src 'none'; script-src https://app.test/assets/ 'sha256-m' 'sha256-i'; style-src https://app.test/assets/ https://app.test/brand/; connect-src 'self' https://api.example; manifest-src 'self'; img-src 'self'; font-src https://app.test/assets/; form-action 'self' https://pay.example; base-uri 'none'; frame-ancestors 'none'; require-trusted-types-for 'script'; trusted-types surface";
    assert_eq!(header(json!({})), strict);
    let has = |s: &str| [(s.split(' ').next().unwrap().to_string(), s.to_string())];
    let directives = |h: String| h.split("; ").flat_map(has).collect::<std::collections::BTreeMap<_, _>>();
    for (name, source, changed) in [
      ("scripts", "https://js.example", "script-src https://app.test/assets/ 'sha256-m' 'sha256-i' https://js.example"),
      ("styles", "https://*.css.example", "style-src https://app.test/assets/ https://app.test/brand/ https://*.css.example"),
      ("images", "data:", "img-src 'self' data:"),
      ("connections", "wss://live.example:8443/feed", "connect-src 'self' wss://live.example:8443/feed https://api.example"),
      ("frames", "https://pay.example", "frame-src https://pay.example"),
      ("workers", "blob:", "worker-src https://app.test/assets/ blob:"),
      ("workers", "/maps/worker.js", "worker-src https://app.test/assets/ https://app.test/maps/worker.js"),
      ("fonts", "https://type.example/faces/", "font-src https://app.test/assets/ https://type.example/faces/"),
      ("trusted_types", "default", "trusted-types surface default"),
    ] {
      let mut want = directives(strict.into());
      want.extend(has(changed));
      assert_eq!(directives(header(json!({name: [source]}))), want, "{name}");
    }
  }

  #[test]
  fn a_source_that_would_open_more_than_it_names_is_refused() {
    for odd in [
      "",
      "*",
      "https:",
      "https://",
      "https://*",
      "https://*.example",
      "http://js.example",
      "js.example",
      "'unsafe-inline'",
      "'self'",
      "data:",
      "//js.example",
      "https://js.example; img-src *",
      "https://js.example,https://b.example",
      "https://a@js.example",
      "https://js.example:0",
      "https://js.example:*",
      "https://js.example/a?b",
      "https://js..example",
      "/a b",
      "/a;b",
      "https://js.example\n",
    ] {
      let said = serde_json::from_value::<Policy>(json!({"scripts": [odd]})).unwrap_err().to_string();
      assert!(said.contains("`scripts`"), "{odd}: {said}");
    }
    for (name, odd) in [
      ("connections", "blob:"),
      ("connections", "wss://"),
      ("frames", "wss://live.example"),
      ("trusted_types", "'none'"),
      ("trusted_types", "surface"),
      ("media", "https://a.example"),
    ] {
      assert!(serde_json::from_value::<Policy>(json!({name: [odd]})).is_err(), "{name} {odd}");
    }
  }
}
