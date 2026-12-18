// The streams a handoff's tests answer with, not a test itself: pi loaded
// from the tree its test is run on (node TEST PI_ROOT), the stream of a
// handoff as the provider documents it, and a client that answers each
// request with the next stream and sends nothing.
import assert from "node:assert/strict";
import { existsSync } from "node:fs";
import { resolve } from "node:path";
import { setImmediate as nextTurn } from "node:timers/promises";
import { pathToFileURL } from "node:url";

const root = resolve(process.argv[2]);
// A library sits under the coding agent in an installed tree, or beside it
// in pi's own workspace.
const library = (name, folder, path) => {
  const found = [
    `${root}/node_modules/@earendil-works/${name}/dist/${path}`,
    `${root}/packages/${folder}/dist/${path}`,
  ].find((candidate) => existsSync(candidate));
  assert.ok(found, `No ${name} ${path} under ${root}`);
  return import(pathToFileURL(found).href);
};
const agentModule = (path) => {
  const found = [`${root}/dist/${path}`, `${root}/packages/coding-agent/dist/${path}`].find(
    (candidate) => existsSync(candidate),
  );
  assert.ok(found, `No coding agent ${path} under ${root}`);
  return import(pathToFileURL(found).href);
};
export const { stream: streamAnthropic } = await library(
  "pi-ai",
  "ai",
  "api/anthropic-messages.js",
);
const { getModel } = await library("pi-ai", "ai", "compat.js");
export const { runAgentLoop } = await library("pi-agent-core", "agent", "index.js");
export const { InteractiveMode } = await agentModule("modes/interactive/interactive-mode.js");
export const { initTheme } = await agentModule("modes/interactive/theme/theme.js");
export const { toJsonEvent } = await agentModule("modes/json-event.js");

export const ASKED = "asked-model";
export const SERVING = "serving-model";
export const UNSUPPORTED = /unsupported mid-output model fallback/u;
// A model whose requests name one fallback, at a price of its own.
export const asked = {
  ...getModel("anthropic", "claude-opus-5"),
  id: ASKED,
  compat: {
    allowedFallbackModels: [
      {
        provider: "anthropic",
        model: SERVING,
        cost: { input: 3, output: 5, cacheRead: 0, cacheWrite: 0 },
      },
    ],
  },
};
// The marker as the provider documents it.
export const marker = (from = ASKED, to = SERVING) => ({
  type: "fallback",
  from: { model: from },
  to: { model: to },
  trigger: { type: "refusal", category: "cyber" },
});

/** A stream's events as the provider sends them, each block numbered in order. */
export function events(model, blocks, stop = { stop_reason: "end_turn" }) {
  const sent = [
    {
      type: "message_start",
      message: { id: "msg_handoff", model, usage: { input_tokens: 100, output_tokens: 0 } },
    },
  ];
  blocks.forEach((block, index) => {
    const { deltas = [], open = false, ...start } = block;
    sent.push({ type: "content_block_start", index, content_block: start });
    for (const delta of deltas) {
      sent.push({ type: "content_block_delta", index, delta });
    }
    if (!open) {
      sent.push({ type: "content_block_stop", index });
    }
  });
  if (stop !== undefined) {
    sent.push(
      { type: "message_delta", delta: stop, usage: { input_tokens: 200, output_tokens: 40 } },
      { type: "message_stop" },
    );
  }
  return sent;
}

export const thinking = (thought, signature) => ({
  type: "thinking",
  thinking: "",
  signature: "",
  deltas: [
    { type: "thinking_delta", thinking: thought },
    { type: "signature_delta", signature },
  ],
});
export const text = (said) => ({
  type: "text",
  text: "",
  deltas: [{ type: "text_delta", text: said }],
});
const call = (id, word) => ({
  type: "tool_use",
  id,
  name: "probe",
  input: {},
  deltas: [{ type: "input_json_delta", partial_json: JSON.stringify({ word }) }],
});

// A handoff after the asked model thought, spoke, called a tool and began
// to think again: the open block closes, the marker follows, and the
// serving model thinks, speaks and calls a tool of its own.
export const handoff = () =>
  events(
    ASKED,
    [
      thinking("declined thought", "sig-asked"),
      text("Partial "),
      call("toolu_dropped", "dropped"),
      thinking("cut short", "sig-asked-2"),
      marker(),
      thinking("serving thought", "sig-serving"),
      text("answer"),
      call("toolu_kept", "kept"),
    ],
    { stop_reason: "tool_use" },
  );

/**
 * A response's body: each event as a chunk of its own, a turn of the event
 * loop apart, so a reader drains one before the next comes, as from a
 * socket; or every event at once, which leaves a reader that waits behind.
 */
function chunks(lines, atOnce) {
  const encoder = new TextEncoder();
  if (atOnce) {
    return lines.join("\n");
  }
  return new ReadableStream({
    async pull(controller) {
      await nextTurn();
      const line = lines.shift();
      if (line === undefined) {
        controller.close();
      } else {
        controller.enqueue(encoder.encode(`${line}\n`));
      }
    },
  });
}

/** A client that answers each request with the next stream, and keeps each body it was sent. */
export function client(...streams) {
  return answering(streams, false);
}

export function answering(streams, atOnce) {
  const bodies = [];
  return {
    bodies,
    beta: {
      messages: {
        create: (body) => {
          bodies.push(structuredClone(body));
          const sent = streams.shift();
          assert.ok(sent, "a request no stream was laid for");
          const lines = sent.map(
            (event) => `event: ${event.type}\ndata: ${JSON.stringify(event)}\n`,
          );
          return {
            asResponse: () =>
              Promise.resolve(
                new Response(chunks(lines, atOnce), {
                  status: 200,
                  headers: { "content-type": "text/event-stream" },
                }),
              ),
          };
        },
      },
    },
  };
}

export const hello = { role: "user", content: "Hello", timestamp: 1 };
export const result = (id) => ({
  role: "toolResult",
  toolCallId: id,
  toolName: "probe",
  content: [{ type: "text", text: "probed" }],
  isError: false,
  timestamp: 2,
});
export const ask = (model, messages, answers, options = {}) =>
  streamAnthropic(
    model,
    { messages },
    { client: answers, thinkingEnabled: true, ...options },
  ).result();
/** The assistant turn a request's body carries, and the ids its tool results answer. */
export const sentBack = (body) => ({
  turn: body.messages.find((message) => message.role === "assistant")?.content,
  answered: body.messages
    .filter((message) => message.role === "user" && Array.isArray(message.content))
    .flatMap((message) => message.content)
    .filter((block) => block.type === "tool_result")
    .map((block) => block.tool_use_id),
});
/** The turn as a session's record keeps it and reads it back. */
export const stored = (message) => JSON.parse(JSON.stringify(message));

export const servingBlocks = [
  { type: "thinking", thinking: "serving thought", signature: "sig-serving" },
  { type: "text", text: "answer" },
  { type: "tool_use", id: "toolu_kept", name: "probe", input: { word: "kept" } },
];
