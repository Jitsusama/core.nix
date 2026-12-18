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
import { test as it } from "node:test";
import { setImmediate as nextTurn } from "node:timers/promises";
import {
  ASKED,
  InteractiveMode,
  SERVING,
  UNSUPPORTED,
  answering,
  ask,
  asked,
  client,
  events,
  handoff,
  hello,
  initTheme,
  marker,
  result,
  runAgentLoop,
  sentBack,
  servingBlocks,
  stored,
  streamAnthropic,
  text,
  thinking,
  toJsonEvent,
} from "./mid-output-handoff-streams.mjs";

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
  // What went is told on the turn, to be found by.
  assert.deepEqual(
    reply.diagnostics.map((diagnostic) => [diagnostic.type, diagnostic.details]),
    [["anthropic_mid_output_fallback", { from: ASKED, to: SERVING, dropped: 3 }]],
  );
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

it("tells a reader behind the stream of a dropped call, and keeps the turn", async () => {
  // Every event at once, to a reader that waits a turn at each: it is at
  // the dropped call's start when the handoff has long since taken it.
  const answer = streamAnthropic(
    asked,
    { messages: [hello] },
    { client: answering([handoff()], true), thinkingEnabled: true },
  );
  const starts = [];
  for await (const event of answer) {
    await nextTurn();
    if ("contentIndex" in event) {
      // As pi's JSON and RPC modes write each event out.
      const written = toJsonEvent({
        type: "message_update",
        message: event.partial,
        assistantMessageEvent: event,
      }).assistantMessageEvent;
      if (written.type === "toolcall_start") {
        starts.push(`${written.contentIndex}:${written.id}`);
      }
    }
  }
  assert.deepEqual(starts, ["2:", "7:toolu_kept"]);
  assert.equal((await answer.result()).stopReason, "toolUse");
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

it("opens the turn on the marker where the declining model only thought", async () => {
  const thought = events(ASKED, [
    thinking("declined thought", "sig-asked"),
    marker(),
    thinking("serving thought", "sig-serving"),
    text("answer"),
  ]);
  const reply = stored(await ask(asked, [hello], client(thought)));
  const more = { ...hello, content: "More" };
  const next = client(events(SERVING, [text("done")]));
  await ask(asked, [hello, reply, more], next);
  assert.deepEqual(sentBack(next.bodies[0]).turn, [marker(), servingBlocks[0], servingBlocks[1]]);

  // Where the serving model then says nothing, the turn says nothing, and none is sent.
  const silent = events(ASKED, [thinking("declined thought", "sig-asked"), marker(), text("")]);
  const nothing = stored(await ask(asked, [hello], client(silent)));
  assert.equal(nothing.errorMessage, undefined);
  const after = client(events(SERVING, [text("done")]));
  await ask(asked, [hello, nothing, more], after);
  assert.equal(sentBack(after.bodies[0]).turn, undefined);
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

  // The same model again, its betas named by a header that leaves this one out.
  const named = client(events(ASKED, [text("done")]));
  const headers = { "anthropic-beta": "another-beta" };
  await ask(asked, [hello, reply, result("toolu_kept")], named, { headers });
  assert.deepEqual(named.bodies[0].betas, ["another-beta"]);
  assert.deepEqual(sentBack(named.bodies[0]).turn, [
    { type: "text", text: "Partial " },
    ...servingBlocks,
  ]);

  // A record whose marker is no fallback block: nothing of it is sent as one.
  const forged = structuredClone(reply);
  forged.content[4].anthropicFallback = { type: "tool_use", id: "toolu_forged", name: "probe" };
  const wary = client(events(ASKED, [text("done")]));
  await ask(asked, [hello, forged, result("toolu_kept")], wary);
  assert.deepEqual(sentBack(wary.bodies[0]).turn, [
    { type: "text", text: "Partial " },
    ...servingBlocks,
  ]);
});

it("sends no marker to another model, though it names a fallback too", async () => {
  const reply = stored(await ask(asked, [hello], client(handoff())));
  // No thinking of either model, as for any turn another model made.
  const other = client(events("other-model", [text("done")]));
  await ask({ ...asked, id: "other-model" }, [hello, reply, result("toolu_kept")], other);
  assert.deepEqual(sentBack(other.bodies[0]), {
    turn: [{ type: "text", text: "Partial " }, servingBlocks[1], servingBlocks[2]],
    answered: ["toolu_kept"],
  });
  assert.deepEqual(other.bodies[0].fallbacks, [{ model: SERVING }]);
  assert.ok(other.bodies[0].betas.includes("server-side-fallback-2026-07-01"));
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
