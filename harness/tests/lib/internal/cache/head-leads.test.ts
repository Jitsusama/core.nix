/**
 * A session's first system message at the head of what each request
 * sends, whatever was logged ahead of it.
 */
import { expect, it } from "vitest";
import {
	keepSystemMessageLeading,
	systemMessageLeading,
} from "../../../../lib/internal/cache/head-leads.ts";
import { extensionRunner } from "../../../support/extension-runner.ts";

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

it("heads what pi's own dispatcher sends with the first system message", async () => {
	const { runner, errors } = extensionRunner((pi) => {
		keepSystemMessageLeading(pi);
	}, process.cwd());
	const early = message("custom", "who else is working");
	const system = message("system", "the prompt and its tools");
	const asked = message("user", "the work");
	const loaded = message("system", "a tool loaded since");

	const sent = await runner.emitContext([
		early,
		system,
		asked,
		loaded,
	] as never);
	const leading = await runner.emitContext([system, early, loaded] as never);

	expect(sent).toEqual([system, early, asked, loaded]);
	expect(leading).toEqual([system, early, loaded]);
	expect(errors).toEqual([]);
});
