import { mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { describe, expect, it } from "vitest";
import { endTarget, selfEndTarget } from "../../../lib/mesh/end.ts";
import { createPresences } from "../../../lib/mesh/presence.ts";

const owner = { pid: 4242, startedAt: 1, startTicks: 99 };
const builder = {
	addresses: ["BUILDR"],
	session: "builder-session",
	orchestratedBy: "ORCHST",
	owner,
};
const outsider = {
	addresses: ["OTHERS"],
	session: "other-session",
	orchestratedBy: "ELSEWH",
	owner,
};
const elsewhere = {
	addresses: ["AWAYSS"],
	session: "away-session",
	orchestratedBy: "ORCHST",
	machine: "a-mac",
};
const orchestrator = {
	addresses: ["ORCHST"],
	session: "orchestrator-session",
	owner,
};
const present = [builder, outsider, elsewhere, orchestrator];

const refusal = (address: string, orchestrates?: string) => {
	const target = endTarget(
		orchestrates,
		"orchestrator-session",
		address,
		present,
	);
	return "refused" in target ? target.refused : undefined;
};

describe("ending a session by address", () => {
	it("names the process of a session in this orchestration", () => {
		expect(
			endTarget("ORCHST", "orchestrator-session", "BUILDR", present),
		).toEqual({ address: "BUILDR", session: "builder-session", owner });
	});

	it("is refused to a session playing no orchestrator's role", () => {
		expect(refusal("BUILDR")).toMatch(/only an orchestrator/);
	});

	it("is refused for a session outside it, elsewhere, unknown, or itself", () => {
		expect(refusal("OTHERS", "ORCHST")).toMatch(/not in this orchestration/);
		expect(refusal("AWAYSS", "ORCHST")).toMatch(/runs on a-mac/);
		expect(refusal("NOBODY", "ORCHST")).toMatch(/no session/);
		expect(refusal("ORCHST", "ORCHST")).toMatch(/this session/);
	});

	// Read back from disk, a hosted part with an unreadable extra once
	// went missing, and the ending then signalled the whole shared host.
	it("names the conversation in a host, whatever extra its presence carries", () => {
		const root = mkdtempSync(join(tmpdir(), "mesh-end-"));
		try {
			writeFileSync(
				join(root, "builder-session.json"),
				JSON.stringify({
					...builder,
					groups: [],
					startedAt: "2026-12-04T14:00:00Z",
					heartbeat: "2026-12-04T14:00:00Z",
					hosted: {
						host: "work-background",
						conversation: "builder-session",
						openedAt: null,
						view: [],
					},
				}),
				"utf8",
			);
			const read = createPresences(root).all();

			expect(
				endTarget("ORCHST", "orchestrator-session", "BUILDR", read),
			).toEqual({
				address: "BUILDR",
				session: "builder-session",
				owner: {
					...owner,
					host: "work-background",
					session: "builder-session",
				},
			});
		} finally {
			rmSync(root, { recursive: true, force: true });
		}
	});

	// Read as a pi of its own, its owner is the shared host's process.
	it("is refused for a session in a host its presence can't name", () => {
		const root = mkdtempSync(join(tmpdir(), "mesh-end-"));
		try {
			writeFileSync(
				join(root, "builder-session.json"),
				JSON.stringify({
					...builder,
					groups: [],
					startedAt: "2026-12-04T14:00:00Z",
					heartbeat: "2026-12-04T14:00:00Z",
					hosted: { host: "work-background", conversation: "" },
				}),
				"utf8",
			);
			const read = createPresences(root).all();
			const target = endTarget(
				"ORCHST",
				"orchestrator-session",
				"BUILDR",
				read,
			);

			expect("refused" in target ? target.refused : target).toMatch(
				/no session/,
			);
		} finally {
			rmSync(root, { recursive: true, force: true });
		}
	});
});

describe("a session ending its own conversation", () => {
	const inHost = {
		addresses: ["HOSTED"],
		session: "hosted-session",
		owner,
		hosted: { host: "work-background", conversation: "hosted-session" },
	};

	it("names its host and conversation, needing no orchestrator", () => {
		expect(selfEndTarget("hosted-session", "HOSTED", [inHost])).toEqual({
			address: "HOSTED",
			session: "hosted-session",
			owner: { ...owner, host: "work-background", session: "hosted-session" },
		});
	});

	it("names a pi of its own by its process alone, with no conversation to close", () => {
		const { hosted: _held, ...plain } = inHost;

		expect(selfEndTarget("hosted-session", "HOSTED", [plain])).toEqual({
			address: "HOSTED",
			session: "hosted-session",
			owner,
		});
	});

	it("names no host a pi of its own's owner carries, so its end closes no other conversation", () => {
		const carrying = {
			addresses: ["HOSTED"],
			session: "hosted-session",
			owner: { ...owner, host: "work-background", session: "another-session" },
		};

		expect(selfEndTarget("hosted-session", "HOSTED", [carrying])).toEqual({
			address: "HOSTED",
			session: "hosted-session",
			owner,
		});
	});

	/** Why its own end is refused among those present; nothing where it isn't. */
	const refused = (present: Parameters<typeof selfEndTarget>[2]) => {
		const target = selfEndTarget("hosted-session", "HOSTED", present);
		return "refused" in target ? target.refused : "";
	};
	const { owner: _owner, ...unowned } = inHost;

	it("is refused where its presence names no process, or doesn't read", () => {
		expect(refused([unowned])).toMatch(/names no process/);
		expect(refused([]), "no presence of its own").toMatch(
			/doesn't read here, so whether it runs in a pi host is not known/,
		);
		expect(refused([]), "no presence of its own").not.toMatch(
			/runs as a pi of its own/,
		);
	});

	// KP0L6A, 14 December [ceaaa4bb]: a session refused its own end
	// was left at the refusal, and one whose hypha must stay open had
	// no call to run. Each refusal ends on the one that works.
	it("ends each refusal on the way that still works, with its hypha left open", () => {
		for (const why of [refused([unowned]), refused([])]) {
			expect(why).toMatch(
				/nothing to close; its window or its holder ends it, or it ends itself once its hypha is autolysed or regressed, and, .* a pi of its own that a hold runs ends by `mycelium holds self end`$/,
			);
			expect(
				why.split("`").length,
				"the one thing in backticks is the call that works",
			).toBe(3);
		}
	});
});
