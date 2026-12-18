"""The one way out of the network of an act that reaches (system.nix beside this).

Such an act's command runs in a network of its own, where nothing is but a loopback. This is
run twice around it, and joins that network to the machine's for the hosts the act names and
for nothing else.

Outside, as `reach.py --host NAME ... [--holding FD ...] -- WORDS`, it starts WORDS, the fence
and in it this program again, holding each descriptor named of those it was started holding
itself and no other, and takes from that second run a socket listening on the fence's loopback. On
it it answers one ask alone: `CONNECT NAME:443`, for a NAME the act names. It then dials that
host from the machine's own network and carries bytes both ways, reading none of them. Any
other ask is answered 403 and hung up on: another host, another port, a plain request. It
ends as WORDS end, with their status.

Within, as `reach.py --within -- WORDS`, it opens that listening socket at 127.0.0.1:3128,
hands it out over the socket it was started holding, and becomes WORDS, which are told the
address as HTTPS_PROXY and https_proxy. Names are looked up outside, so WORDS need none.

It says nothing of what was asked of it: a host's name comes from whatever page the command
read, and what an act writes goes back to a session.
"""

from __future__ import annotations

import argparse
import asyncio
import contextlib
import os
import socket
import sys
from typing import NoReturn

# The variable the outer run names the inner one's end of their socket pair in.
HANDS = "MYCELIUM_ACT_REACH"
# Where the inner run listens, in the fence's own network: always the same, since nothing
# else is there.
LISTENS = ("127.0.0.1", 3128)
# The one port an act reaches a host on.
PORT = 443
# How long an ask's first lines may take to come, and a host to be dialled.
PATIENCE = 30.0
# The most a carried read holds.
PIECE = 64 * 1024
# How a status reads for words a signal ended.
SIGNALLED = 128
# How many words an ask's first line holds: what is asked, of whom, and by which protocol.
ASKED_IN = 3


def named(ask: bytes, hosts: frozenset[str]) -> str | None:
    """Give the host an ask's first line names where the act reaches it, else nothing."""
    words = ask.split(b"\r\n", 1)[0].decode("ascii", "replace").split(" ")
    if len(words) != ASKED_IN or words[0] != "CONNECT":
        return None
    host, _, port = words[1].rpartition(":")
    return host if port == str(PORT) and host in hosts else None


async def carry(reader: asyncio.StreamReader, writer: asyncio.StreamWriter) -> None:
    """Hand what one end says to the other until it says no more, then say so."""
    with contextlib.suppress(OSError):
        while piece := await reader.read(PIECE):
            writer.write(piece)
            await writer.drain()
        if writer.can_write_eof():
            writer.write_eof()


async def answer(
    hosts: frozenset[str], reader: asyncio.StreamReader, writer: asyncio.StreamWriter
) -> None:
    """Answer one connection from within: joined to a host the act names, or refused."""
    far: asyncio.StreamWriter | None = None
    try:
        async with asyncio.timeout(PATIENCE):
            host = named(await reader.readuntil(b"\r\n\r\n"), hosts)
            if host is None:
                writer.write(b"HTTP/1.1 403 Forbidden\r\n\r\n")
                await writer.drain()
                return
            try:
                near, far = await asyncio.open_connection(host, PORT)
            except OSError:
                writer.write(b"HTTP/1.1 502 Bad Gateway\r\n\r\n")
                await writer.drain()
                return
        writer.write(b"HTTP/1.1 200 Connection established\r\n\r\n")
        await writer.drain()
        await asyncio.gather(carry(reader, far), carry(near, writer))
    except OSError, TimeoutError, asyncio.IncompleteReadError, asyncio.LimitOverrunError:
        pass
    finally:
        for end in (writer, far):
            if end is not None:
                end.close()


async def outside(hosts: frozenset[str], holding: list[int], words: list[str]) -> int:
    """Start the words, answer what they ask of the network, and end with their status."""
    ours, theirs = socket.socketpair()
    with ours, theirs:
        # What is started holds their end by the same number: a
        # descriptor passed on is one it inherits.
        handed = {**os.environ, HANDS: str(theirs.fileno())}
        # Its standard input is this program's own: nothing where the
        # act is fed none, and what its node feeds it where it is.
        started = await asyncio.create_subprocess_exec(
            *words, env=handed, pass_fds=[theirs.fileno(), *holding]
        )
        theirs.close()
        for held in holding:
            os.close(held)
        loop = asyncio.get_running_loop()
        _, sockets, _, _ = await loop.run_in_executor(None, socket.recv_fds, ours, 1, 1)
    if sockets:
        with socket.socket(fileno=sockets[0]) as listening:
            # Never blocking, as a served socket must be.
            listening.settimeout(0)
            serving = await asyncio.start_server(
                lambda reader, writer: answer(hosts, reader, writer), sock=listening
            )
            async with serving:
                status = await started.wait()
    else:
        status = await started.wait()
    return status if status >= 0 else SIGNALLED - status


def within(words: list[str]) -> NoReturn:
    """Open the fence's one way out, hand it to the outer run, and become the words."""
    with (
        socket.socket(fileno=int(os.environ.pop(HANDS))) as outer,
        socket.socket(socket.AF_INET, socket.SOCK_STREAM) as listening,
    ):
        listening.setsockopt(socket.SOL_SOCKET, socket.SO_REUSEADDR, 1)
        listening.bind(LISTENS)
        listening.listen()
        socket.send_fds(outer, [b"."], [listening.fileno()])
    address = f"http://{LISTENS[0]}:{LISTENS[1]}"
    os.environ["HTTPS_PROXY"] = os.environ["https_proxy"] = address
    os.execv(words[0], words)


def main() -> int:
    """Run as the outer or the inner of the two, by what was asked."""
    asked = argparse.ArgumentParser(description=__doc__)
    asked.add_argument("--host", action="append", default=[], help="a host the act reaches")
    asked.add_argument(
        "--holding",
        action="append",
        default=[],
        type=int,
        metavar="FD",
        help="a descriptor open on what the act is told, which what this runs holds too",
    )
    asked.add_argument("--within", action="store_true", help="run inside the fence")
    asked.add_argument("words", nargs="+", help="what to run, after --")
    said = asked.parse_args()
    if said.within:
        within(said.words)
    return asyncio.run(outside(frozenset(said.host), said.holding, said.words))


if __name__ == "__main__":
    sys.exit(main())
