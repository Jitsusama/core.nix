/**
 * A session's first system message at the head of what each request
 * sends, whatever was logged ahead of it.
 */
import { expect, it } from "vitest";
import {
	keepSystemMessageLeading,
	systemMessageLeading,
} from "../../../../lib/internal/cache/head-leads.ts";

/** A message of `role`, told apart by `said`. */
function message(role: string, said: string) {
	return { role, said };
}

it("moves the first system message ahead of what was logged before it", () => {
	const early = message("custom", "who else is working");
	const system = message("system", "the prompt and its tools");
	const asked = message("user", "the work");

	expect(systemMessageLeading([early, system, asked])).toEqual([
		system,
		early,
		asked,
	]);
});

it("keeps every other message in the order it had", () => {
	const messages = [
		message("custom", "first"),
		message("custom", "second"),
		message("system", "the prompt and its tools"),
		message("user", "the work"),
		message("assistant", "a reply"),
		message("system", "a tool loaded since"),
		message("toolResult", "an answer"),
	];

	expect(systemMessageLeading(messages)?.map((placed) => placed.said)).toEqual([
		"the prompt and its tools",
		"first",
		"second",
		"the work",
		"a reply",
		"a tool loaded since",
		"an answer",
	]);
});

it("changes nothing where the system message leads already", () => {
	const messages = [
		message("system", "the prompt and its tools"),
		message("user", "the work"),
		message("system", "a tool loaded since"),
	];

	expect(systemMessageLeading(messages)).toBeUndefined();
});

it("changes nothing where no system message was written", () => {
	expect(systemMessageLeading([message("user", "the work")])).toBeUndefined();
	expect(systemMessageLeading([])).toBeUndefined();
});

it("puts each request's messages in that order as pi asks for them", () => {
	type Handler = (event: { messages: unknown[] }) => unknown;
	const handlers = new Map<string, Handler>();
	keepSystemMessageLeading({
		on: (name: string, handler: Handler) => handlers.set(name, handler),
	} as unknown as Parameters<typeof keepSystemMessageLeading>[0]);
	const early = message("custom", "who else is working");
	const system = message("system", "the prompt and its tools");

	const sent = handlers.get("context")?.({ messages: [early, system] });
	const untouched = handlers.get("context")?.({ messages: [system, early] });

	expect(sent).toEqual({ messages: [system, early] });
	expect(untouched).toBeUndefined();
});
