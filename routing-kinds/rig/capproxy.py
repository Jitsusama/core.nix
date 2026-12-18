#!/usr/bin/env python3
"""A pass-through in front of the model lend that keeps each request's body.

  capproxy.py <port> <folder>

Every POST is written to <folder>/<n>-<path>.json and passed on to the lend at
127.0.0.1:7427; the answer is streamed back as it comes. Used once per model to
read the system text and tool declarations a dressed pi session really sends.
"""
import http.client, http.server, itertools, json, sys, threading
PORT, OUT = int(sys.argv[1]), sys.argv[2]
count = itertools.count(1)
class H(http.server.BaseHTTPRequestHandler):
    protocol_version = "HTTP/1.1"
    def log_message(self, *a): pass
    def _pass(self, method):
        body = self.rfile.read(int(self.headers.get("content-length") or 0)) if method == "POST" else None
        if body:
            n = next(count)
            name = f"{OUT}/{n:03d}-{self.path.strip('/').replace('/', '_')[:60]}.json"
            open(name, "wb").write(body)
            open(name + ".headers", "w").write(json.dumps(dict(self.headers.items()), indent=1))
        conn = http.client.HTTPConnection("127.0.0.1", 7427, timeout=1800)
        heads = {k: v for k, v in self.headers.items() if k.lower() not in ("host", "accept-encoding")}
        conn.request(method, self.path, body, heads)
        resp = conn.getresponse()
        self.send_response(resp.status)
        for k, v in resp.getheaders():
            if k.lower() not in ("transfer-encoding", "content-length", "connection"):
                self.send_header(k, v)
        self.send_header("connection", "close")
        self.end_headers()
        while True:
            chunk = resp.read1(65536)
            if not chunk: break
            self.wfile.write(chunk); self.wfile.flush()
        self.close_connection = True
    def do_POST(self): self._pass("POST")
    def do_GET(self): self._pass("GET")
http.server.ThreadingHTTPServer(("127.0.0.1", PORT), H).serve_forever()
