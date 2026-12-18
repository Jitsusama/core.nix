/**
 * A session nothing holds says first that it reloads and how it comes
 * back, on each road by which it takes new code: a reload somebody
 * asked for, its follower's own, and a host's reload of one
 * conversation. What it writes stands before pi's reload is called,
 * each step after it is kept as it is taken, and a reload that never
 * landed is said once by the next start that finds its record.
 */

import { mkdirSync, mkdtempSync, rmSync, symlinkSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { reloadThroughHost } from "../../../extensions/reload-workflow/hosted.ts";
import {
	sayNotLanded,
	speaksThrough,
} from "../../../extensions/reload-workflow/says-first.ts";
import { performReload } from "../../../extensions/reload-workflow/transitions.ts";
import {
	type HostReloadRequest,
	installHost,
	withSession,
} from "../../../lib/core/session/index.ts";
import {
	goFirst,
	standingTo,
	versionLaid,
} from "../../../lib/internal/reload/first-back.ts";
import type { PackageSettings } from "../../../lib/internal/reload/settings.ts";
import { reloadSlot } from "../../../lib/internal/reload/slot.ts";
import {
	GOING_ENTRY,
	goingFolder,
	LANDED,
	NOT_LANDED,
	SAID,
	type Went,
	wentOf,
} from "../../../lib/internal/reload/way-back.ts";
import { sessionHost } from "../../support/session-host.ts";

let dir: string;
let link: string;
let uninstall: (() => void) | undefined;
/** What the session's log was given, and what its window was shown. */
let entries: { type: string; data: unknown }[];
let notices: string[];

const settings: PackageSettings = {
	read: () => ["git:example.com/the-package"],
	write: async () => {},
	rootOf: () => link,
};

beforeEach(() => {
	dir = mkdtempSync(join(tmpdir(), "says-first-"));
	mkdirSync(join(dir, "versions", "aaa"), { recursive: true });
	link = join(dir, "current");
	symlinkSync(join(dir, "versions", "aaa"), link);
	entries = [];
	notices = [];
	rmSync(goingFolder(), { recursive: true, force: true });
	const slot = reloadSlot();
	slot.request = undefined;
	slot.dispatched = undefined;
	slot.reloading = undefined;
	slot.performing = undefined;
	slot.landed = undefined;
});
afterEach(() => {
	uninstall?.();
	uninstall = undefined;
	rmSync(dir, { recursive: true, force: true });
});

const pi = {
	appendEntry: (type: string, data?: unknown) => {
		entries.push({ type, data });
	},
};

/** A pi of its own for `session`, whose reload does what `reload` says. */
function plain(session: string, reload: () => Promise<void> | void) {
	const ctx = {
		cwd: dir,
		hasUI: true,
		ui: { notify: (text: string) => notices.push(text) },
		sessionManager: { getSessionId: () => session },
		waitForIdle: async () => {},
		isIdle: () => true,
		hasPendingMessages: () => false,
		reload: async () => reload(),
	};
	speaksThrough(pi, ctx as never, () => versionLaid([link]));
	return ctx;
}

/** What pi's reload does where the new code starts: it leaves its landing. */
const comesUp = () => {
	reloadSlot().landed = () => {};
};

const steps = (went: Went | undefined) => went?.steps.map((one) => one.step);

describe("a reload somebody asked for, in a pi of its own", () => {
	it("writes that it goes and its way back before pi's reload is called", async () => {
		let before: Went | undefined;
		let logged: typeof entries = [];
		const ctx = plain("kestrel", () => {
			before = wentOf("kestrel");
			logged = [...entries];
			comesUp();
		});
		reloadSlot().request = { reason: "try the footer", by: "agent" };

		await performReload(ctx as never, { root: "/running" }, settings);

		expect(before?.going).toMatchObject({
			session: "kestrel",
			by: "agent",
			reason: "try the footer",
			from: "/running",
		});
		expect(before?.going.comesBack).toContain("same session");
		expect(before?.going.byHand).toContain("pi --session kestrel");
		expect(steps(before)).toEqual(["pi's reload was called"]);
		expect(logged).toEqual([
			{
				type: GOING_ENTRY,
				data: expect.objectContaining({
					onto: before?.going.onto,
					byHand: before?.going.byHand,
					record: before?.path,
				}),
			},
		]);
		expect(notices.join(" ")).toContain("pi --session kestrel");
	});

	it("keeps each step it then takes, ending on its landing", async () => {
		const ctx = plain("kestrel", comesUp);
		reloadSlot().request = { reason: "try the footer", by: "person" };

		await performReload(ctx as never, { root: "/running" }, settings);

		expect(steps(wentOf("kestrel"))).toEqual([
			"pi's reload was called",
			"pi's reload returned",
			LANDED,
		]);
	});
});

describe("a reload the session's follower began", () => {
	it("writes the same, shows nothing new, and goes first onto its version", async () => {
		let before: Went | undefined;
		const ctx = plain("kestrel", () => {
			before = wentOf("kestrel");
			comesUp();
		});
		reloadSlot().request = { reason: "the install moved", by: "self" };

		await performReload(ctx as never, { root: "/running" }, settings);

		expect(before?.going).toMatchObject({ by: "self", from: "/running" });
		expect(before?.going.onto).toContain(versionLaid([link]));
		expect(entries.map((entry) => entry.type)).toEqual([GOING_ENTRY]);
		expect(notices).toEqual([]);
		expect(standingTo(versionLaid([link]), "osprey")).toEqual({ is: "go" });
	});
});

describe("a host's reload of one conversation", () => {
	/** A host whose reload of a conversation does what `reload` says. */
	function hostThat(reload: (id: string) => Promise<void>) {
		const { host } = sessionHost({ pid: process.pid, startedAt: Date.now() });
		uninstall = installHost({
			...host,
			reload: (id: string, _request: HostReloadRequest) => reload(id),
		});
		const ctx = {
			cwd: dir,
			hasUI: true,
			ui: { notify: (text: string) => notices.push(text) },
			sessionManager: { getSessionId: () => "a" },
		};
		withSession("a", () =>
			speaksThrough(pi, ctx as never, () => versionLaid([link])),
		);
		return ctx;
	}

	it("writes that it goes and its way back before the host is asked", async () => {
		let before: Went | undefined;
		const ctx = hostThat(async () => {
			before = wentOf("a");
		});

		const reloaded = await withSession("a", () =>
			reloadThroughHost(ctx as never, { reason: "asked", by: "agent" }),
		);

		expect(reloaded, "the host reloaded it").toBe(true);
		expect(before?.going.comesBack).toContain("host");
		expect(steps(before)).toEqual(["its host was asked to reload it"]);
		expect(entries.map((entry) => entry.type)).toEqual([GOING_ENTRY]);
	});

	it("keeps why the host could not, and has the next start say it once", async () => {
		const ctx = hostThat(() => Promise.reject(new Error("its load threw")));

		const reloaded = await withSession("a", () =>
			reloadThroughHost(ctx as never, { reason: "asked", by: "agent" }),
		);

		const went = wentOf("a");
		expect(reloaded, "the host could not reload it").toBe(false);
		expect(went?.steps.at(-1)).toMatchObject({
			step: "its host could not reload it",
			why: "its load threw",
		});
		const told: string[] = [];
		const next = {
			sendMessage: (message: { customType: string; content: string }) => {
				if (message.customType === NOT_LANDED) told.push(message.content);
			},
		};
		const say = () =>
			withSession("a", () =>
				sayNotLanded(next as never, ctx as never, () => "It runs v1."),
			);
		expect([say(), say()]).toEqual([true, false]);
		expect(told).toHaveLength(1);
		expect(told[0]).toContain("its load threw");
	});
});

describe("a start that fails", () => {
	it("ends its record where no runtime started, and stops the rest at once", async () => {
		// pi draws a failed load in the window and its reload resolves.
		const ctx = plain("kestrel", () => {});
		reloadSlot().request = { reason: "the install moved", by: "self" };

		await performReload(ctx as never, { root: "/running" }, settings);

		expect(wentOf("kestrel")?.steps.at(-1)).toMatchObject({
			step: "no runtime of this harness started",
		});
		expect(standingTo(versionLaid([link]), "osprey").is).toBe("stay");
	});

	it("is said once by the next start that finds its record, with its steps", async () => {
		const ctx = plain("kestrel", () => {});
		reloadSlot().request = { reason: "try the footer", by: "agent" };
		await performReload(ctx as never, { root: "/running" }, settings);
		const told: { content: string; display: boolean }[] = [];
		const next = {
			sendMessage: (message: {
				customType: string;
				content: string;
				display: boolean;
			}) => {
				if (message.customType === NOT_LANDED) told.push(message);
			},
		};
		const say = () =>
			sayNotLanded(next as never, ctx as never, () => "It runs v1.");

		expect([say(), say()]).toEqual([true, false]);
		expect(told).toHaveLength(1);
		expect(told[0], "the failure is shown").toMatchObject({ display: true });
		expect(told[0]?.content).toContain("pi's reload was called");
		expect(told[0]?.content).toContain("no runtime of this harness started");
		expect(told[0]?.content).toContain("It runs v1.");
		expect(steps(wentOf("kestrel"))?.at(-1)).toBe(SAID);
	});

	it("is not said by the runtime its own reload is starting", async () => {
		let said: boolean | undefined;
		const ctx = plain("kestrel", () => {
			said = sayNotLanded(
				{ sendMessage: () => {} } as never,
				ctx as never,
				() => "It runs v1.",
			);
			comesUp();
		});
		reloadSlot().request = { reason: "try the footer", by: "agent" };

		await performReload(ctx as never, { root: "/running" }, settings);

		expect(said, "nothing is said while the reload is under way").toBe(false);
		expect(steps(wentOf("kestrel"))?.at(-1)).toBe(LANDED);
	});

	it("keeps what pi's reload threw, where it throws", async () => {
		const ctx = plain("kestrel", () => {
			throw new Error("no such module");
		});
		reloadSlot().request = { reason: "try the footer", by: "agent" };

		await expect(
			performReload(ctx as never, { root: "/running" }, settings),
		).rejects.toThrow("no such module");

		expect(wentOf("kestrel")?.steps.at(-1)).toMatchObject({
			step: "no runtime of this harness started",
			why: expect.stringContaining("no such module"),
		});
	});
});

describe("two sessions at once", () => {
	it("has the second keep its code while the first has not come back", async () => {
		const version = versionLaid([link]);
		goFirst(version, "kestrel");
		let reloads = 0;
		const ctx = plain("osprey", () => {
			reloads += 1;
		});
		const tookBack: string[] = [];
		reloadSlot().request = { reason: "the install moved", by: "self" };

		await performReload(ctx as never, { root: "/running" }, settings, {
			underWay: () => false,
			overruled: () => {},
			tookBack: (reason) => tookBack.push(reason),
		});

		expect(reloads).toBe(0);
		expect(wentOf("osprey")).toBeUndefined();
		expect(reloadSlot().request).toBeUndefined();
		expect(tookBack).toEqual([
			"another session on this machine went first onto what its install has now, and has not come back",
		]);
	});

	it("lets a reload somebody asked for go all the same", async () => {
		goFirst(versionLaid([link]), "kestrel");
		let reloads = 0;
		const ctx = plain("osprey", () => {
			reloads += 1;
			comesUp();
		});
		reloadSlot().request = { reason: "try it anyway", by: "person" };

		await performReload(ctx as never, { root: "/running" }, settings);

		expect(reloads).toBe(1);
	});
});
