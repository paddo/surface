import { scan } from "@surface/core";
import { apply } from "@surface/patch";

const doc = document;
// Browsers leave a page `loading` when its connection is lost. This MUST be longer than the server gives a part.
const LOST = 35_000;
const coming = (el?: HTMLElement | null) => el?.dataset.state === "coming";

// The HTML parser puts a part in its place itself where `<template for>` is supported.
// Elsewhere, and where the page was drawn again before the part came, the template stays in the body.
const placeLeft = (left: Set<string>, over: boolean) => {
  for (const template of doc.querySelectorAll<HTMLTemplateElement>("body > template[for]")) {
    if (!over && !template.nextSibling) continue;
    template.remove();
    const part = template.content.firstElementChild as HTMLElement;
    const at = doc.getElementById(part.id);
    if (!at || !coming(at) || at.dataset.from !== (part.dataset.own ?? part.dataset.from)) continue;
    left.delete(part.id);
    delete at.dataset.state;
    apply(`<template data-region="${part.id}">${template.innerHTML}</template>`);
  }
};

export const mount = (el: HTMLElement) => {
  const left = new Set(el.dataset.parts!.split(" "));
  const look = (lost = false) => {
    const over = doc.readyState !== "loading";
    placeLeft(left, over);
    const arrived: HTMLElement[] = [];
    for (const id of left) {
      const at = doc.getElementById(id);
      if (!at || (coming(at) && !over && !lost)) continue;
      left.delete(id);
      if (coming(at)) at.dataset.state = "failed";
      else arrived.push(at);
    }
    if (over) observer.disconnect();
    scan();
    if (!arrived.length && !over) return;
    for (const at of arrived) at.dispatchEvent(new Event("surface:filled"));
    doc.dispatchEvent(new Event("surface:shown"));
  };
  const observer = new MutationObserver(() => look());
  observer.observe(doc.body, { childList: true });
  doc.addEventListener("DOMContentLoaded", () => look(), { once: true });
  setTimeout(look, LOST, true);
  look();
};
