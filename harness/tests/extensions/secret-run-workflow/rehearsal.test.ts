/**
 * A secret's ask in a session started as a rehearsal: refused at
 * once as a gate is, since a secret released is no rehearsal's want.
 */

import { afterEach, beforeEach, describe, expect, it } from "vitest";
import secretRunWorkflow from "../../../extensions/secret-run-workflow/index.ts";
import {
	forgetRehearsal,
	learnRehearsal,
	rehearsalGate,
} from "../../../lib/internal/session/rehearsal.ts";
import { fakePi } from "../../support/fake-pi.ts";

/** What secret_run answers a call, and whether as an error. */
async function asked(): Promise<{ text: string; isError: boolean }> {
	const pi = fakePi();
	secretRunWorkflow(pi);
	const tool = pi.recorded.tools.find((one) => one.name === "secret_run");
	if (!tool) throw new Error("secret_run is not registered");
	// Refused before it reads its context, so none is handed.
	const result = (await tool.execute(
		"t1",
		{ item: "op://vault/item/field", argv: ["true"], why: "to sign in" },
		undefined,
		undefined,
		{} as never,
	)) as { content: { text: string }[]; isError?: boolean };
	return {
		text: result.content[0]?.text ?? "",
		isError: result.isError === true,
	};
}

beforeEach(async () => {
	forgetRehearsal();
	await learnRehearsal(
		{ MYCELIUM_WORKER_SOCKET: "/run/mycelium/worker.sock" },
		async () => true,
	);
});

afterEach(() => {
	forgetRehearsal();
});

describe("a secret's ask in a rehearsal", () => {
	it("is refused at once, in the sentence a gate is refused in", async () => {
		const answer = await asked();

		expect(answer.text).toBe(rehearsalGate("releasing a secret to a command"));
		expect(answer.isError, "a refusal").toBe(true);
	});
});
