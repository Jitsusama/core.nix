/**
 * A guardian registered to read what a command substitution holds:
 * what detect is handed, which of the substitutions' lines are held to
 * a shape the gate reads, and a word a substitution is joined to.
 */

import { beforeEach, describe, expect, it } from "vitest";
import type {
	CommandGuardian,
	GuardianResult,
} from "../../../lib/guardian/index.ts";
import { registerGuardian } from "../../../lib/guardian/index.ts";
import {
	restoreSessionModes,
	setConfiguredModes,
} from "../../../lib/guardian/policy.ts";
import { setGuardReportSink } from "../../../lib/guardian/report.ts";
import { clear } from "../../../lib/internal/guardian/registry.ts";

// Derived from registerGuardian's own signature, as in register.test.ts.
type Pi = Parameters<typeof registerGuardian>[0];
type BashEvent = { input: { command: string } };
type Ctx = { hasUI: boolean };
type Handler = (
	event: BashEvent,
	ctx: Ctx,
) => Promise<{ block?: boolean; reason?: string } | undefined>;

/** A fake pi that captures the tool_call handler registerGuardian installs. */
function captureHandler(): { pi: Pi; handler: () => Handler } {
	let captured: Handler | undefined;
	const pi = {
		on: (event: string, h: Handler) => {
			if (event === "tool_call") captured = h;
		},
	} as unknown as Pi;
	return {
		pi,
		handler: () => {
			if (!captured) throw new Error("no tool_call handler registered");
			return captured;
		},
	};
}

function bashEvent(command: string): BashEvent {
	return {
		type: "tool_call",
		toolCallId: "t1",
		toolName: "bash",
		input: { command },
	} as unknown as BashEvent;
}

function ctx(hasUI: boolean): Ctx {
	return { hasUI };
}

/** A guardian whose three steps are fixed per test. */
function guardian(
	over: Partial<CommandGuardian<string>>,
): CommandGuardian<string> {
	return {
		detect: () => true,
		parse: (c) => c,
		review: async (): Promise<GuardianResult> => undefined,
		...over,
	};
}

beforeEach(() => {
	clear();
	restoreSessionModes({});
	setConfiguredModes({});
	setGuardReportSink(undefined);
});

describe("registerGuardian for a guardian that reads substitutions", () => {
	it("hands a guardian that reads substitutions each one's line, a quoted word's too", async () => {
		const reading = captureHandler();
		const plain = captureHandler();
		const detected: string[] = [];
		const detect = (detectable: string) => {
			detected.push(detectable);
			return true;
		};
		registerGuardian(reading.pi, guardian({ detect }), {
			readsSubstitutions: true,
		});
		registerGuardian(plain.pi, guardian({ detect }));
		const command =
			"msg=\"at $(git commit -m 'y')\"; cat <<'EOF' | wc -l; date\ngit commit\nEOF";

		await reading.handler()(bashEvent(command), ctx(true));
		await plain.handler()(bashEvent(command), ctx(true));

		expect(detected, "the unfolded skeleton, a held line, the plain").toEqual([
			"msg=\"\"; cat  | wc -l; date\ngit commit -m ''",
			// Each substitution's line, asked alone before its shape is held.
			"git commit -m ''",
			'msg=""; cat ',
		]);
	});

	it("detects a word a substitution is joined to, as the line is written", async () => {
		const { pi, handler } = captureHandler();
		const detect = (text: string) => /(?:^|\W)git commit/.test(text);
		registerGuardian(pi, guardian({ detect }), { readsSubstitutions: true });

		const joined = await handler()(bashEvent("$()git commit -m y"), ctx(true));

		expect(joined, "cut, the word reads `$_git`").toMatchObject({
			block: true,
		});
	});

	it("holds no substitution's line to a shape where detect doesn't fire on it", async () => {
		const { pi, handler } = captureHandler();
		let parsed = 0;
		const parse = (command: string) => {
			parsed++;
			return command;
		};
		const detect = (text: string) => text.includes("git commit");
		registerGuardian(pi, guardian({ detect, parse }), {
			readsSubstitutions: true,
		});

		const result = await handler()(
			bashEvent('git commit -m "$(for f in a b; do echo $f; done)"'),
			ctx(true),
		);

		expect(result, "a loop that names no git commit").toBeUndefined();
		expect(parsed, "read as a line in a simple form").toBe(1);
	});

	it("blocks a shape it can't read inside a quoted substitution, for a guardian that reads them", async () => {
		const { pi, handler } = captureHandler();
		let parsed = 0;
		const parse = (command: string) => {
			parsed++;
			return command;
		};
		registerGuardian(pi, guardian({ parse }), { readsSubstitutions: true });

		const quoted = await handler()(
			bashEvent('x="$( (git commit -m y) )"'),
			ctx(true),
		);
		const plain = await handler()(
			bashEvent('x="$(git commit -m y)"'),
			ctx(true),
		);

		expect(quoted).toMatchObject({ block: true });
		expect(quoted?.reason).toContain("a subshell (...) is not supported");
		expect(plain).toBeUndefined();
		expect(parsed).toBe(1);
	});
});
