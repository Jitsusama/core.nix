/**
 * A following plain pi whose process has grown by reloading in place:
 * at a lay it starts again through its holder, as a new process on
 * the same log, where it would have reloaded in place once more; and
 * reloads as before, saying why once, where nothing starts it again.
 */

import { mkdirSync, mkdtempSync, rmSync, symlinkSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { createEventBus } from "@earendil-works/pi-coding-agent";
import { afterEach, describe, expect, it } from "vitest";
import {
	follow,
	WAITING_ENTRY,
} from "../../../extensions/reload-workflow/follow.ts";
import { RESTARTING_ENTRY } from "../../../extensions/reload-workflow/start-over.ts";
import { stateDir } from "../../../lib/internal/paths.ts";
import { GROWN_BYTES, type Image } from "../../../lib/internal/reload/grown.ts";
import type { PackageSettings } from "../../../lib/internal/reload/settings.ts";
import { reloadSlot } from "../../../lib/internal/reload/slot.ts";
import {
	isRestartAsk,
	RESTART_ASK,
	type RestartAsk,
} from "../../../lib/internal/session/park.ts";
import { quietFor, until } from "../../support/until.ts";

const QUIET_MS = 40;
const dirs: string[] = [];

/** A process past the bound that has reloaded in place since it began. */
const GROWN: Image = { resident: GROWN_BYTES + 1, reloadedInPlace: true };

afterEach(async () => {
	// Stop the process's follower, so the next test starts on its own.
	await follow({} as never, { hasUI: false } as never, settingsFor(""), () => ({
		root: "",
	}));
	const slot = reloadSlot();
	slot.request = undefined;
	slot.dispatched = false;
	slot.dispatchedAt = undefined;
	slot.awaitingTurn = undefined;
	slot.turnOwed = undefined;
	for (const dir of dirs.splice(0))
		rmSync(dir, { recursive: true, force: true });
	// A turn one case's reload took is not the next case's to wait on.
	rmSync(stateDir("reload-turns"), { recursive: true, force: true });
});

function settingsFor(root: string): PackageSettings {
	return {
		read: () => ["git:example.com/the-package"],
		write: async () => {},
		rootOf: () => root,
	};
}

/**
 * A session running one version of an install whose link has moved
 * onto another, with no extension link changed: the lay a plain pi
 * reloads in place for. `image` is what its process says of itself.
 */
async function laid({
	image,
	answer,
	noLog = false,
}: {
	image: Image;
	/** How its holder answers a restart, if anything here answers one. */
	answer?: (ask: RestartAsk) => void;
	/** It has no log, so nothing can start it again on one. */
	noLog?: boolean;
}) {
	const install = mkdtempSync(join(tmpdir(), "install-"));
	dirs.push(install);
	const was = join(install, "versions", "aaaa");
	const now = join(install, "versions", "bbbb");
	mkdirSync(was, { recursive: true });
	mkdirSync(now, { recursive: true });
	const link = join(install, "current");
	symlinkSync(join("versions", "bbbb"), link);
	const prompted: string[] = [];
	const entries: { type: string; data: unknown }[] = [];
	const notices: string[] = [];
	const asks: RestartAsk[] = [];
	const pi = {
		events: createEventBus(),
		sendUserMessage: (text: string) => prompted.push(text),
		appendEntry: (type: string, data: unknown) => entries.push({ type, data }),
	};
	pi.events.on(RESTART_ASK, (data) => {
		if (!isRestartAsk(data)) return;
		asks.push({ ...data });
		answer?.(data);
	});
	const ctx = {
		hasUI: true,
		isIdle: () => true,
		sessionManager: {
			getSessionId: () => "the-session",
			getSessionFile: () => (noLog ? undefined : "/logs/the-session.jsonl"),
		},
		ui: { notify: (text: string) => notices.push(text) },
	};
	const follower = await follow(
		pi as never,
		ctx as never,
		settingsFor(link),
		() => ({ root: was, install: now }),
		{
			env: {},
			quietMs: QUIET_MS,
			spreadMs: 0,
			extensions: "/nonexistent/extensions",
			restMs: 0,
			image: () => image,
		},
	);
	return { follower, prompted, entries, notices, asks };
}

describe("a plain pi whose process has grown, at a lay", () => {
	it("starts again through its holder rather than reload in place once more", async () => {
		const { follower, prompted, entries, notices, asks } = await laid({
			image: GROWN,
			answer: (ask) => {
				ask.restarting = true;
			},
		});

		follower?.consider();

		await until("the restart is asked for", () => asks.length > 0);
		expect(asks, "the restart names the session's own log").toEqual([
			{ session: "the-session", sessionFile: "/logs/the-session.jsonl" },
		]);
		await quietFor(QUIET_MS, 4);
		expect(prompted, "a reload would keep what the process holds").toEqual([]);
		expect(entries, "the log says what it started again over").toMatchObject([
			{ type: RESTARTING_ENTRY, data: { resident: GROWN.resident } },
		]);
		expect(notices, "nothing rings").toEqual([]);
	});

	it("reloads in place, as before, while it holds no more than the bound", async () => {
		const { follower, prompted, entries, asks } = await laid({
			image: { resident: GROWN_BYTES, reloadedInPlace: true },
			answer: (ask) => {
				ask.restarting = true;
			},
		});

		follower?.consider();

		await until("the reload is asked for", () => prompted.length > 0);
		expect(prompted).toEqual(["/harness reload"]);
		expect(asks, "its holder is asked nothing").toEqual([]);
		expect(entries).toEqual([]);
	});

	it("reloads in place a process that is large and never reloaded so, which a start gives nothing back to", async () => {
		const { follower, prompted, asks } = await laid({
			image: { resident: GROWN_BYTES * 2, reloadedInPlace: false },
			answer: (ask) => {
				ask.restarting = true;
			},
		});

		follower?.consider();

		await until("the reload is asked for", () => prompted.length > 0);
		expect(prompted).toEqual(["/harness reload"]);
		expect(asks, "its holder is asked nothing").toEqual([]);
	});

	it("reloads in place a process that holds little more than at its first lay", async () => {
		const { follower, prompted, asks } = await laid({
			image: { ...GROWN, atFirstLay: GROWN.resident - 1 },
			answer: (ask) => {
				ask.restarting = true;
			},
		});

		follower?.consider();

		await until("the reload is asked for", () => prompted.length > 0);
		expect(prompted).toEqual(["/harness reload"]);
		expect(asks, "a start would give little back").toEqual([]);
	});

	it("leaves a reload somebody asked for while git was, which a start would drop", async () => {
		const { follower, prompted, asks } = await laid({
			image: GROWN,
			answer: (ask) => {
				ask.restarting = true;
			},
		});

		follower?.consider();
		// Asked as the follower reads what came in, before it hands on.
		const theirs = { reason: "try a tree", by: "person", tree: "/a/tree" };
		reloadSlot().request = { ...theirs, by: "person" };

		await quietFor(QUIET_MS, 4);
		expect(asks, "its holder is asked nothing").toEqual([]);
		expect(prompted, "their reload is theirs to run").toEqual([]);
		expect(reloadSlot().request).toEqual(theirs);
	});

	it("reloads in place, and says why once, where its holder can't start it again", async () => {
		const { follower, prompted, entries, notices, asks } = await laid({
			image: GROWN,
			answer: (ask) => {
				ask.why = "its person was at its window in the last ten minutes";
			},
		});

		follower?.consider();

		await until("the reload is asked for", () => prompted.length > 0);
		expect(prompted).toEqual(["/harness reload"]);
		expect(asks, "its holder is asked first").toHaveLength(1);
		expect(entries, "the log says why it reloads").toEqual([
			{
				type: WAITING_ENTRY,
				data: {
					reason:
						"its process has grown past 600 MB, and it can't start again (its person was at its window in the last ten minutes), so it reloads",
					resident: GROWN.resident,
					at: expect.any(String),
				},
			},
		]);
		expect(notices, "nothing rings").toEqual([]);
	});

	it("reloads in place a session with no log, asking nothing of its holder", async () => {
		const { follower, prompted, entries, asks } = await laid({
			image: GROWN,
			noLog: true,
			answer: (ask) => {
				ask.restarting = true;
			},
		});

		follower?.consider();

		await until("the reload is asked for", () => prompted.length > 0);
		expect(prompted).toEqual(["/harness reload"]);
		expect(asks, "with no log there is nothing to start it on").toEqual([]);
		expect(entries, "the log says why it reloads").toMatchObject([
			{
				type: WAITING_ENTRY,
				data: {
					reason:
						"its process has grown past 600 MB, and it has no log to start on, so it reloads",
				},
			},
		]);
	});

	it("reloads in place, asking nothing of its holder, while a turn put off is owed", async () => {
		const { follower, prompted, entries, asks } = await laid({
			image: GROWN,
			answer: (ask) => {
				ask.restarting = true;
			},
		});
		reloadSlot().turnOwed = true;

		follower?.consider();

		await until("the reload is asked for", () => prompted.length > 0);
		expect(prompted).toEqual(["/harness reload"]);
		expect(asks, "a start again would lose the turn owed").toEqual([]);
		expect(entries, "the log says why it reloads").toMatchObject([
			{
				type: WAITING_ENTRY,
				data: {
					reason:
						"its process has grown past 600 MB, and a turn put off waits on it, which a start again would lose, so it reloads",
				},
			},
		]);
	});
});
