"""One call to a model, by any of three makers' own shapes, with what it used and how long.

Every call streams, so the time to the answer's first token is read beside the whole. Tokens
come back in one shape whatever the maker: fresh input, output, cache read and cache write,
each counted apart, since each is priced apart. The time is the call's own, from the request
to the last byte of its answer. A call that fails is tried again twice, and then it is an
answer with an error and no text, which a run sets aside rather than counts.
"""

from __future__ import annotations

import dataclasses
import hashlib
import http.client
import json
import os
import time
import urllib.parse
from dataclasses import dataclass, field
from typing import TYPE_CHECKING

import trial_queue as queue

if TYPE_CHECKING:
    from collections.abc import Callable, Iterator

    from trial_folder import Model

# How long one call may take to answer, thinking included.
PATIENCE_SECONDS = 1800
TRIES = 3
ANSWERED = 200
# A call refused for what it sent is refused again however often it is sent, but for these two:
# the endpoint was too slow to take it, or is asking for a pause.
REFUSED = range(400, 500)
WORTH_ANOTHER_TRY = (408, 429)
# How each maker says an answer ended because it was whole.
WHOLE = {"end_turn", "stop_sequence", "completed", "STOP"}


class RefusedError(RuntimeError):
    """A call the endpoint refused for what it was sent, which trying again can't cure."""


@dataclass(frozen=True)
class Call:
    """What one call sends: the model, what it holds, the line put to it and how hard it thinks."""

    model: Model
    system: str
    user: str
    effort: str
    max_tokens: int
    cache: bool = False
    # Settings laid over what the call sends by itself, as the arm gave them.
    request: dict[str, object] = field(default_factory=dict)
    # The turns that went before its line, each what was put and what was answered: none
    # for a call that opens what it is part of.
    earlier: tuple[tuple[str, str], ...] = ()

    def turns(self, answered: str) -> list[tuple[str, str]]:
        """Give every turn the call sends, in order: who speaks, by this name, and what."""
        said = [turn for put, got in self.earlier for turn in (("user", put), (answered, got))]
        return [*said, ("user", self.user)]


@dataclass
class Answer:
    """What one call gave back: its text, its tokens, its own time, or why it failed."""

    text: str = ""
    usage: dict[str, int] = field(
        default_factory=lambda: dict.fromkeys(
            ("input", "output", "cache_read", "cache_write", "reasoning"), 0
        )
    )
    model_seconds: float = 0.0
    first_token_seconds: float | None = None
    error: str | None = None
    tries: int = 1
    # How the maker said the answer ended, in its own word: empty until its closing event.
    ended: str = ""

    def cut_short(self) -> str | None:
        """Say why the answer isn't whole, or nothing where its maker ended it as finished."""
        if self.ended in WHOLE:
            return None
        return f"it was cut off before it ended ({self.ended}): its limit of tokens may be too low"


def at(held: object, *keys: str) -> object:
    """Give what sits under these keys, one inside the next, or nothing where one is missing."""
    for key in keys:
        if not isinstance(held, dict):
            return None
        held = held.get(key)
    return held


def count(held: object) -> int:
    """Give a count of tokens as a whole number, none where the maker said nothing."""
    return held if isinstance(held, int) else 0


def _laid_over(body: dict[str, object], over: dict[str, object]) -> dict[str, object]:
    """Lay an arm's own settings over a call's body, a table inside a table key by key."""
    laid = dict(body)
    for name, value in over.items():
        under = laid.get(name)
        if isinstance(value, dict) and isinstance(under, dict):
            laid[name] = _laid_over(under, value)
        else:
            laid[name] = value
    return laid


def _events(call: Call, body: dict[str, object], headers: dict[str, str]) -> Iterator[object]:
    """Send the call and give each event of its stream as it arrives."""
    body = _laid_over(body, call.request)
    url = urllib.parse.urlsplit(call.model.url.replace("{id}", call.model.ident))
    secure = url.scheme == "https"
    connection = (http.client.HTTPSConnection if secure else http.client.HTTPConnection)(
        url.netloc, timeout=PATIENCE_SECONDS
    )
    try:
        path = url.path + (f"?{url.query}" if url.query else "")
        sent = {"content-type": "application/json", **headers}
        connection.request("POST", path, json.dumps(body), sent)
        response = connection.getresponse()
        if response.status != ANSWERED:
            said = response.read()[:2000].decode(errors="replace")
            why = f"{response.status}: {said}"
            if response.status in REFUSED and response.status not in WORTH_ANOTHER_TRY:
                raise RefusedError(why)
            raise RuntimeError(why)
        for raw in response:
            line = raw.decode(errors="replace").strip()
            if line.startswith("data:") and line[5:].strip() not in {"", "[DONE]"}:
                try:
                    yield json.loads(line[5:])
                except json.JSONDecodeError:
                    # A stream's line that isn't an event carries nothing to count.
                    continue
    finally:
        connection.close()


def _key(call: Call) -> str:
    """Give the key the endpoint wants, read from the variable the model names, if it names one."""
    return os.environ.get(call.model.key_env, "") if call.model.key_env else ""


def _closed(answer: Answer) -> None:
    """Refuse a stream that stopped before its maker said how the answer ended."""
    if not answer.ended:
        why = "the stream stopped before its closing event"
        raise RuntimeError(why)


def _anthropic(call: Call, answer: Answer, began: float) -> None:
    """Ask by Anthropic's messages API."""
    block: dict[str, object] = {"type": "text", "text": call.system}
    if call.cache:
        block["cache_control"] = {"type": "ephemeral"}
    body: dict[str, object] = {
        "model": call.model.ident,
        "max_tokens": call.max_tokens,
        "stream": True,
        # A call that holds nothing before its line sends no system text, which is refused empty.
        **({"system": [block]} if call.system else {}),
        "messages": [{"role": who, "content": said} for who, said in call.turns("assistant")],
        "thinking": {"type": "adaptive"},
        "output_config": {"effort": call.effort},
    }
    headers = {"anthropic-version": "2023-06-01"}
    if _key(call):
        headers["x-api-key"] = _key(call)
    for event in _events(call, body, headers):
        kind = at(event, "type")
        if kind == "message_start":
            usage = at(event, "message", "usage")
            answer.usage["input"] = count(at(usage, "input_tokens"))
            answer.usage["cache_read"] = count(at(usage, "cache_read_input_tokens"))
            answer.usage["cache_write"] = count(at(usage, "cache_creation_input_tokens"))
        elif kind == "content_block_delta" and at(event, "delta", "type") == "text_delta":
            _heard(answer, at(event, "delta", "text"), began)
        elif kind == "message_delta":
            usage = at(event, "usage")
            answer.usage["output"] = count(at(usage, "output_tokens")) or answer.usage["output"]
            thought = count(at(usage, "output_tokens_details", "thinking_tokens"))
            answer.usage["reasoning"] = thought or answer.usage["reasoning"]
            answer.ended = str(at(event, "delta", "stop_reason") or answer.ended)
        elif kind == "error":
            raise RuntimeError(json.dumps(event)[:1000])
    _closed(answer)


def _openai(call: Call, answer: Answer, began: float) -> None:
    """Ask by OpenAI's responses API, the system text as a developer message its cache can hold."""
    body: dict[str, object] = {
        "model": call.model.ident,
        "stream": True,
        "input": [
            *([{"role": "developer", "content": call.system}] if call.system else []),
            *({"role": who, "content": said} for who, said in call.turns("assistant")),
        ],
        "reasoning": {"effort": call.effort},
        "max_output_tokens": call.max_tokens,
        "store": False,
    }
    if call.cache and call.system:
        # Without a key of its own a repeated system text is read from no cache.
        body["prompt_cache_key"] = "trial-" + hashlib.sha256(call.system.encode()).hexdigest()[:24]
    headers = {"authorization": f"Bearer {_key(call)}"} if _key(call) else {}
    for event in _events(call, body, headers):
        kind = at(event, "type")
        if kind == "response.output_text.delta":
            _heard(answer, at(event, "delta"), began)
        elif kind in {"response.completed", "response.incomplete"}:
            usage = at(event, "response", "usage")
            read = count(at(usage, "input_tokens_details", "cached_tokens"))
            written = count(at(usage, "input_tokens_details", "cache_write_tokens"))
            answer.usage["cache_read"] = read
            answer.usage["cache_write"] = written
            answer.usage["input"] = count(at(usage, "input_tokens")) - read - written
            answer.usage["output"] = count(at(usage, "output_tokens"))
            answer.usage["reasoning"] = count(
                at(usage, "output_tokens_details", "reasoning_tokens")
            )
            cut = at(event, "response", "incomplete_details", "reason") or "incomplete"
            answer.ended = "completed" if kind == "response.completed" else str(cut)
        elif kind in {"response.failed", "error"}:
            raise RuntimeError(json.dumps(event)[:1000])
    _closed(answer)


def _google(call: Call, answer: Answer, began: float) -> None:
    """Ask by Google's generate-content API, whose thinking is counted as output."""
    body: dict[str, object] = {
        **({"systemInstruction": {"parts": [{"text": call.system}]}} if call.system else {}),
        "contents": [{"role": who, "parts": [{"text": said}]} for who, said in call.turns("model")],
        "generationConfig": {
            "maxOutputTokens": call.max_tokens,
            "thinkingConfig": {"thinkingLevel": call.effort},
        },
    }
    headers = {"x-goog-api-key": _key(call)} if _key(call) else {}
    for event in _events(call, body, headers):
        if at(event, "error") is not None:
            raise RuntimeError(json.dumps(event)[:1000])
        candidates = at(event, "candidates")
        for candidate in candidates if isinstance(candidates, list) else []:
            parts = at(candidate, "content", "parts")
            for part in parts if isinstance(parts, list) else []:
                if at(part, "text") and not at(part, "thought"):
                    _heard(answer, at(part, "text"), began)
            answer.ended = str(at(candidate, "finishReason") or answer.ended)
        usage = at(event, "usageMetadata")
        if usage is not None:
            read = count(at(usage, "cachedContentTokenCount"))
            thought = count(at(usage, "thoughtsTokenCount"))
            answer.usage["cache_read"] = read
            answer.usage["input"] = count(at(usage, "promptTokenCount")) - read
            answer.usage["reasoning"] = thought
            answer.usage["output"] = count(at(usage, "candidatesTokenCount")) + thought
    _closed(answer)


def _heard(answer: Answer, text: object, began: float) -> None:
    """Take a piece of the answer's text, marking when its first arrived."""
    if not isinstance(text, str):
        return
    if answer.first_token_seconds is None:
        answer.first_token_seconds = round(time.monotonic() - began, 2)
    answer.text += text


SHAPES: dict[str, Callable[[Call, Answer, float], None]] = {
    "anthropic-messages": _anthropic,
    "openai-responses": _openai,
    "google-generate": _google,
}


def ask(call: Call) -> Answer:
    """Ask one model once, trying again where the call itself fails.

    What a failed try is known to have used is counted with the try that answered, since it was
    paid for. A maker that says what a call used only as it closes says nothing of a try that
    broke, so what a record of more than one try cost is the least it can have cost.
    """
    if call.model.note:
        system = f"{call.system}\n\n{call.model.note}".strip()
        call = dataclasses.replace(call, system=system)
    answer = Answer()
    lost = dict(answer.usage)
    for attempt in range(1, TRIES + 1):
        answer = Answer(tries=attempt)
        began = time.monotonic()
        try:
            SHAPES[call.model.api](call, answer, began)
        except (OSError, RuntimeError, http.client.HTTPException) as why:
            answer.error = f"{type(why).__name__}: {why}"
            lost = {name: lost[name] + used for name, used in answer.usage.items()}
            answer.usage = dict.fromkeys(lost, 0)
            if isinstance(why, RefusedError) or attempt == TRIES:
                break
            # A run told to stop sends nothing again: the call is set aside for the next run.
            if queue.STOP.wait(attempt * float(os.environ.get("TRIAL_RETRY_SECONDS", "3"))):
                break
            continue
        answer.model_seconds = round(time.monotonic() - began, 2)
        break
    answer.usage = {name: lost[name] + used for name, used in answer.usage.items()}
    return answer
