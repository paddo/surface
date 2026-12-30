const tag = document.documentElement.lang;
export const lang = /^pt-(.*-)?pt$/i.test(tag) ? "pt-PT" : (/^(de|es|fr|nl|pt)(?=-|$)/i.exec(tag)?.[0] ?? "en");
