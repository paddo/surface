import { on, patch } from "./shared/dom.ts";

let resting = 0;
let near: Element | null = null;
const go = ({ target, type }: Event) => {
  const link = target instanceof Element ? target.closest<HTMLAnchorElement>("a[href]") : null;
  // A press moves the focus too, after the pointer has asked.
  if (type === "focusin" && (link === near || !link?.matches(":focus-visible"))) return;
  near = link;
  clearTimeout(resting);
  if (
    type === "click" ||
    !link ||
    link.origin !== location.origin ||
    link.target ||
    link.matches("[download],[data-native]") ||
    link.href.split("#")[0] === location.href.split("#")[0]
  )
    return;
  resting = setTimeout(() => patch().then((m) => m.ahead(link.href)), type === "pointerdown" ? 0 : 80);
};
on("pointerover pointerdown focusin click", go, { passive: true });
