# Meld logo assets

The default lockup is `logo-meld-laravel.svg` in light ink and
`logo-meld-laravel-dark.svg` in dark ink. The README at the repository root uses these two files.

## The melted Laravel version

Meld started as Laravel heated until some of it spilled. Look at the wordmark: the `l` in `meld`
is gone. In its place sits the Laravel mark, enlarged and sunk a little below the baseline, with
its pointed bottom hanging lower than the other letters, like a drip that ran off the line.
The web parts spilled away first (routes, sessions, Inertia, the server entry point). What stayed
solid runs beyond the web: console commands, queues, schedules, events, and jobs.

If you want to build a website, do not use this. Use Laravel itself. Meld is the part that
remained in the pot after the web melted off.

## Default combined lockup construction

- Canvas: 520 × 200 (`viewBox="0 0 520 200"`), the same canvas as the original meld lockup.
- Top dot: centre (260.00, 47.75), radius 4.5, fill `#7FA6C9` in light ink and `#8FB7D8` in dark ink.
- Wordmark ink: `#1F2A44` in light ink and `#EEF2F8` in dark ink. The `m` path and the dot are
  unshifted DNA originals from `logo-lockup.svg` and `logo-lockup-dark.svg`.
- The `l` path is omitted. The Laravel mark (official `laravel/art` logo-mark, fill `#FF2D20`)
  replaces it at uniform scale 0.26: ink 70.460 × 72.544 at x 291.486–361.946, y 79.259–151.803.
  Its ink vertical centre (y 115.531) matches the `m`/`e` ink centre, and its top sits almost at
  the `d` ascender top (79.024).
- `e` is shifted +0.809 and `d` +52.554 from their original positions so the mean inter-letter ink
  gaps over the x-height band (y 94–136) are equal at 17.000 for `m`–`e`, `e`–L, and L–`d`.
- There is no separator dot and no caption in the default lockup.
- This design (former preview variant B2) became the default by operator decision on 2026-12-17.

## Files in this folder

| File | Use |
| --- | --- |
| `logo-meld-laravel.svg` | Default combined lockup, light ink |
| `logo-meld-laravel-dark.svg` | Default combined lockup, dark ink |
| `logo-lockup.svg` / `logo-lockup-dark.svg` | Meld wordmark alone, light and dark |
| `logo.svg` / `logo-dark.svg` | Meld wordmark alone, light and dark |
| `logo-mark.svg` / `logo-mark-dark.svg` | Lowercase `m` mark with the dot, light and dark |
| `app-icon.svg` | `m` mark on a navy rounded tile |
| `review.html` | Visual review page for the whole set |

## Usage notes

Use the combined lockup where the README header goes. At very small widths the replaced `l` gets
hard to read, so below roughly 180 px wide, use `logo-mark.svg` or `logo-lockup.svg` instead.

Preview the set locally with:

```sh
cd assets && python3 -m http.server 4173
```

Then open `http://127.0.0.1:4173/review.html`. The preview page is for review. It counts as final
only where the operator has confirmed it, as with the combined lockup above.
