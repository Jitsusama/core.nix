/**
 * What the person said from outside their windows is kept by the node
 * they spoke through, on their own machine. A machine that names a
 * worker socket runs sessions for them away from it, and its node
 * answers no such ask: there person_needs and /needs say so in one
 * plain line, as what is so and not as a read that failed, and the
 * rest of what waits stands.
 */

import { mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import {
	type NeedsDeps,
	needsCommand,
} from "../../../extensions/mesh-workflow/needs-command.ts";
import {
	ONLY_THE_PERSON_ACTS,
	SAID_KEPT_ELSEWHERE,
	saidRead,
	waitsTrailer,
	whatWaitsText,
	whollyRead,
} from "../../../extensions/mesh-workflow/tools/person.ts";

let dir: string;
beforeEach(() => {
	dir = mkdtempSync(join(tmpdir(), "said-elsewhere-"));
});
afterEach(() => rmSync(dir, { recursive: true, force: true }));

const NOW = Date.parse("2026-12-16T17:00:00Z");

/** A machine that names its node's worker socket. */
const WORKER = { MYCELIUM_WORKER_SOCKET: "/run/mycelium/work-worker.sock" };

/** A machine that names none: the person's own. */
const OWN = {};

/** What a worker machine's node says of `mycelium said`, and how it ends. */
const refused = async () => ({
	stdout: "",
	stderr:
		"mycelium: `mycelium said` is answered by the node the person spoke through, which keeps their words on its own machine and sends them over no link: kestrel's node holds none said to its sessions from elsewhere, and its worker socket answers no such ask.",
	code: 77,
	killed: false,
});

/** A node that lists one thing he said. */
const listed = async () => ({
	stdout: JSON.stringify({
		address: "D4E5F6",
		at: "2026-12-16T16:50:00.000Z",
		text: "Carry on",
	}),
	stderr: "",
	code: 0,
	killed: false,
});

const read = { ok: true, needs: [] } as const;
const noLooks = { ok: true, looks: [] } as const;

describe("what the person said, on a machine that names a worker socket", () => {
	it("reads a node that answers no such ask as keeping none here, not as a failed read", async () => {
		const said = await saidRead(refused, NOW, undefined, WORKER);

		expect(said).toMatchObject({ ok: false, elsewhere: true });
		expect(
			whollyRead({ needs: read, looks: noLooks, said }),
			"nothing went unread",
		).toBe(true);
	});

	it("still reads a failure as one on a machine that names no worker socket", async () => {
		const said = await saidRead(refused, NOW, undefined, OWN);

		expect(said).toMatchObject({ ok: false });
		expect(said).not.toHaveProperty("elsewhere");
		expect(
			whollyRead({ needs: read, looks: noLooks, said }),
			"a failed read leaves it not wholly read",
		).toBe(false);
	});

	it("reads what a worker machine's node does list, should one answer", async () => {
		const said = await saidRead(listed, NOW, undefined, WORKER);

		expect(said.ok && said.said.map((one) => one.text)).toEqual(["Carry on"]);
	});

	it("says so in one line that outlasts a cut, and leaves the rest standing", async () => {
		const waits = {
			needs: read,
			looks: noLooks,
			said: await saidRead(refused, NOW, undefined, WORKER),
		};

		const text = whatWaitsText(waits, NOW);

		expect(SAID_KEPT_ELSEWHERE).toBe(
			"This machine's node keeps no record of what the person said from outside their windows: that is kept and read on their own machine.",
		);
		// The trailer is kept whole however many lines the view is cut by.
		expect(waitsTrailer(waits)).toBe(
			`${SAID_KEPT_ELSEWHERE}\n${ONLY_THE_PERSON_ACTS}`,
		);
		expect(text).toContain("No cell needs the person now.");
		expect(text).toContain("Nothing is on the person's look list.");
		expect(text, "no heading over nothing").not.toContain(
			"What the person said",
		);
		expect(text).not.toContain("couldn't be read");
		expect(text).not.toContain("ended 77");
	});

	it("keeps the trailer as it was where what he said was read, or couldn't be", () => {
		expect(
			waitsTrailer({
				needs: read,
				looks: noLooks,
				said: { ok: true, said: [] },
			}),
		).toBe(ONLY_THE_PERSON_ACTS);
		expect(
			waitsTrailer({
				needs: read,
				looks: noLooks,
				said: { ok: false, reason: "mycelium couldn't be run" },
			}),
		).toBe(ONLY_THE_PERSON_ACTS);
	});
});

describe("/needs on a machine that names a worker socket", () => {
	/** Run /needs there, with nothing else waiting, and say what it told. */
	async function told(env: NodeJS.ProcessEnv): Promise<[string, string][]> {
		const notices: [string, string][] = [];
		const deps: NeedsDeps = {
			exec: async (_command, args) =>
				args[0] === "said"
					? refused()
					: { stdout: "", stderr: "", code: 0, killed: false },
			looks: dir,
			ui: {
				select: async () => undefined,
				confirm: async () => false,
				notify: (message: string, kind?: string) => {
					notices.push([message, kind ?? "info"]);
				},
			},
			now: () => NOW,
			env,
		};
		await needsCommand(deps);
		return notices;
	}

	it("tells him in one line, as no warning, and that nothing waits", async () => {
		expect(await told(WORKER)).toEqual([
			[
				"This machine's node keeps no record of what you said from outside your windows: that is kept and read on your own machine.",
				"info",
			],
			["Nothing waits on you.", "info"],
		]);
	});

	it("still warns where the machine names no worker socket", async () => {
		const notices = await told(OWN);

		expect(notices).toHaveLength(1);
		expect(notices[0]?.[0]).toContain("What you said couldn't be read");
		expect(notices[0]?.[1]).toBe("warning");
	});
});
