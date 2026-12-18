# MCP

A server-agnostic MCP client: connecting to a server, mapping its tools
onto pi's, and rendering calls and results. `index.ts` is its public
surface and says how a host puts the pieces together. The files here are
the connection, the store and the content utilities; three folders hold
the seams.

A call a connection fault fails says what failed, read from the
failure's code (`fault.ts`), and is asked again where that can't run it
twice (`asked-again.ts`): always where the connection never opened, so
the call was never sent, and where an open connection was lost only for
a tool its server says only reads and its policy, or with none its
name, calls no write. A call that may write is asked no more once it
may have been sent, and a stopped call no more at all.

The folders:

- `frontend/`: the front-end seam, through which a provider shapes,
  confirms and renders one server's tools, registered directly or over
  pi's event bus.
- `render/`: how a call, its result and the list of discoverable tools
  are drawn.
- `surface/`: which of a server's tools pi declares and how (directly,
  on demand, or not at all), the manager that reconciles that with pi,
  and the search and run helpers for tools loaded on demand.
