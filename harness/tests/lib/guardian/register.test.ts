/**
 * registerGuardian's pipeline, a stage at a time: detect, the shape
 * check, parse, review and what is reported of each.
 *
 * Long because every case is held against the one fake pi and
 * guardian set up here, and a second file would copy them.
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
	setSessionMode,
} from "../../../lib/guardian/policy.ts";
import {
	type GuardReport,
	setGuardReportSink,
} from "../../../lib/guardian/report.ts";
import { clear, list } from "../../../lib/internal/guardian/registry.ts";

// Derive the pi and result types from registerGuardian's own signature
// so the test never imports the pi package directly (which does not
// resolve cleanly for test files under this tsconfig).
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

/** A call that says something waits on the person, as mesh_wait is called. */
function waitEvent(input: Record<string, unknown>): BashEvent {
	return {
		type: "tool_call",
		toolCallId: "t2",
		toolName: "mesh_wait",
		input,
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

const declared = {
	name: "t-reg",
	class: "approval" as const,
	description: "",
	defaultMode: "redirect" as const,
};

describe("registerGuardian under the policy", () => {
	it("still reviews a guard that is off, telling it so, so it can report", async () => {
		// Off was silent once, so a person who switched a guard off never
		// saw what it would have said. Now it only steps out of the way.
		const { pi, handler } = captureHandler();
		const modes: unknown[] = [];
		registerGuardian(
			pi,
			guardian({
				review: async (_p, _c, mode) => {
					modes.push(mode);
					return undefined;
				},
			}),
			{ declaration: declared },
		);
		setSessionMode("t-reg", "off");

		const result = await handler()(bashEvent("git commit -m x"), ctx(true));

		expect(result).toBeUndefined();
		expect(modes).toEqual(["off"]);
	});

	it("skips a bypassed guard without detecting", async () => {
		const { pi, handler } = captureHandler();
		let detected = false;
		registerGuardian(
			pi,
			guardian({
				detect: () => {
					detected = true;
					return true;
				},
			}),
			{ declaration: declared, bypass: () => true },
		);

		const result = await handler()(bashEvent("git commit -m x"), ctx(true));

		expect(result).toBeUndefined();
		expect(detected, "a bypassed guard never runs detect").toBe(false);
	});

	it("hands review the guard's mode", async () => {
		const { pi, handler } = captureHandler();
		const modes: unknown[] = [];
		registerGuardian(
			pi,
			guardian({
				review: async (_p, _c, mode) => {
					modes.push(mode);
					return undefined;
				},
			}),
			{ declaration: declared },
		);

		await handler()(bashEvent("git commit -m x"), ctx(true));
		setSessionMode("t-reg", "block");
		await handler()(bashEvent("git commit -m x"), ctx(true));

		expect(modes).toEqual(["redirect", "block"]);
	});

	it("lets an unreadable shape through with a report outside block", async () => {
		const { pi, handler } = captureHandler();
		const seen: GuardReport[] = [];
		setGuardReportSink((r) => seen.push(r));
		registerGuardian(pi, guardian({}), { declaration: declared });

		const result = await handler()(
			bashEvent("x=$(git commit -m y)"),
			ctx(true),
		);

		expect(result).toBeUndefined();
		expect(seen.map((r) => [r.guard, r.kind])).toEqual([["t-reg", "waved"]]);
	});

	it("refuses an unreadable shape when blocking", async () => {
		const { pi, handler } = captureHandler();
		registerGuardian(pi, guardian({}), { declaration: declared });
		setConfiguredModes({ approval: "block" });

		const result = await handler()(
			bashEvent("x=$(git commit -m y)"),
			ctx(true),
		);

		expect(result).toMatchObject({ block: true });
	});

	it("reviews an unreadable shape when the guardian reads shells itself", async () => {
		const { pi, handler } = captureHandler();
		let parsed = false;
		registerGuardian(
			pi,
			guardian({
				parse: () => {
					parsed = true;
					return "x";
				},
			}),
			{ declaration: declared, readsShell: true },
		);
		setConfiguredModes({ approval: "block" });

		const result = await handler()(
			bashEvent("x=$(git commit -m y)"),
			ctx(true),
		);

		expect(result).toBeUndefined();
		expect(parsed, "the guardian parsed the command").toBe(true);
	});
});

describe("registerGuardian pipeline", () => {
	it("applies a rewrite by mutating the command and allowing", async () => {
		const { pi, handler } = captureHandler();
		registerGuardian(
			pi,
			guardian({ review: async () => ({ rewrite: "git commit -m safe" }) }),
		);

		const event = bashEvent("git commit -m raw");
		const result = await handler()(event, ctx(true));

		expect(result).toBeUndefined();
		expect(event.input.command).toBe("git commit -m safe");
	});

	it("returns a block verbatim and never reaches parse on unsupported shape", async () => {
		const { pi, handler } = captureHandler();
		let parsed = false;
		registerGuardian(
			pi,
			guardian({
				parse: () => {
					parsed = true;
					return "x";
				},
			}),
		);

		// Command substitution is a shape blockIfUnsupported rejects, so
		// the fail-closed block fires before the guardian parses.
		const result = await handler()(
			bashEvent("x=$(git commit -m y)"),
			ctx(true),
		);

		expect(result).toMatchObject({ block: true });
		expect(parsed, "an unsupported shape is blocked before parse runs").toBe(
			false,
		);
	});

	it("runs an unsupported shape the guardian says holds none of its own", async () => {
		const { pi, handler } = captureHandler();
		let parsed = false;
		const asked: string[][] = [];
		registerGuardian(
			pi,
			guardian({
				unreadGoes: (detectable, command) => {
					asked.push([detectable, command]);
					return true;
				},
				parse: () => {
					parsed = true;
					return "x";
				},
			}),
			{ name: "commit" },
		);

		const result = await handler()(
			bashEvent("x=$(git log -1 --format='%s')"),
			ctx(true),
		);

		expect(result).toBeUndefined();
		expect(parsed, "a line let run unread is never parsed").toBe(false);
		expect(asked).toEqual([
			["x=$(git log -1 --format='')", "x=$(git log -1 --format='%s')"],
		]);
		expect(list()[0]?.lastOutcome).toEqual({
			kind: "skipped",
			why: "detect-miss",
		});
	});

	it("blocks an unsupported shape the guardian won't vouch for", async () => {
		const { pi, handler } = captureHandler();
		registerGuardian(pi, guardian({ unreadGoes: () => false }));

		const result = await handler()(
			bashEvent("x=$(git commit -m y)"),
			ctx(true),
		);

		expect(result).toMatchObject({ block: true });
	});

	it("reviews an unsupported shape the guardian says it reads whole", async () => {
		const { pi, handler } = captureHandler();
		const asked: string[][] = [];
		const parsed: string[] = [];
		registerGuardian(
			pi,
			guardian({
				unreadIsRead: (detectable, command) => {
					asked.push([detectable, command]);
					return true;
				},
				parse: (command) => {
					parsed.push(command);
					return command;
				},
				review: async () => ({ block: true, reason: "read and refused" }),
			}),
		);
		const command = "for f in a b; do git add $f; done; git commit -m 'y'";

		const result = await handler()(bashEvent(command), ctx(true));

		expect(result).toEqual({ block: true, reason: "read and refused" });
		expect(parsed).toEqual([command]);
		expect(asked).toEqual([
			["for f in a b; do git add $f; done; git commit -m ''", command],
		]);
	});

	it("blocks an unsupported shape the guardian says it can't read whole", async () => {
		const { pi, handler } = captureHandler();
		let parsed = false;
		registerGuardian(
			pi,
			guardian({
				unreadIsRead: () => false,
				parse: () => {
					parsed = true;
					return "x";
				},
			}),
		);

		const result = await handler()(
			bashEvent("x=$(git commit -m y)"),
			ctx(true),
		);

		expect(result).toMatchObject({ block: true });
		expect(parsed, "whether the refused line was parsed").toBe(false);
	});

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

	it("names the guard that refuses an unsupported shape, and what it says it holds", async () => {
		const { pi, handler } = captureHandler();
		const asked: string[][] = [];
		registerGuardian(
			pi,
			guardian({
				unreadHolds: (detectable, command) => {
					asked.push([detectable, command]);
					return "`git commit`";
				},
			}),
			{ name: "commit" },
		);

		const result = await handler()(
			bashEvent("x=$(git commit -m 'y')"),
			ctx(true),
		);

		expect(result?.reason).toBe(
			"This command is in a shape the gate cannot fully review (command substitution $(...) is not supported), and it is refused so that nothing a guard here holds runs unread inside it. The commit guard holds `git commit`. Reissue it in a simple form, without command substitution, a subshell, a brace group or control flow, so it can be reviewed. What the guard holds, given a call of its own, leaves the rest to run as it is written.",
		);
		expect(asked).toEqual([
			["x=$(git commit -m '')", "x=$(git commit -m 'y')"],
		]);
		expect(list()[0]?.lastOutcome).toEqual({
			kind: "blocked",
			reason: result?.reason,
		});
	});

	it("names the guard alone when it doesn't say what it holds", async () => {
		const { pi, handler } = captureHandler();
		registerGuardian(pi, guardian({}), { name: "commit" });

		const result = await handler()(
			bashEvent("x=$(git commit -m y)"),
			ctx(true),
		);

		expect(result?.reason).toContain(
			"runs unread inside it. The commit guard is the one that holds something on it. Reissue it in a simple form",
		);
	});

	it("names no guard for one registered without a name", async () => {
		const { pi, handler } = captureHandler();
		registerGuardian(pi, guardian({}));

		const result = await handler()(
			bashEvent("x=$(git commit -m y)"),
			ctx(true),
		);

		expect(result?.reason).toContain(
			"runs unread inside it. A guard is the one that holds something on it. Reissue it in a simple form",
		);
	});

	it("skips without a UI unless enforceWithoutUI is set", async () => {
		const { pi, handler } = captureHandler();
		let reviewed = false;
		registerGuardian(
			pi,
			guardian({
				review: async () => {
					reviewed = true;
					return undefined;
				},
			}),
			{ name: "commit" },
		);

		const result = await handler()(bashEvent("git commit -m x"), ctx(false));

		expect(result).toBeUndefined();
		expect(reviewed, "without a UI the guard never runs review").toBe(false);
		expect(list()[0]?.lastOutcome).toEqual({ kind: "skipped", why: "no-ui" });
	});

	it("skips when the bypass returns true, before detect", async () => {
		const { pi, handler } = captureHandler();
		let detected = false;
		registerGuardian(
			pi,
			guardian({
				detect: () => {
					detected = true;
					return true;
				},
			}),
			{ bypass: () => true },
		);

		const result = await handler()(bashEvent("git commit -m x"), ctx(true));

		expect(result).toBeUndefined();
		expect(detected, "a bypass that returns true skips detect").toBe(false);
	});

	/** The handlers a guardian installs, by the event each hears. */
	function handlers(over: Partial<CommandGuardian<string>>) {
		const heard = new Map<string, (event: unknown, ctx: Ctx) => unknown>();
		const pi = {
			on: (event: string, h: (event: unknown, ctx: Ctx) => unknown) => {
				heard.set(event, h);
			},
		} as unknown as Pi;
		registerGuardian(pi, guardian(over));
		const fire = async (event: string, payload: object) =>
			(await heard.get(event)?.(
				{ toolCallId: "t1", toolName: "bash", ...payload },
				ctx(true),
			)) as { content?: unknown[]; block?: boolean } | undefined;
		return {
			call: (toolCallId = "t1", command = "git commit -m x") =>
				fire("tool_call", { ...bashEvent(command), toolCallId }),
			result: (toolCallId = "t1") =>
				fire("tool_result", {
					content: [{ type: "text", text: "done" }],
					toolCallId,
				}),
			ended: () => fire("tool_execution_end", {}),
		};
	}

	it("puts what a guardian says of a call it let run on that call's result, once", async () => {
		// A guard whose worth is what it tells the session was heard only
		// by refusing the call, which held the person's work for a second
		// word. Its words now ride the result of the call it let run.
		const asked: string[] = [];
		const { call, result } = handlers({
			said: (parsed) => {
				asked.push(parsed);
				return "The tree had errors.";
			},
		});

		const verdict = await call();
		const first = await result();
		const again = await result();

		expect(verdict).toBeUndefined();
		expect(asked, "asked once, of what was parsed").toEqual([
			"git commit -m x",
		]);
		expect(first?.content).toEqual([
			{ type: "text", text: "done" },
			{ type: "text", text: "The tree had errors." },
		]);
		expect(again, "said once").toBeUndefined();
	});

	it("puts each line on the result of the call that drew it, whichever ends first", async () => {
		const { call, result } = handlers({
			said: (parsed) => `said of ${parsed}`,
		});

		await call("a", "git commit -m one");
		await call("b", "git commit -m two");
		const second = await result("b");
		const first = await result("a");

		expect(second?.content).toEqual([
			{ type: "text", text: "done" },
			{ type: "text", text: "said of git commit -m two" },
		]);
		expect(first?.content).toEqual([
			{ type: "text", text: "done" },
			{ type: "text", text: "said of git commit -m one" },
		]);
	});

	it("asks a guardian for nothing to say of a call it blocked", async () => {
		const asked: string[] = [];
		const { call, result } = handlers({
			review: async () => ({ block: true, reason: "no" }),
			said: (parsed) => {
				asked.push(parsed);
				return "never said";
			},
		});

		const verdict = await call();

		expect(verdict?.block, "blocked").toBe(true);
		expect(asked).toEqual([]);
		expect(await result()).toBeUndefined();
	});

	it("says it of a call it rewrote too, which also runs", async () => {
		const { call, result } = handlers({
			review: async () => ({ rewrite: "git commit -m safe" }),
			said: () => "The tree had errors.",
		});

		await call();

		expect((await result())?.content).toEqual([
			{ type: "text", text: "done" },
			{ type: "text", text: "The tree had errors." },
		]);
	});

	it("forgets what it would say of a call another guard blocked", async () => {
		const { call, result, ended } = handlers({ said: () => "kept too long" });

		await call();
		await ended();

		expect(await result(), "a later call's result").toBeUndefined();
	});

	it("leaves a result alone when the guardian has nothing to say", async () => {
		const { call, result } = handlers({ said: () => undefined });

		await call();

		expect(await result()).toBeUndefined();
	});

	it("passes the command through when the guardian allows", async () => {
		const { pi, handler } = captureHandler();
		registerGuardian(pi, guardian({ review: async () => undefined }));

		const event = bashEvent("git commit -m x");
		const result = await handler()(event, ctx(true));

		expect(result).toBeUndefined();
		expect(event.input.command).toBe("git commit -m x");
	});
});

// A check is a command run later for its session, with no tool call of
// its own: a guard reads it where it is written or never.
describe("registerGuardian over the checks a wait names", () => {
	/** A guardian that finds something in a push, but for a dry one. */
	const looking = (options?: Parameters<typeof registerGuardian>[2]) => {
		const { pi, handler } = captureHandler();
		const reviewed: string[] = [];
		registerGuardian(
			pi,
			guardian({
				detect: (c) => c.includes("push"),
				parse: (c) => (c.includes("--dry-run") ? null : c),
				review: async (parsed) => {
					reviewed.push(parsed);
					return { rewrite: "git push --force-with-lease" };
				},
			}),
			options,
		);
		return { handler, reviewed };
	};
	const PUSH = { check: "git push --force" };
	const LOOK = { check: "test -e there" };

	// A check is kept and run later, again and again, by its session or
	// by the desktop's daemon: a mend made for one run now, an approval
	// or a line said of a run would each be of a command nobody runs
	// here. So what a guardian would review is refused, in either place
	// and with no screen, and nothing is asked, said or written.
	it.each([
		["doneWhen", { doneWhen: PUSH, readyWhen: LOOK }, true],
		["readyWhen", { doneWhen: LOOK, readyWhen: PUSH }, true],
		["doneWhen", { done: false, doneWhen: PUSH }, true],
		["readyWhen", { readyWhen: PUSH }, false],
	] as const)(
		"refuses a wait whose %s check it finds something in, unasked and unchanged (%#)",
		async (where, said, hasUI) => {
			const { handler, reviewed } = looking();
			const input = structuredClone({ id: "pushed", ...said });

			const result = await handler()(waitEvent(input), ctx(hasUI));

			expect(result?.block, "the call is refused").toBe(true);
			expect(result?.reason).toContain(
				`Its ${where} check is one a guard would review`,
			);
			expect(result?.reason).toContain(`${where}: { by: "person" }`);
			expect(reviewed).toEqual([]);
			expect(input).toEqual({ id: "pushed", ...said });
		},
	);

	it("refuses one in a shape the gate can't read whole, under a mode that lets such a command run", async () => {
		const { handler, reviewed } = looking({ declaration: declared });

		const result = await handler()(
			waitEvent({
				doneWhen: { check: "pushed=$(git push --force)" },
			}),
			ctx(true),
		);

		expect(result?.reason).toContain(
			"Its doneWhen check is one the t-reg guard can't read whole",
		);
		// What it holds may change nothing, so the way on is its form.
		expect(result?.reason).toContain(
			"with that check in a plain form, without command substitution",
		);
		expect(reviewed).toEqual([]);
		expect(list()[0]?.lastOutcome?.kind).toBe("blocked");
	});

	/** The same guardian, saying it reads a shape the gate can't whole. */
	const reading = () => {
		const { pi, handler } = captureHandler();
		registerGuardian(
			pi,
			guardian({
				detect: (c) => c.includes("push"),
				unreadIsRead: () => true,
				parse: (c) => (c.includes("--dry-run") ? null : c),
			}),
		);
		return handler;
	};

	it("refuses one in such a shape that the guardian reads whole and finds something in, as one it would review", async () => {
		const result = await reading()()(
			waitEvent({
				doneWhen: { check: "for r in a b; do git push --force $r; done" },
			}),
			ctx(true),
		);

		expect(result?.reason).toContain(
			"Its doneWhen check is one a guard would review",
		);
	});

	it("keeps one in such a shape that the guardian reads whole and finds nothing in", async () => {
		const result = await reading()()(
			waitEvent({
				doneWhen: { check: "for r in a b; do git push --dry-run $r; done" },
			}),
			ctx(true),
		);

		expect(result).toBeUndefined();
	});

	it.each([
		["a check it detects nothing in", { doneWhen: LOOK, readyWhen: LOOK }],
		[
			"a check it finds nothing in once parsed",
			{ doneWhen: { check: "git push --dry-run" } },
		],
		["a wait being settled", { done: true, doneWhen: PUSH }],
		["a wait known by a signal", { doneWhen: { signal: "boot" } }],
		[
			"a check that is no command",
			{ doneWhen: { check: 7 }, readyWhen: "git push" },
		],
	])("lets through %s", async (_name, said) => {
		const { handler, reviewed } = looking();

		const result = await handler()(
			waitEvent({ id: "there", ...said }),
			ctx(true),
		);

		expect(result).toBeUndefined();
		expect(reviewed).toEqual([]);
	});

	it("lets through another tool's words, and a check under a guard switched off", async () => {
		const { handler, reviewed } = looking({ declaration: declared });
		const other = { ...waitEvent({ doneWhen: PUSH }), toolName: "show_person" };

		expect(await handler()(other, ctx(true))).toBeUndefined();
		setSessionMode("t-reg", "off");
		expect(
			await handler()(waitEvent({ doneWhen: PUSH }), ctx(true)),
		).toBeUndefined();

		expect(reviewed).toEqual([]);
	});
});
