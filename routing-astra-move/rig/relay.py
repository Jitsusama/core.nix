#!/usr/bin/env python3
"""Carry the model relay across a sealed run's wall, and nothing else.

  relay.py out <socket>    outside the seal: a Unix socket whose every connection goes to 127.0.0.1:7427
  relay.py in <socket>     inside it (a network of its own): 127.0.0.1:7427 goes to the Unix socket

A sealed run has no network but its own loopback, so the relay is the one thing it reaches.
"""
import asyncio
import os
import sys


async def pipe(reader, writer):
    try:
        while True:
            data = await reader.read(65536)
            if not data:
                break
            writer.write(data)
            await writer.drain()
    except (ConnectionError, asyncio.CancelledError):
        pass
    finally:
        try:
            writer.close()
        except Exception:  # noqa: BLE001
            pass


async def main():
    mode, sock = sys.argv[1], sys.argv[2]

    async def serve(reader, writer):
        try:
            if mode == "out":
                r2, w2 = await asyncio.open_connection("127.0.0.1", 7427)
            else:
                r2, w2 = await asyncio.open_unix_connection(sock)
        except OSError:
            writer.close()
            return
        await asyncio.gather(pipe(reader, w2), pipe(r2, writer))

    if mode == "out":
        if os.path.exists(sock):
            os.unlink(sock)
        server = await asyncio.start_unix_server(serve, sock)
    else:
        server = await asyncio.start_server(serve, "127.0.0.1", 7427)
    async with server:
        await server.serve_forever()


asyncio.run(main())
