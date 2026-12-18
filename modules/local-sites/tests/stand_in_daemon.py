"""A stand-in daemon for a page's test, speaking version 1 of the daemon interface.

A page's test runs the real sites' server beside this, in place of the daemon
its feed reads, so the page is read as it will be on the machine without the
daemon or its machine. It answers hello, list, get, watch and health on a unix
socket from records it is handed by kind, and the test moves it as a real
daemon moves: `tell` sends a change to every watch of a kind, `leave` closes
every connection and the socket, as a daemon stopping does, and `start` opens
it again. `withhold` keeps a kind's first answer back until `answer`, as a
node slow to read one kind is, and `cut` closes one kind's watches alone, as a
node dropping them does. `asked` holds what each kind's latest watch asked, so
a test reads what a feed asks its daemon for, and `reads` each list and get it
was asked, in order. It takes a steer, as the node
does, a talk and an answer, as the launcher's daemon does, and an act on the
house (`home`), as net does, and keeps each in `steers`.
docs/daemons.md says what each answer holds.
"""

import json
import socket
import threading
from typing import TYPE_CHECKING, Self

if TYPE_CHECKING:
    from collections.abc import Iterable, Iterator, Mapping
    from pathlib import Path

type Record = dict[str, object]


def standing_in(path: Path, domain: str, reading: Path) -> Iterator[StandIn]:
    """Stand in on `path` with the records by kind `reading` holds, then leave, as a fixture."""
    stand_in = StandIn(path, domain, json.loads(reading.read_text())["kinds"]).start()
    yield stand_in
    stand_in.leave()


class StandIn:
    """A daemon on `path` holding `records` by kind, for as long as a test needs."""

    def __init__(self, path: Path, domain: str, records: Mapping[str, Iterable[Record]]) -> None:
        """Hold the records; nothing listens until `start`."""
        self.path = path
        self.domain = domain
        self.records = {kind: {str(r["key"]): r for r in rs} for kind, rs in records.items()}
        self.lock = threading.Lock()
        self.watches: list[tuple[socket.socket, object, str]] = []
        # The watches of each kind held back, waiting for their first answer.
        self.withheld: dict[str, list[tuple[socket.socket, object]]] = {}
        # What the latest watch of each kind asked, whole, whether it was answered or not.
        self.asked: dict[str, dict[str, object]] = {}
        # Every list and get it was asked, whole but for its id, the earliest first.
        self.reads: list[dict[str, object]] = []
        self.connections: list[socket.socket] = []
        self.server: socket.socket | None = None
        # Every steer, answer or act on the house it was asked, whole but for its id, and why
        # it refuses the next ones, in the words it answers, or None while it takes them as put
        # (a steer on kestrel, an act on the house done).
        self.steers: list[dict[str, object]] = []
        self.refuses: str | None = None

    def start(self) -> Self:
        """Listen on the socket, as the daemon starting does."""
        self.path.unlink(missing_ok=True)
        server = socket.socket(socket.AF_UNIX)
        server.bind(str(self.path))
        server.listen()
        self.server = server
        threading.Thread(target=self._accept, args=(server,), daemon=True).start()
        return self

    def leave(self) -> None:
        """Close every connection and the socket, as the daemon stopping does."""
        with self.lock:
            if self.server is not None:
                self.server.close()
                self.server = None
            for conn in self.connections:
                # A reader's open file holds the socket open past close, so
                # the connection is shut first, which the other end hears.
                conn.shutdown(socket.SHUT_RDWR)
                conn.close()
            self.connections.clear()
            self.watches.clear()
        self.path.unlink(missing_ok=True)

    def tell(self, kind: str, changed: Iterable[Record] = (), gone: Iterable[str] = ()) -> None:
        """Mend the records and tell every watch of `kind` only what moved."""
        changed, gone = list(changed), list(gone)
        with self.lock:
            held = self.records.setdefault(kind, {})
            for change in changed:
                record = held.setdefault(str(change["key"]), {"key": change["key"]})
                for field, value in change.items():
                    if value is None:
                        record.pop(field, None)
                    else:
                        record[field] = value
            for key in gone:
                held.pop(key, None)
            for conn, ask, watched in list(self.watches):
                if watched == kind:
                    self._send(conn, {"id": ask, "changed": changed, "gone": gone})

    def withhold(self, kind: str) -> None:
        """Keep each watch of `kind` from its first answer until `answer` sends it."""
        with self.lock:
            self.withheld.setdefault(kind, [])

    def answer(self, kind: str) -> None:
        """Send each watch of `kind` held back its first answer, and answer the rest at once."""
        with self.lock:
            waiting = self.withheld.pop(kind, [])
            records = list(self.records.get(kind, {}).values())
            for conn, ask in waiting:
                self.watches.append((conn, ask, kind))
                self._send(conn, {"id": ask, "records": records})

    def cut(self, kind: str) -> None:
        """Close each connection watching `kind`, answered or held back, as a node dropping it."""
        with self.lock:
            held = [conn for conn, _ in self.withheld.get(kind, [])]
            watching = [conn for conn, _, watched in self.watches if watched == kind]
            cut = held + watching
            if kind in self.withheld:
                # Still withheld, so the watch asked again is held back as the first was.
                self.withheld[kind] = []
            self.watches = [watch for watch in self.watches if watch[0] not in cut]
            self.connections = [conn for conn in self.connections if conn not in cut]
            for conn in cut:
                conn.shutdown(socket.SHUT_RDWR)
                conn.close()

    def _accept(self, server: socket.socket) -> None:
        while True:
            try:
                conn, _ = server.accept()
            except OSError:
                # The socket was closed by leave, which is how this ends.
                return
            with self.lock:
                self.connections.append(conn)
            threading.Thread(target=self._serve, args=(conn,), daemon=True).start()

    def _serve(self, conn: socket.socket) -> None:
        try:
            for line in conn.makefile(encoding="utf-8"):
                self._answer(conn, json.loads(line))
        except OSError, ValueError:
            # A connection closed under it, by leave or by the server going,
            # ends its thread; nothing is owed to it.
            return

    def _answer(self, conn: socket.socket, ask: dict[str, object]) -> None:
        ask_id, verb, kind = ask.get("id"), ask.get("ask"), str(ask.get("kind"))
        self._keep(ask)
        if verb == "hello":
            kinds: dict[str, dict[str, list[str]]] = {
                k: {"live": [], "deep": []} for k in self.records
            }
            hello = {"version": 1, "domain": self.domain, "state": "answering", "kinds": kinds}
            self._send(conn, {"id": ask_id, **hello})
        elif verb == "health":
            self._send(conn, {"id": ask_id, "state": "answering"})
        elif verb in {"steer", "talk", "answer", "home"}:
            with self.lock:
                self.steers.append({key: said for key, said in ask.items() if key != "id"})
                refuses = self.refuses
            if refuses is None and verb == "home":
                self._send(conn, {"id": ask_id, "done": True})
            elif refuses is None:
                self._send(conn, {"id": ask_id, "steered": {"machine": "kestrel"}})
            else:
                self._send(conn, {"id": ask_id, "error": {"code": "refused", "message": refuses}})
        elif verb == "get":
            self._send(conn, {"id": ask_id, "records": self._named(ask.get("keys"))})
        elif verb in {"list", "watch"} and kind in self.records:
            with self.lock:
                records = list(self.records[kind].values())
                if verb == "watch" and kind in self.withheld:
                    self.withheld[kind].append((conn, ask_id))
                    return
                if verb == "watch":
                    self.watches.append((conn, ask_id, kind))
            self._send(conn, {"id": ask_id, "records": records})
        else:
            refused = {"code": "unknown-kind", "message": f"no {kind} here"}
            self._send(conn, {"id": ask_id, "error": refused})

    def _keep(self, ask: dict[str, object]) -> None:
        """Keep what a watch asked, by its kind, and each list and get, for a test to read."""
        with self.lock:
            if ask.get("ask") == "watch":
                self.asked[str(ask.get("kind"))] = ask
            elif ask.get("ask") in {"list", "get"}:
                self.reads.append({key: said for key, said in ask.items() if key != "id"})

    def _named(self, keys: object) -> list[Record]:
        """Give the records `keys` name, of whatever kind, leaving out a key that names none."""
        with self.lock:
            held = {key: r for records in self.records.values() for key, r in records.items()}
        return [held[key] for key in keys if key in held] if isinstance(keys, list) else []

    def _send(self, conn: socket.socket, answer: Mapping[str, object]) -> None:
        try:
            conn.sendall((json.dumps(answer) + "\n").encode())
        except OSError:
            # A watch whose page has gone is passed over; its thread ends it.
            return
