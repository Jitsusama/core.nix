"""A stand-in for a model's provider: Anthropic's messages API, answering every turn alike.

Run as: stand-in-model.py PORT ASKED. It listens on 127.0.0.1:PORT and answers each POST to
/v1/messages with one short text, streamed as the API streams one where the request asks it
to be, so a pi pointed at it by its models.json ends each turn at once with no key of
anybody's and no network. It writes each request's model and what its messages said to ASKED,
a JSON line each, so a test reads what a session asked without reading the session's own log.
"""

from __future__ import annotations

import json
import sys
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path
from typing import Any

# What every turn is answered with.
ANSWER = "ok"
MESSAGE_ID = "msg_stand_in"


def answered(model: str) -> dict[str, Any]:
    """Give the whole message a request that asks for no stream is answered with."""
    return {
        "id": MESSAGE_ID,
        "type": "message",
        "role": "assistant",
        "model": model,
        "content": [{"type": "text", "text": ANSWER}],
        "stop_reason": "end_turn",
        "stop_sequence": None,
        "usage": {"input_tokens": 1, "output_tokens": 1},
    }


def events(model: str) -> list[tuple[str, dict[str, Any]]]:
    """Give the events a streamed answer is made of, in the order the API sends them."""
    opening = answered(model) | {"content": [], "stop_reason": None}
    opening["usage"] = {"input_tokens": 1, "output_tokens": 0}
    return [
        ("message_start", {"type": "message_start", "message": opening}),
        (
            "content_block_start",
            {
                "type": "content_block_start",
                "index": 0,
                "content_block": {"type": "text", "text": ""},
            },
        ),
        (
            "content_block_delta",
            {
                "type": "content_block_delta",
                "index": 0,
                "delta": {"type": "text_delta", "text": ANSWER},
            },
        ),
        ("content_block_stop", {"type": "content_block_stop", "index": 0}),
        (
            "message_delta",
            {
                "type": "message_delta",
                "delta": {"stop_reason": "end_turn", "stop_sequence": None},
                "usage": {"output_tokens": 1},
            },
        ),
        ("message_stop", {"type": "message_stop"}),
    ]


def said(request: dict[str, Any]) -> str:
    """Give the text of a request's messages, whichever way each one's content is written."""
    texts = []
    for message in request.get("messages") or []:
        content = message.get("content", "")
        if isinstance(content, str):
            texts.append(content)
        else:
            texts += [part.get("text", "") for part in content if isinstance(part, dict)]
    return " ".join(text for text in texts if text)


class Provider(BaseHTTPRequestHandler):
    """Answers each request for a message, and says no to anything else."""

    asked: Path

    def do_POST(self) -> None:  # The name http.server calls for a POST.
        """Answer a request for a message, streamed where it asks."""
        length = int(self.headers.get("content-length", "0"))
        request = json.loads(self.rfile.read(length) or b"{}")
        if not self.path.split("?")[0].endswith("/messages"):
            self.send_error(404, f"the stand-in model answers /v1/messages, not {self.path}")
            return
        model = str(request.get("model", ""))
        with self.asked.open("a") as asked:
            asked.write(json.dumps({"model": model, "said": said(request)}) + "\n")
        if request.get("stream"):
            body = "".join(
                f"event: {name}\ndata: {json.dumps(event)}\n\n" for name, event in events(model)
            ).encode()
            kind = "text/event-stream"
        else:
            body = json.dumps(answered(model)).encode()
            kind = "application/json"
        self.send_response(200)
        self.send_header("content-type", kind)
        self.send_header("content-length", str(len(body)))
        self.end_headers()
        self.wfile.write(body)

    def log_request(self, code: int | str = "-", size: int | str = "-") -> None:
        """Say nothing of each request: what was asked is in the file."""


def main() -> None:
    """Serve until stopped."""
    port, asked = sys.argv[1:]
    Provider.asked = Path(asked)
    ThreadingHTTPServer(("127.0.0.1", int(port)), Provider).serve_forever()


if __name__ == "__main__":
    main()
