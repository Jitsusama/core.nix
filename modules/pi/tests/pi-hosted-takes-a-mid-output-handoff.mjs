// pi takes a provider's handoff to another model after output began, as
// Anthropic documents it for a request that names fallback models: the
// turn is kept, the declining model's text stays, its thinking and its
// tool calls go, the marker is sent back where it came, and the serving
// model is read from the marker. A handoff before any output and a
// refusal stay as they were. Each stream here is the shape the provider
// documents, answered by a client that sends nothing: no handoff can be
// asked for, so none is.
// Run as: node THIS PI_ROOT
import assert from "node:assert/strict";
import { existsSync } from "node:fs";
import { resolve } from "node:path";
import { test as it } from "node:test";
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
const { stream: streamAnthropic } = await library("pi-ai", "ai", "api/anthropic-messages.js");
const { getModel } = await library("pi-ai", "ai", "compat.js");
const { runAgentLoop } = await library("pi-agent-core", "agent", "index.js");
const { InteractiveMode } = await agentModule("modes/interactive/interactive-mode.js");
const { initTheme } = await agentModule("modes/interactive/theme/theme.js");

const ASKED = "asked-model";
const SERVING = "serving-model";
const UNSUPPORTED = /unsupported mid-output model fallback/u;
// A model whose requests name one fallback, at a price of its own.
const asked = {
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
const marker = (from = ASKED, to = SERVING) => ({
  type: "fallback",
  from: { model: from },
  to: { model: to },
  trigger: { type: "refusal", category: "cyber" },
});

/** A stream's events as the provider sends them, each block numbered in order. */
function events(model, blocks, stop = { stop_reason: "end_turn" }) {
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

const thinking = (thought, signature) => ({
  type: "thinking",
  thinking: "",
  signature: "",
  deltas: [
    { type: "thinking_delta", thinking: thought },
    { type: "signature_delta", signature },
  ],
});
const text = (said) => ({ type: "text", text: "", deltas: [{ type: "text_delta", text: said }] });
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
const handoff = () =>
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

/** A client that answers each request with the next stream, and keeps each body it was sent. */
function client(...streams) {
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
            asResponse: async () =>
              new Response(lines.join("\n"), {
                status: 200,
                headers: { "content-type": "text/event-stream" },
              }),
          };
        },
      },
    },
  };
}

const hello = { role: "user", content: "Hello", timestamp: 1 };
const result = (id) => ({
  role: "toolResult",
  toolCallId: id,
  toolName: "probe",
  content: [{ type: "text", text: "probed" }],
  isError: false,
  timestamp: 2,
});
const ask = (model, messages, answers) =>
  streamAnthropic(model, { messages }, { client: answers, thinkingEnabled: true }).result();
/** The assistant turn a request's body carries, and the ids its tool results answer. */
const sentBack = (body) => ({
  turn: body.messages.find((message) => message.role === "assistant")?.content,
  answered: body.messages
    .filter((message) => message.role === "user" && Array.isArray(message.content))
    .flatMap((message) => message.content)
    .filter((block) => block.type === "tool_result")
    .map((block) => block.tool_use_id),
});
/** The turn as a session's record keeps it and reads it back. */
const stored = (message) => JSON.parse(JSON.stringify(message));

const servingBlocks = [
  { type: "thinking", thinking: "serving thought", signature: "sig-serving" },
  { type: "text", text: "answer" },
  { type: "tool_use", id: "toolu_kept", name: "probe", input: { word: "kept" } },
];

it("keeps the turn a handoff after output began carries on", async () => {
  const reply = await ask(asked, [hello], client(handoff()));

  assert.equal(reply.stopReason, "toolUse");
  assert.equal(reply.errorMessage, undefined);
  assert.deepEqual(reply.content, [
    { type: "text", text: "" },
    { type: "text", text: "Partial " },
    { type: "text", text: "" },
    { type: "text", text: "" },
    { type: "text", text: "", anthropicFallback: marker() },
    { type: "thinking", thinking: "serving thought", thinkingSignature: "sig-serving" },
    { type: "text", text: "answer" },
    { type: "toolCall", id: "toolu_kept", name: "probe", arguments: { word: "kept" } },
  ]);
  // The model asked stays the turn's, and the one the marker names served it, at its price.
  assert.equal(reply.model, ASKED);
  assert.equal(reply.responseModel, SERVING);
  assert.ok(Math.abs(reply.usage.cost.input - (200 * 3) / 1e6) < 1e-12);
  assert.ok(Math.abs(reply.usage.cost.output - (40 * 5) / 1e6) < 1e-12);
});

it("moves no block a consumer was told of", async () => {
  const told = [];
  const answer = streamAnthropic(
    asked,
    { messages: [hello] },
    { client: client(handoff()), thinkingEnabled: true },
  );
  for await (const event of answer) {
    if ("contentIndex" in event) {
      told.push(
        `${event.type}@${event.contentIndex}:${event.partial.content[event.contentIndex].type}`,
      );
    }
  }
  // Each event names a block of its own kind at the place it stays, the marker's as an empty text.
  assert.deepEqual(
    told.filter((line) => line.includes("_start") || line.includes("_end")),
    [
      "thinking_start@0:thinking",
      "thinking_end@0:thinking",
      "text_start@1:text",
      "text_end@1:text",
      "toolcall_start@2:toolCall",
      "toolcall_end@2:toolCall",
      "thinking_start@3:thinking",
      "thinking_end@3:thinking",
      "text_start@4:text",
      "text_end@4:text",
      "thinking_start@5:thinking",
      "thinking_end@5:thinking",
      "text_start@6:text",
      "text_end@6:text",
      "toolcall_start@7:toolCall",
      "toolcall_end@7:toolCall",
    ],
  );
});

it("sends the turn back in the order the provider asks", async () => {
  const reply = stored(await ask(asked, [hello], client(handoff())));
  const next = client(events(SERVING, [text("done")]));
  await ask(asked, [hello, reply, result("toolu_kept")], next);

  const [body] = next.bodies;
  // Text kept, the marker where it came, nothing of the declining model's
  // thinking or calls, and all that followed the marker as it came.
  assert.deepEqual(sentBack(body), {
    turn: [{ type: "text", text: "Partial " }, marker(), ...servingBlocks],
    answered: ["toolu_kept"],
  });
  assert.deepEqual(body.fallbacks, [{ model: SERVING }]);
  assert.ok(body.betas.includes("server-side-fallback-2026-07-01"));
});

it("keeps every marker of a turn handed on twice", async () => {
  const twice = events(ASKED, [
    text("First "),
    marker(ASKED, "middle-model"),
    thinking("middle thought", "sig-middle"),
    text("second "),
    marker("middle-model", SERVING),
    thinking("serving thought", "sig-serving"),
    text("third"),
  ]);
  const reply = stored(await ask(asked, [hello], client(twice)));
  assert.equal(reply.responseModel, SERVING);
  const next = client(events(SERVING, [text("done")]));
  await ask(asked, [hello, reply, { ...hello, content: "More" }], next);

  assert.deepEqual(sentBack(next.bodies[0]).turn, [
    { type: "text", text: "First " },
    marker(ASKED, "middle-model"),
    { type: "text", text: "second " },
    marker("middle-model", SERVING),
    { type: "thinking", thinking: "serving thought", signature: "sig-serving" },
    { type: "text", text: "third" },
  ]);
});

it("sends no marker where the request names no fallback", async () => {
  const reply = stored(await ask(asked, [hello], client(handoff())));
  // The same model with no fallback to name: the beta isn't sent, so the
  // marker isn't, and only the serving model's thinking stands in the turn.
  const plain = { ...asked, compat: {} };
  const same = client(events(ASKED, [text("done")]));
  await ask(plain, [hello, reply, result("toolu_kept")], same);
  assert.deepEqual(sentBack(same.bodies[0]), {
    turn: [{ type: "text", text: "Partial " }, ...servingBlocks],
    answered: ["toolu_kept"],
  });
  assert.equal(same.bodies[0].fallbacks, undefined);

  // Another model: no thinking of either, as for any turn another model made.
  const other = client(events("other-model", [text("done")]));
  await ask({ ...plain, id: "other-model" }, [hello, reply, result("toolu_kept")], other);
  assert.deepEqual(sentBack(other.bodies[0]), {
    turn: [{ type: "text", text: "Partial " }, servingBlocks[1], servingBlocks[2]],
    answered: ["toolu_kept"],
  });
});

/** A screen that hears an agent's events as pi's does, with nothing drawn. */
function screen() {
  initTheme("dark");
  const rows = [];
  const quiet = () => undefined;
  return Object.assign(Object.create(InteractiveMode.prototype), {
    isInitialized: true,
    footer: { invalidate: quiet },
    programStatus: { handleEvent: quiet },
    ui: { requestRender: quiet },
    chatContainer: {
      children: rows,
      addChild: (row) => rows.push(row),
      removeChild: (row) => {
        const at = rows.indexOf(row);
        if (at !== -1) {
          rows.splice(at, 1);
        }
      },
    },
    pendingTools: new Map(),
    streamedToolCalls: new Set(),
    runtimeHost: {
      session: {
        retryAttempt: 0,
        settingsManager: { getShowImages: () => false, getImageWidthCells: () => 60 },
        sessionManager: { getCwd: () => "/" },
      },
    },
    outputPad: 1,
    toolOutputExpanded: false,
    hideThinkingBlock: false,
    hiddenThinkingLabel: "",
    getRegisteredToolDefinition: () => undefined,
    getMarkdownThemeWithSettings: () => ({}),
    getMarkdownTransformers: () => [],
    maybeShowThinkingDropNotice: quiet,
    maybeShowCacheMissNotice: quiet,
    maybeShowInstallChangeWarning: quiet,
  });
}
/** The ids of the tool calls a screen shows, in order. */
const shown = (drawn) =>
  drawn.chatContainer.children.map((row) => row.toolCallId).filter((id) => id !== undefined);
/** The text and thinking the screen's streaming message shows, as it last drew them. */
const written = (drawn) =>
  drawn.chatContainer.children.flatMap((row) =>
    (row.markdownSlots ?? []).map((slot) => slot.markdown.text),
  );

it("never runs a call the handoff dropped, and leaves none on the screen", async () => {
  const ran = [];
  const probe = {
    name: "probe",
    label: "probe",
    description: "Says a word back.",
    parameters: { type: "object", properties: { word: { type: "string" } }, required: ["word"] },
    execute: (id, { word }) => {
      ran.push(`${id}:${word}`);
      return Promise.resolve({ content: [{ type: "text", text: "probed" }], details: undefined });
    },
  };
  const answers = client(handoff(), events(SERVING, [text("done")]));
  const drawn = screen();
  const drew = [];
  const wrote = [];
  const messages = await runAgentLoop(
    [hello],
    { systemPrompt: "", messages: [], tools: [probe] },
    { model: asked, convertToLlm: (all) => all, thinkingEnabled: true },
    async (event) => {
      const ours =
        event.type.startsWith("tool_execution_") ||
        (event.type.startsWith("message_") && event.message.role === "assistant");
      if (!ours) {
        return;
      }
      await drawn.handleEvent(event);
      if (event.type === "message_update") {
        drew.push(shown(drawn).join(","));
        wrote.push(written(drawn).join("|"));
      }
      if (event.type === "message_end") {
        drew.push(`end:${shown(drawn).join(",")}`);
      }
    },
    undefined,
    (model, context, options) => streamAnthropic(model, context, { ...options, client: answers }),
  );

  assert.deepEqual(ran, ["toolu_kept:kept"]);
  // The loop's own second request answers the kept call alone.
  assert.deepEqual(sentBack(answers.bodies[1]), {
    turn: [{ type: "text", text: "Partial " }, marker(), ...servingBlocks],
    answered: ["toolu_kept"],
  });
  assert.deepEqual(
    messages
      .filter((message) => message.role === "toolResult")
      .map((message) => message.toolCallId),
    ["toolu_kept"],
  );
  // The dropped call's row was drawn while it streamed, went at the handoff
  // and never came back; the kept call's row stays.
  assert.ok(drew.includes("toolu_dropped"), `the dropped call was never drawn: ${drew.join(" ")}`);
  assert.equal(
    drew.findLast((line) => line.startsWith("end:")),
    "end:toolu_kept",
  );
  assert.equal(drew.indexOf("toolu_dropped") < drew.indexOf("toolu_kept"), true);
  assert.deepEqual(
    drew.slice(drew.indexOf("toolu_kept")).filter((line) => line.includes("toolu_dropped")),
    [],
  );
  assert.deepEqual(shown(drawn), ["toolu_kept"]);
  // So with what it wrote: the declining model's thinking was drawn, and
  // went at the handoff, its text staying beside the serving model's and
  // above the next reply.
  assert.ok(wrote.includes("declined thought"), `its thinking was never drawn: ${wrote.join(" ")}`);
  assert.equal(wrote.at(-1), "Partial|serving thought|answer|done");
  assert.deepEqual([...drawn.pendingTools.keys()], []);
});

it("takes a handoff before any output as it did", async () => {
  const before = events(SERVING, [
    marker(),
    thinking("serving thought", "sig-serving"),
    text("answer"),
  ]);
  const reply = stored(await ask(asked, [hello], client(before)));

  assert.equal(reply.stopReason, "stop");
  assert.deepEqual(reply.content, [
    { type: "thinking", thinking: "serving thought", thinkingSignature: "sig-serving" },
    { type: "text", text: "answer" },
  ]);
  assert.equal(reply.model, ASKED);
  assert.equal(reply.responseModel, SERVING);
  const next = client(events(SERVING, [text("done")]));
  await ask(asked, [hello, reply, { ...hello, content: "More" }], next);
  assert.deepEqual(sentBack(next.bodies[0]).turn, [
    { type: "thinking", thinking: "serving thought", signature: "sig-serving" },
    { type: "text", text: "answer" },
  ]);
});

it("leaves a refusal the error it was", async () => {
  const refused = {
    stop_reason: "refusal",
    stop_details: { type: "refusal", category: "cyber", explanation: "Declined outright." },
  };
  const answers = client(events(ASKED, [], refused), events(ASKED, [text("Partial ")], refused));
  for (const said of ["before any output", "after output began"]) {
    const reply = await ask(asked, [hello], answers);
    assert.equal(reply.stopReason, "error", said);
    assert.equal(reply.errorMessage, "Declined outright.", said);
    assert.equal(reply.responseModel, undefined, said);
  }
  // One request each, and no other: a refusal is asked of nobody again.
  assert.equal(answers.bodies.length, 2);
});

it("fails a marker the provider documents no shape for", async () => {
  const open = events(ASKED, [{ ...text("Partial "), open: true }, marker()], undefined);
  const unnamed = events(ASKED, [text("Partial "), { type: "fallback", from: { model: ASKED } }]);
  for (const sent of [open, unnamed]) {
    const reply = await ask(asked, [hello], client(sent));
    assert.equal(reply.stopReason, "error");
    assert.match(reply.errorMessage, UNSUPPORTED);
  }
});
