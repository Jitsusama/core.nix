/**
 * A check nothing else judges is judged by the session that wrote it:
 * run as its own commands run, as it starts and as each run ends, and
 * its item settled or made ready in the quest's own file.
 */

import {
	existsSync,
	mkdirSync,
	mkdtempSync,
	rmSync,
	writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import {
	judgingOwn,
	ownChecks,
	rememberedGuard,
	sessionCheck,
} from "../../../extensions/mesh-workflow/peer/own-checks.ts";
import type { Waiting } from "../../../extensions/mesh-workflow/wait.ts";
import {
	SSH_GUARD_MACHINES,
	SSH_GUARD_OFF,
	type SshGuard,
} from "../../../lib/internal/shell/ssh-guard.ts";
import {
	addWaiting,
	type Knowing,
	type Owner,
	verdictsFile,
	type WaitingItem,
	waitingOf,
} from "../../../lib/mesh/waiting.ts";
import { fixture, noNode, startSession } from "./support/mesh.ts";

const QUEST = "QEST-20261213-OSPREY";
const OWNER = { session: "this-session", address: "OSPREY" };

let root: string;
let folder: string;

beforeEach(() => {
	root = mkdtempSync(join(tmpdir(), "own-check-"));
	folder = join(root, "waiting");
});
afterEach(() => {
	vi.unstubAllEnvs();
	rmSync(root, { recursive: true, force: true });
});

const item = (
	id: string,
	doneWhen: Knowing,
	over: Partial<WaitingItem> = {},
): WaitingItem => ({
	id,
	title: `Do ${id}`,
	why: "Only the person has the account",
	minutes: 2,
	window: null,
	quest: QUEST,
	ready: true,
	doneWhen,
	owner: OWNER,
	...over,
});

const waitingOn = (
	quest: () => string | undefined = () => QUEST,
	owner: () => Owner | undefined = () => OWNER,
): Waiting => ({
	folder,
	quest,
	window: () => undefined,
	owner,
});

const idsNow = () => waitingOf(folder, QUEST).map((one) => one.id);

describe("the checks a session judges itself", () => {
	const held = [
		item("signed-in", { check: "test -e signed" }),
		item(
			"plugged",
			{ check: "test -e done" },
			{ ready: false, readyWhen: { check: "test -e plugged" } },
		),
		item("booted", { signal: "boot" }),
		item("said", { by: "person" }),
		item(
			"another's",
			{ check: "true" },
			{ owner: { session: "another", address: "SKIFF" } },
		),
	];

	it("are its own items' checks where no daemon judges: done, and ready for one not yet ready", () => {
		expect(ownChecks(held, OWNER, false)).toEqual([
			{ id: "signed-in", state: "done", check: "test -e signed" },
			{ id: "plugged", state: "done", check: "test -e done" },
			{ id: "plugged", state: "ready", check: "test -e plugged" },
		]);
	});

	it("are only a fenced session's where a daemon judges, which refuses those", () => {
		expect(ownChecks(held, OWNER, true), "the daemon's").toEqual([]);
		const fenced = held.map((one) =>
			one.owner?.session === OWNER.session
				? { ...one, owner: { ...OWNER, sandbox: "strict" as const } }
				: one,
		);
		expect(
			ownChecks(fenced, { ...OWNER, sandbox: "strict" }, true).map(
				(one) => one.id,
			),
			"its own, fenced",
		).toEqual(["signed-in", "plugged", "plugged"]);
		expect(
			[true, false].flatMap((daemon) => ownChecks(fenced, OWNER, daemon)),
			"none to a judge that is not fenced, a daemon there or not",
		).toEqual([]);
	});
});

describe("a look that judges a session's own checks", () => {
	it("settles what its check finds done, makes ready what its check finds ready, and leaves the rest", async () => {
		addWaiting(folder, item("signed-in", { check: "done-1" }));
		addWaiting(folder, item("not-yet", { check: "done-2" }));
		addWaiting(
			folder,
			item(
				"plugged",
				{ check: "done-3" },
				{ ready: false, readyWhen: { check: "ready-3" } },
			),
		);
		addWaiting(
			folder,
			item(
				"both",
				{ check: "done-4" },
				{ ready: false, readyWhen: { check: "ready-4" } },
			),
		);
		const ran: string[] = [];
		const changed = await judgingOwn(waitingOn()).look(async (check) => {
			ran.push(check);
			return check === "done-1" || check === "ready-3" || check === "done-4";
		});

		expect(changed, "it changed what waits").toBe(true);
		expect(ran, "each run, in the file's order; one done isn't asked").toEqual([
			"done-1",
			"done-2",
			"done-3",
			"ready-3",
			"done-4",
		]);
		expect(idsNow(), "the one done has gone").toEqual(["not-yet", "plugged"]);
		expect(
			waitingOf(folder, QUEST).map((one) => one.ready),
			"the one found ready is",
		).toEqual([true, true]);
	});

	it("runs nothing where a daemon judges, nor twice at once, and writes nothing for a quest put down meanwhile", async () => {
		addWaiting(folder, item("signed-in", { check: "done-1" }));
		let loaded: string | undefined = QUEST;
		let pass: (passed: boolean) => void = () => {};
		let runs = 0;
		const own = judgingOwn(waitingOn(() => loaded));
		const held = () => {
			runs += 1;
			return new Promise<boolean>((done) => {
				pass = done;
			});
		};
		const first = own.look(held);
		await vi.waitFor(() => expect(runs, "the first runs").toBe(1));
		expect(await own.look(held), "one look at a time").toBe(false);
		expect(runs, "and no second run").toBe(1);
		loaded = undefined;
		pass(true);
		expect(await first, "nothing written").toBe(false);
		expect(idsNow(), "kept, its quest put down").toEqual(["signed-in"]);

		loaded = QUEST;
		mkdirSync(dirname(verdictsFile(folder)), { recursive: true });
		writeFileSync(verdictsFile(folder), JSON.stringify({ v: 1, items: {} }));
		expect(await own.look(held), "the daemon's to judge").toBe(false);
		expect(runs, "the daemon judges it").toBe(1);
	});

	it("leaves a check written inside a fence to a session that is fenced itself", async () => {
		const fenced = { ...OWNER, sandbox: "strict" as const };
		addWaiting(
			folder,
			item("signed-in", { check: "done-1" }, { owner: fenced }),
		);
		const ran: string[] = [];
		const passes = async (check: string) => {
			ran.push(check);
			return true;
		};
		await judgingOwn(waitingOn()).look(passes);
		expect(ran, "a session taking it up unfenced runs nothing").toEqual([]);
		expect(idsNow(), "and it still waits").toEqual(["signed-in"]);

		await judgingOwn(waitingOn(undefined, () => fenced)).look(passes);
		expect(ran, "a fenced one runs it").toEqual(["done-1"]);
		expect(idsNow(), "and settles it").toEqual([]);
	});

	it("settles only an item that still asks what was run", async () => {
		addWaiting(folder, item("signed-in", { check: "done-1" }));
		const changed = await judgingOwn(waitingOn()).look(async () => {
			// Said again while its check ran, as mesh_wait changes one.
			addWaiting(folder, item("signed-in", { check: "done-2" }));
			return true;
		});
		expect(changed, "nothing changed").toBe(false);
		expect(idsNow(), "the item said again waits").toEqual(["signed-in"]);
	});

	it("keeps what passed when another check can't be run", async () => {
		addWaiting(folder, item("unrun", { check: "done-1" }));
		addWaiting(folder, item("signed-in", { check: "done-2" }));
		await judgingOwn(waitingOn()).look(async (check) => {
			if (check === "done-1") throw new Error("no fence to lay");
			return true;
		});
		expect(idsNow(), "the one not run waits").toEqual(["unrun"]);
	});

	it("runs no more checks once its quest is put down", async () => {
		addWaiting(folder, item("signed-in", { check: "done-1" }));
		addWaiting(folder, item("plugged", { check: "done-2" }));
		let loaded: string | undefined = QUEST;
		const ran: string[] = [];
		await judgingOwn(waitingOn(() => loaded)).look(async (check) => {
			ran.push(check);
			loaded = undefined;
			return true;
		});
		expect(ran, "the one under way ends, no other starts").toEqual(["done-1"]);
		expect(idsNow(), "and nothing is written").toEqual([
			"signed-in",
			"plugged",
		]);
	});

	it("looks once at a time across two loads of one session, the look asked meanwhile run after", async () => {
		addWaiting(folder, item("signed-in", { check: "done-1" }));
		let pass: (passed: boolean) => void = () => {};
		let runs = 0;
		const runner = () => {
			runs += 1;
			return runs === 1
				? new Promise<boolean>((done) => {
						pass = done;
					})
				: Promise.resolve(false);
		};
		const first = judgingOwn(waitingOn()).look(runner);
		await vi.waitFor(() => expect(runs, "the first runs").toBe(1));
		await judgingOwn(waitingOn()).look(runner);
		expect(runs, "a reloaded session's look runs nothing beside it").toBe(1);
		pass(false);
		await first;
		await vi.waitFor(() => expect(runs, "and runs once it ended").toBe(2));
	});

	it("spends no turn of its clock on a tick that falls inside a look", async () => {
		addWaiting(folder, item("signed-in", { check: "done-1" }));
		let pass: (passed: boolean) => void = () => {};
		let runs = 0;
		const runner = () => {
			runs += 1;
			return runs === 1
				? new Promise<boolean>((done) => {
						pass = done;
					})
				: Promise.resolve(false);
		};
		const own = judgingOwn(waitingOn());
		const first = own.look(runner);
		await vi.waitFor(() => expect(runs, "the look runs").toBe(1));
		for (let tick = 1; tick <= 3; tick += 1) await own.tick(runner);
		expect(runs, "no tick ran beside it").toBe(1);
		pass(false);
		await first;
		await own.tick(runner);
		expect(runs, "the first tick after it looks").toBe(2);
	});

	it("asks again on its clock as the desktop paces its own: after a tick, doubling to ten, and from one again after a look", async () => {
		addWaiting(folder, item("signed-in", { check: "done-1" }));
		let runs = 0;
		const never = async () => {
			runs += 1;
			return false;
		};
		const own = judgingOwn(waitingOn());
		const ranAt: number[] = [];
		for (let tick = 1; tick <= 36; tick += 1) {
			const before = runs;
			await own.tick(never);
			if (runs > before) ranAt.push(tick);
		}
		expect(ranAt, "the ticks it ran at").toEqual([1, 3, 7, 15, 25, 35]);

		await own.look(never);
		const before = runs;
		await own.tick(never);
		expect(runs - before, "the next tick after a look").toBe(1);
	});
});

describe("a check run as a command of its session's", () => {
	const place = () => ({ session: "this-session", cwd: root });
	const unguarded = { guard: async () => SSH_GUARD_OFF };

	it("passes only where the command succeeds, in the session's folder, and is stopped at its clock", async () => {
		writeFileSync(join(root, "here"), "");
		const runs = sessionCheck(place(), () => ({ kind: "none" }), unguarded);
		expect(
			[
				await runs("test -e here"),
				await runs("test -e nowhere"),
				await runs("exit 3"),
			],
			"by its exit",
		).toEqual([true, false, false]);
		const brief = sessionCheck(place(), () => ({ kind: "none" }), {
			...unguarded,
			clockMs: 300,
		});
		const began = Date.now();
		expect(await brief("sleep 30; true"), "stopped at its clock").toBe(false);
		expect(Date.now() - began, "and not waited out").toBeLessThan(10_000);
	});

	it("runs it as the session's own commands run: asking nothing on a screen, and inside the fence it draws", async () => {
		const asksNothing =
			'test "$GIT_EDITOR" = true && test "$GIT_TERMINAL_PROMPT" = 0 && test "$PI_SESSION_ID" = this-session';
		// Unset here, so only what the check is handed can say them.
		vi.stubEnv("GIT_EDITOR", "");
		vi.stubEnv("GIT_TERMINAL_PROMPT", "");
		expect(
			await sessionCheck(
				place(),
				() => ({ kind: "none" }),
				unguarded,
			)(asksNothing),
			"its environment asks nothing",
		).toBe(true);

		process.env.OWN_CHECK_PROBE = "1";
		try {
			const reaches = 'test "$OWN_CHECK_PROBE" = 1';
			expect(
				[
					await sessionCheck(
						place(),
						() => ({ kind: "none" }),
						unguarded,
					)(reaches),
					await sessionCheck(
						place(),
						() => ({ kind: "none", asked: "strict" }),
						unguarded,
					)(reaches),
				],
				"a strict session's check is held back from its environment",
			).toEqual([true, false]);
		} finally {
			delete process.env.OWN_CHECK_PROBE;
		}
	});

	it("runs nothing where the session's fence can't be laid", async () => {
		const runs = sessionCheck(
			place(),
			() => ({ kind: "refused", reason: "no fence on this machine" }),
			unguarded,
		);
		expect(await runs(`touch ${join(root, "ran")}`), "not passed").toBe(false);
		expect(existsSync(join(root, "ran")), "nor run").toBe(false);
	});

	it("runs under the ssh guard it is handed, and not at all where that can't be read", async () => {
		const refusing = { refuse: true, machines: ["kestrel"] };
		const named = `test "$${SSH_GUARD_MACHINES}" = kestrel`;
		expect(
			[
				await sessionCheck(place(), () => ({ kind: "none" }), {
					guard: async () => refusing,
				})(named),
				await sessionCheck(place(), () => ({ kind: "none" }), unguarded)(named),
			],
			"the machines it refuses reach the check",
		).toEqual([true, false]);

		const unread = sessionCheck(place(), () => ({ kind: "none" }), {
			guard: () => Promise.reject(new Error("a config that can't be read")),
		});
		expect(await unread(`touch ${join(root, "ran")}`), "not passed").toBe(
			false,
		);
		expect(existsSync(join(root, "ran")), "nor run").toBe(false);
	});

	it("reads each guard after the one before, as its commands' guard is read", async () => {
		const read = { refuse: true, machines: ["kestrel"] };
		const before: (SshGuard | undefined)[] = [];
		const guard = rememberedGuard(async (last) => {
			before.push(last);
			return read;
		});
		await guard();
		await guard();
		expect(before, "the second is handed the first").toEqual([undefined, read]);
	});
});

describe("a session with something waiting on its person", () => {
	it("judges its own check as each run of it ends and as it starts, and the item leaves its file", async () => {
		fixture.paths = {
			...fixture.paths,
			waiting: join(fixture.root, "waiting"),
		};
		const { tools, fire, reload } = await startSession(noNode());
		const mark = join(fixture.root, "he-did-it");
		const ran = join(fixture.root, "its-check-ran");
		const kept = await tools.get("mesh_wait")?.execute("call-w", {
			id: "signed-in",
			title: "Sign in to the registry",
			why: "Only the person has the account",
			minutes: 2,
			steps: ["Open the page", "Sign in"],
			doneWhen: { check: `touch ${ran}; test -e ${mark}` },
		});
		expect(kept?.content[0]?.text, "kept").toContain("signed-in");
		const waits = () =>
			waitingOf(fixture.paths.waiting ?? "", "QEST-20261021-7M6JKG").map(
				(one) => one.id,
			);

		await fire("agent_end");
		await vi.waitFor(
			() => expect(existsSync(ran), "its check ran").toBe(true),
			{ timeout: 10_000 },
		);
		expect(waits(), "not done yet").toEqual(["signed-in"]);

		writeFileSync(mark, "");
		await fire("agent_end");
		await vi.waitFor(() => expect(waits(), "found done").toEqual([]), {
			timeout: 5000,
		});

		await tools.get("mesh_wait")?.execute("call-x", {
			id: "again",
			title: "Sign in to the registry again",
			why: "Only the person has the account",
			minutes: 2,
			steps: ["Open the page", "Sign in"],
			doneWhen: { check: `test -e ${mark}` },
		});
		await reload();
		await vi.waitFor(() => expect(waits(), "done at a start").toEqual([]), {
			timeout: 5000,
		});
	}, 15_000);

	it("judges it on its clock too, with no run of it, and is told what settled", async () => {
		fixture.paths = {
			...fixture.paths,
			waiting: join(fixture.root, "waiting"),
		};
		const { tools, sent } = await startSession(noNode(), {}, [], undefined, 40);
		const mark = join(fixture.root, "he-did-it");
		writeFileSync(mark, "");
		await tools.get("mesh_wait")?.execute("call-w", {
			id: "signed-in",
			title: "Sign in to the registry",
			why: "Only the person has the account",
			minutes: 2,
			steps: ["Open the page", "Sign in"],
			doneWhen: { check: `test -e ${mark}` },
		});

		await vi.waitFor(
			() =>
				expect(
					sent.map(({ message }) => String(message.content)),
					"told once its check passed",
				).toContainEqual(
					expect.stringContaining(
						"No longer waiting on the person: signed-in (Sign in to the registry). A check or the desktop found it done",
					),
				),
			{ timeout: 5000 },
		);
	});
});
