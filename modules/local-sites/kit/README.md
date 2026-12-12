# The Live Sites' Kit

What every live local site shares, in TypeScript for the browser, built
and tested by [`site.nix`][site] and served at `/local-sites/kit/`, where
a site's compiled imports land.

| File          | What it holds                                                 |
| ------------- | ------------------------------------------------------------- |
| `ask.ts`      | a look read for its ask row, and the answers it may send      |
| `borrowed.ts` | the closed alphabet a choice is trusted in, and its widths    |
| `cell.ts`     | a cell's link to the launcher, and the cell a link names      |
| `document.ts` | a document's parts, its keys and its switch, wired on load    |
| `feed.ts`     | a watch of a daemon's feed: connecting, live, stale or broken |
| `fold.ts`     | a long list folded to seven rows, how many more, what's unlisted |
| `home.ts`     | the home's cursor over the sites, its keys and its switch     |
| `keyed.ts`    | a list drawn by record key, so an update touches only its rows |
| `known.ts`    | how a keyed list knows a focused control again in its new drawing |
| `keys.ts`     | the keys a page answers, and its list of them on `?` and F1   |
| `outline.ts`  | an outline's rows: each found, the cursor's marked, one opening in place |
| `records.ts`  | a daemon's records, held as its watch tells them              |
| `status.ts`   | the line saying how live a page is and since when             |
| `steps.ts`    | stepping a cursor, gg's two presses and keys pressed by tap   |
| `theme.ts`    | the theme switch, on real radios, and the look it keeps       |
| `walk.ts`     | an outline's walk: its cursor, what is open, each step, its keys |
| `switch.css`  | the switch's styles                                           |
| `head.css`    | the first head a page opens with                              |
| `quiet-head.css` | the head a redrawn page opens with, and its foot           |
| `panel.css`   | what both end with: the keys' list and an empty place's words |
| `sprig.svg`   | the sprig the redrawn head masks a way home and a cursor with |
| `ask.css`     | the ask row's styles                                          |
| `tests/`      | each of them tried against a stand-in socket and clock        |

The `tests/` folder holds a test for each script but `theme.ts` and
`home.ts`, which have none yet, and `known.ts`, which keyed's focus cases
(`keyed-focus.test.ts`, and `keyed-form.test.ts` for forms) try through the
list, drawn by `focused.ts` in `rows.ts`'s list; and the stand-ins they share,
`stand-in.ts` for a feed's socket and `hands.ts` for a clock moved by hand.
`outline.test.ts` and `walk.test.ts` share `outlined.ts`, an outline's rows and
a window standing in for a page's. Node runs them as the kit builds.

The kit is typechecked with `noPropertyAccessFromIndexSignature`, so a field
a record may lack is read as `record["field"]` and only a declared one as
`record.field`. A site extending its `tsconfig.json` takes the flag too.

[site]: ../site.nix
