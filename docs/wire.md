# Wire format

What a page and its server say to each other. The browser half is in `crates/surface/runtime/core/`, and the server half in `http/`, `held.rs`, `show.rs` and `live.rs` in `crates/surface/src/`. Both come from one build, so an app never has to write any of this.

## Versions

A page carries the id of its release in `data-build`, and each answer carries one in the `surface-build` header. When they differ, the page loads the next address in full and keeps what was typed. The id covers the runtime, so the format has no version number of its own.

`build/views.json` holds a number for the shape of a build. A program refuses a build made in another shape and asks for `build` to be run again.

## A question

A page asks with `_format=patch` in the address. These headers go with it:

| Header | Holds |
| --- | --- |
| `surface-holds` | What the page has, as `region=drawing` with commas between |
| `idempotency-key` | The name of one attempt to change something. A repeat has the same one |
| `surface-ahead` | `1` when the page is fetched before anyone has pressed its link |

## An answer

An answer is HTML: a row of `<template>` elements, applied in order. `surface-kind` in its headers names the kind of page it is for. A page of another kind has other scripts, so the browser loads the address in full. `surface-language` names the language of the answer, and a link or a refresh that brings another one than `lang` on `<html>` is loaded in full too.

| Attribute | Does |
| --- | --- |
| `data-region="id"` | Changes the element with that id to match the one inside. Focus, scroll and typed text stay |
| `data-into="list" data-at="start"` | Puts what is inside into a list, at `start`, at `end` or before an id. An element that is there already is changed instead |
| `data-into="list" data-at="end" data-move="id"` | Moves an element that is on the page |
| `data-words="id"` | Sets the text of an element |
| `data-gone="id"` | Takes an element off the page |
| `data-title` | Sets the title of the page |
| `data-toast` | Shows a notice |
| `data-open="id"` | Opens a dialog |
| `data-location="/path"` | Goes to an address |
| `data-address="/path"` | Gives the page this address, which the answer already holds the page of |
| `data-by="key"` | Names the attempt this came from, so its guess is taken off |
| `data-follow="/path"` | Starts keeping the page up to date from that address |

A region may also have these:

| Attribute | Holds |
| --- | --- |
| `data-is` | Which drawing this is, for `surface-holds` next time |
| `data-was` | Which drawing the page must hold for this answer to make sense. If it holds another, the page asks again without `surface-holds` |
| `data-holds` | The same as `data-is` for each part inside |

Inside a region with `data-was`, an empty element with `data-same` stands for one that has not changed. It has the `id` or `data-key` of the element it stands for.

## A page with late parts

A part given to `Show::late` comes in the same response as its page, in the markup of [declarative partial updates](https://developer.chrome.com/docs/web-platform/declarative-partial-updates):

```html
<?start name="part-0"><section id="totals" data-from="/totals" data-state="coming">…</section><?end>
…
<div data-island="@surface/arrivals" data-parts="totals" hidden></div>
<script>import("@surface/core")</script><!---->
<template for="part-0"><section id="totals" data-own="/totals">…</section></template><!---->
</body></html>
```

- Each `<template for>` is a child of `<body>`, because a template there can reach the whole page. The empty comment after it tells the scripts that the part is whole.
- A browser with `<template for>` puts the part in its place as it reads it. In any other, `arrivals.ts` applies the template as a patch to the element with that `id`. It does the same for a part whose place was drawn again before it came.
- `data-state` is `coming` until the part is there and `failed` if it did not come. `data-own` is the address the part stands for, so drawing the page again leaves it as it is.
- The policy allows the inline script by its hash. A module script would wait for the last part.
- The page is sent with `x-accel-buffering: no`, and compression is flushed after each part.

## A drawing

A drawing is written as a fingerprint. For a part of a page made with `ask.show`, a receipt follows it: what the part was given, when it was read, when it stops being right, whether that depends on hearing of changes, and the topics it read. The pieces have `~` between them. The server checks a receipt against the changes it has heard of. A receipt gives nobody access to anything, because the handler runs as it would for any request.

## Status

| Status | Means |
| --- | --- |
| 200 | The answer applies. An empty one means that nothing has changed |
| 304 | The browser has this answer already, by its `ETag` |
| 401 | Nobody is signed in. A move to another page loads it in full, and anything else shows this answer and stays |
| 422 | The form was wrong. The answer applies, and the first field at fault takes the focus |

## The live address

`/surface/live?of=<address>&holds=<drawings>` is an event stream for pages built with `ask.show(...).live()`.

| Event | Holds |
| --- | --- |
| `build` | The id of the release that is answering, as the first event |
| No name | An answer, as above |
| `over` | Nothing. The page has gone or the reader may no longer see it |

An element with `stream="<address>"` opens an event stream backed by a `Feed` (`stream.ts`). Each delivery carries an `id:` cursor so reconnecting sends `Last-Event-ID` and receives missed events. If the cursor is older than the feed's ring buffer, the server sends `event: again` and the page reloads its regions.

A comment is sent after 20 quiet seconds. A stream ends after about ten minutes, and the page opens another.

## Browser events, attributes and cookies

| Name | Does |
| --- | --- |
| `surface:filled` | Fires on a region element after a patch updates it |
| `surface:shown` | Fires on the document after a patch or live update applies |
| `surface:settled` | Fires on a form when a save or draft finishes, with `{ saved, draft, by }` in `detail` |
| `surface:want` | Fires on the trigger element from `overlay.ts` so `later.ts` fetches and fills the overlay's `from` address |
| `data-native` | On an `<a href>` link or `<form>`, lets the browser navigate or submit natively without fetching a patch |
| `surface-zone` | Cookie holding the browser's IANA time zone name |
| `surface-mine` (`surface-mine-<mount>`) | `HttpOnly` cookie set for 60 seconds after `ask.changed(...)` so the writer's next requests bypass stale cached reads across copies (named `surface-mine-<mount>` under `Sites`) |
