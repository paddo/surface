// Prints intl.json: docker run --rm -i node:24-alpine node --input-type=module - < intl.mjs > intl.json
const languages = ["de", "es", "fr", "nl", "pt", "pt-PT", "en-GB", "en-IE", "en-US"];
const same = [
  ["de-DE", "de"],
  ["es-ES", "es"],
  ["fr-FR", "fr"],
  ["nl-NL", "nl"],
  ["nl-BE", "nl"],
  ["pt-BR", "pt"],
];
const moments = Array.from({ length: 28 }, (_, i) => Date.UTC(2026, i % 12, i + 1, i % 24, i * 2));
const date = { day: "numeric", month: "long" };
const time = { hour: "numeric", minute: "2-digit" };
const year = { year: "numeric" };
const looks = {
  date,
  full: { ...date, ...year },
  day: { weekday: "long", ...date },
  dayFull: { weekday: "long", ...date, ...year },
  short: { weekday: "short", day: "numeric", month: "short" },
  brief: { day: "numeric", month: "short" },
  dated: { day: "numeric", month: "short", ...year },
  month: { month: "long", ...year },
  weekday: { weekday: "long" },
  time,
  usual: { ...date, ...time },
  usualFull: { ...date, ...year, ...time },
};
const ago = { minute: [1, 5], hour: [1, 3], day: [1, 2, 3, 6], week: [1] };
const numbers = [0, 7, 999, 1234, 12345, -1234, 1234567, -1234567, Number.MAX_SAFE_INTEGER];
const decimals = [
  [5, 1],
  [12345, 1],
  [-325, 2],
  [1234567, 2],
];
const percents = [0, 5, 25, 100, -3, 1250];
const places = { EUR: 2, GBP: 2, USD: 2, AUD: 2, NZD: 2, JPY: 0, CHF: 2, KWD: 3 };
const minors = [0, 5, 1000, 1050, 123400, 123450, 1234550, -500, -123456789];

const said = (language) => {
  const moment = (options) => new Intl.DateTimeFormat(language, { timeZone: "UTC", ...options });
  const relative = new Intl.RelativeTimeFormat(language, { numeric: "auto" });
  const money = (whole) =>
    Object.entries(places).map(([currency, digits]) => [
      currency,
      minors.map((minor) => {
        const least = whole && minor % 10 ** digits === 0 ? { minimumFractionDigits: 0 } : {};
        return new Intl.NumberFormat(language, { style: "currency", currency, ...least }).format(minor / 10 ** digits);
      }),
    ]);
  const parts = moment(looks.usual).formatToParts(moments[0]);
  const joint = parts[parts.findIndex((part) => part.type === "hour") - 1].value;
  return {
    looks: Object.fromEntries(Object.entries(looks).map(([name, options]) => [name, moments.map((at) => moment(options).format(at))])),
    today: relative.format(0, "day") + joint,
    now: relative.format(0, "second"),
    ago: Object.entries(ago).flatMap(([unit, all]) => all.map((n) => [unit, n, relative.format(-n, unit)])),
    numbers: numbers.map((n) => new Intl.NumberFormat(language).format(n)),
    decimals: decimals.map(([n, digits]) =>
      new Intl.NumberFormat(language, { minimumFractionDigits: digits, maximumFractionDigits: digits }).format(n / 10 ** digits),
    ),
    percents: percents.map((n) => new Intl.NumberFormat(language, { style: "percent" }).format(n / 100)),
    money: Object.fromEntries(money(false)),
    price: Object.fromEntries(money(true)),
    single: [-1, 0, 1, 2, 1e6].map((n) => new Intl.PluralRules(language).select(n) === "one"),
  };
};
const made = `Node ${process.version}, ICU ${process.versions.icu}`;
for (const [region, language] of same)
  if (JSON.stringify(said(region)) !== JSON.stringify(said(language))) throw Error(`${region} is not written as ${language} is`);
const all = languages.map((language) => `${JSON.stringify(language)}: ${JSON.stringify(said(language))}`);
const cases = JSON.stringify({ made, moments: moments.map((at) => at / 1000), numbers, decimals, percents, minors, same });
console.log(`${cases.slice(0, -1)}, "languages": {\n${all.join(",\n")}\n}}`);
