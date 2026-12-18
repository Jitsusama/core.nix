#!/usr/bin/env python3
"""A tap between a private pi and this machine's model lend.

It listens on 127.0.0.1:<port>, writes each request's body to
<out>/<n>.request.json and the answer's bytes to <out>/<n>.response, and
passes both through unchanged to the lend at 127.0.0.1:7427, streaming.
Nothing is changed on the way, so the run costs and behaves as it would
without the tap; the files say what a start really sends.

Usage: tap.py <port> <out-folder>
"""
import http.client
import itertools
import sys
import threading
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path

UPSTREAM = ("127.0.0.1", 7427)
port, out = int(sys.argv[1]), Path(sys.argv[2])
out.mkdir(parents=True, exist_ok=True)
count = itertools.count(1)
lock = threading.Lock()


class Tap(BaseHTTPRequestHandler):
    protocol_version = "HTTP/1.1"

    def log_message(self, *args):
        pass

    def _pass(self):
        with lock:
            n = next(count)
        length = int(self.headers.get("content-length") or 0)
        body = self.rfile.read(length) if length else b""
        (out / f"{n:04d}.request.json").write_bytes(body)
        (out / f"{n:04d}.path").write_text(f"{self.command} {self.path}\n")
        upstream = http.client.HTTPConnection(*UPSTREAM, timeout=900)
        headers = {k: v for k, v in self.headers.items() if k.lower() not in ("host", "connection")}
        upstream.request(self.command, self.path, body=body or None, headers=headers)
        answer = upstream.getresponse()
        self.send_response(answer.status)
        for key, value in answer.getheaders():
            if key.lower() in ("transfer-encoding", "connection", "content-length"):
                continue
            self.send_header(key, value)
        self.send_header("Transfer-Encoding", "chunked")
        self.send_header("Connection", "close")
        self.end_headers()
        with open(out / f"{n:04d}.response", "wb") as kept:
            while True:
                piece = answer.read1(65536)
                if not piece:
                    break
                kept.write(piece)
                self.wfile.write(f"{len(piece):x}\r\n".encode() + piece + b"\r\n")
                self.wfile.flush()
        self.wfile.write(b"0\r\n\r\n")
        self.wfile.flush()
        upstream.close()
        self.close_connection = True

    do_POST = do_GET = _pass


ThreadingHTTPServer(("127.0.0.1", port), Tap).serve_forever()
