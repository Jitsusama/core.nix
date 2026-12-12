# The Live Sites' Kit's Tests

Each `*.test.ts` proves one of the kit's scripts against a stand-in socket
(`stand-in.ts`), a clock moved by hand (`hands.ts`) and a list of rows that
takes focus as a page's does (`rows.ts`), which `keyed`'s drawing and focus
tests share, and an outline's rows in a window (`outlined.ts`), which the
outline's and its walk's share: each row answers a selector as a browser's
does, for the few forms the kit asks in, and refuses any other. The walk is
tried on a page standing in for one drawn as an outline (`walked.ts`), the
steps a reader takes in `walk.test.ts` and what a drawing does in
`walk-drawing.test.ts`. Node runs them as the kit builds, which is the
`local-sites-kit-holds` check.
