---
group: Status and messages
when: one part of a page that is much slower than the rest
---
## Choose something else
- A page that is slow as a whole: make its reads faster, or do them together.
- The next rows of a list: `<More>`.

## Notes
- The page arrives without waiting for it. If it fails, it says so and offers another try.
- `from` answers with a region that has the same `id`.
- A handler that gives the part to `ask.show(…).late("totals", …)` sends it in the same response as the page. `from` is then for trying again.
- Put the shape of what is coming inside it, so nothing moves when it arrives.
