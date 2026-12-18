/**
 * What a host says before it restarts itself: how many conversations it
 * holds by state, how each comes back, what stands if the next host
 * never starts, and each that cannot come back, with why.
 */
import { describe, expect, it, vi } from "vitest";
import {
	drawnWhole,
	type Holding,
	restartSaid,
	restartStep,
	wayBack,
} from "../../../host/service/way-back.ts";

const ROSTER = "/state/host-rosters/work-attended.json";
const A = "0a000000-0000-4000-8000-00000000000a";
const B = "0b000000-0000-4000-8000-00000000000b";
const C = "0c000000-0000-4000-8000-00000000000c";

/** What a host holds, each conversation's hold beside its session file. */
function holding(overrides: Partial<Holding> = {}): Holding {
	const held = overrides.held ?? [];
	return {
		held,
		holds: held.map(({ id }) => ({ sessionId: id, file: `/logs/${id}.jsonl` })),
		inChild: () => false,
		failed: [],
		gone: () => false,
		roster: ROSTER,
		...overrides,
	};
}

describe("wayBack", () => {
	it("says an idle conversation is parked and comes back from the roster", () => {
		const back = wayBack(holding({ held: [{ id: A, state: "idle" }] }));

		expect(back.cannot, "none that cannot come back").toBe(0);
		expect(back.journal).toEqual([
			`It holds 1 conversation, 1 idle, and each can come back: it is parked as the host stops and taken up again as the next host starts, from its hold in "${ROSTER}", and a window on one joins it again by itself.`,
			`If the next host doesn't start, every hold stays in that roster, which names each conversation's session file, and starting the host again resumes them all. Plain pi refuses a log a roster holds, so pi --session with that file opens one by hand only once its entry is taken out of the roster.`,
		]);
		expect(back.notice).toBe(
			`pi-host: this host restarts. It holds 1 conversation, 1 idle. Each is parked and comes back as the host starts again, and this window joins its own by itself. If the host doesn't start, each stays held in "${ROSTER}".`,
		);
	});

	it("says a busy conversation's turn is cut and carried on", () => {
		const back = wayBack(
			holding({
				held: [
					{ id: A, state: "busy" },
					{ id: B, state: "idle" },
				],
			}),
		);

		expect(back.cannot).toBe(0);
		expect(back.journal[0]).toBe(
			`It holds 2 conversations, 1 busy and 1 idle, and each can come back: it is parked as the host stops and taken up again as the next host starts, from its hold in "${ROSTER}", and a window on one joins it again by itself. A turn the stop cuts off is carried on by the next host, and background work it ends is named in the restart's own line.`,
		);
		expect(back.notice).toContain(
			"It holds 2 conversations, 1 busy and 1 idle.",
		);
	});

	it("counts one parked in the host with one resting parked on the roster alone", () => {
		const back = wayBack(
			holding({
				held: [{ id: A, state: "parked" }],
				holds: [
					{ sessionId: A, file: "/logs/a.jsonl" },
					{ sessionId: B, file: "/logs/b.jsonl" },
				],
			}),
		);

		expect(back.cannot).toBe(0);
		expect(back.journal[0]).toContain("It holds 2 conversations, 2 parked,");
	});

	it("says one in a process of its own runs on for the next host to take up", () => {
		const back = wayBack(
			holding({
				held: [{ id: A, state: "idle" }],
				holds: [
					{ sessionId: A, file: "/logs/a.jsonl" },
					{ sessionId: B, file: "/logs/b.jsonl" },
				],
				inChild: (id) => id === B,
			}),
		);

		expect(back.journal[0]).toBe(
			`It holds 2 conversations, 1 idle and 1 in a process of its own, and each can come back: it is parked as the host stops and taken up again as the next host starts, from its hold in "${ROSTER}", and a window on one joins it again by itself. One in a process of its own runs on through the stop, and the next host takes it up.`,
		);
	});

	it("names one whose session file is gone, with why, and counts it", () => {
		const back = wayBack(
			holding({
				held: [
					{ id: A, state: "idle" },
					{ id: B, state: "idle" },
				],
				gone: (file) => file === `/logs/${B}.jsonl`,
			}),
		);

		expect(back.cannot).toBe(1);
		expect(back.journal[0]).toContain(
			"It holds 2 conversations, 2 idle, and 1 cannot come back: each other is parked",
		);
		expect(back.journal[2]).toBe(
			`1 cannot come back: 0000000B (${B}), since its session file "/logs/${B}.jsonl" is gone, so the next start drops its hold.`,
		);
		expect(back.notice).toContain(
			`1 cannot come back: 0000000B (${B}), since its session file "/logs/${B}.jsonl" is gone, so the next start drops its hold.`,
		);
	});

	it("names one the host runs that the roster does not hold", () => {
		const back = wayBack(
			holding({
				held: [
					{ id: A, state: "idle" },
					{ id: B, state: "idle" },
				],
				holds: [{ sessionId: A, file: "/logs/a.jsonl" }],
			}),
		);

		expect(back.cannot).toBe(1);
		expect(back.journal[2]).toBe(
			`1 cannot come back: 0000000B (${B}), since the roster holds no entry for it, so no start resumes it.`,
		);
	});

	it("names one this host could not resume, apart from those that cannot come back", () => {
		const back = wayBack(
			holding({
				held: [
					{ id: A, state: "idle" },
					{ id: B, state: "parked" },
				],
				holds: [
					{ sessionId: A, file: "/logs/a.jsonl" },
					{ sessionId: B, file: "/logs/b.jsonl" },
					{ sessionId: C, file: "/logs/c.jsonl" },
				],
				failed: [
					{ sessionId: B, reason: new Error("pi would not open it\nat x") },
					{ sessionId: C, reason: "its log holds another conversation" },
				],
			}),
		);

		expect(back.cannot, "tried again, so not counted as lost").toBe(0);
		expect(back.journal[0]).toContain(
			"It holds 3 conversations, 1 idle and 2 held but not running,",
		);
		expect(back.journal[2]).toBe(
			`2 held but not running may stay so, since this host could not resume them as it started and the next start tries again: 0000000B (${B}): pi would not open it; 0000000C (${C}): its log holds another conversation.`,
		);
		expect(back.notice).toContain("2 held but not running may stay so");
	});

	it("says a host holding nothing has nothing to bring back", () => {
		const back = wayBack(holding());

		expect(back.cannot).toBe(0);
		expect(back.journal).toEqual([
			"It holds no conversation, so nothing waits on the next host.",
		]);
		expect(back.notice).toBe(
			"pi-host: this host restarts. It holds no conversation.",
		);
	});

	it("keeps a session file's own characters from ending the line or moving a cursor", () => {
		const file = '/logs/a".jsonl\n\u001b[2J';
		const back = wayBack(
			holding({
				held: [{ id: A, state: "idle" }],
				holds: [{ sessionId: A, file }],
				gone: () => true,
			}),
		);

		for (const said of [...back.journal, back.notice]) {
			expect(said).not.toContain("\n");
			expect(said).not.toContain("\u001b");
		}
	});
});

describe("drawnWhole", () => {
	it("turns the window's line wrap on before the sentence, since pi draws its screen with it off", () => {
		// A window of 160 columns showed the sentence's first 160 characters
		// and no word of what stands if the host doesn't start.
		expect(drawnWhole("pi-host: this host restarts.")).toBe(
			"\u001b[?7hpi-host: this host restarts.",
		);
	});
});

describe("restartStep", () => {
	it("says each step under one opening, so the journal shows what was tried", () => {
		const said: string[] = [];
		const step = restartStep((line) => said.push(line));

		step("parking 2 conversations");

		expect(said).toEqual(["Restart step: parking 2 conversations"]);
	});

	it("says nothing where the host has no journal to say it in", () => {
		expect(() => restartStep(undefined)("parking")).not.toThrow();
	});
});

describe("restartSaid", () => {
	const RESTARTING =
		"Restarting once every conversation settled, as the install moved";

	/** A host that reports to `said`, with the way back its serving gives. */
	function host(lines?: readonly string[]) {
		const said: string[] = [];
		return {
			said,
			host: {
				report: (line: unknown) => {
					said.push(String(line));
				},
				serving: {
					restartComing: () => undefined,
					...(lines ? { wayBack: () => lines } : {}),
				},
			},
		};
	}

	it("says the restart, then the way back, then each step systemd's restart takes", async () => {
		const { said, host: restarting } = host(["It holds 1 conversation."]);
		const restart = vi.fn(async () => {
			expect(said.at(-1), "said before it is asked").toBe(
				"Restart step: asking systemd for the restart, without waiting for it",
			);
		});

		await restartSaid(restarting, { restart }, RESTARTING);

		expect(restart).toHaveBeenCalledOnce();
		expect(said).toEqual([
			RESTARTING,
			"It holds 1 conversation.",
			"Restart step: asking systemd for the restart, without waiting for it",
			"Restart step: systemd has the restart queued, and stops the host for it",
		]);
	});

	it("says a Mac's host stops to exit, and leaves the rest to the stop's own steps", async () => {
		const { said, host: restarting } = host(["It holds 1 conversation."]);

		await restartSaid(
			restarting,
			{ restart: async () => undefined, exits: true },
			RESTARTING,
		);

		expect(said).toEqual([
			RESTARTING,
			"It holds 1 conversation.",
			"Restart step: stopping as a stop signal would, to exit for launchd to start the host again",
		]);
	});

	it("says a refused restart was refused, and passes the refusal on", async () => {
		const { said, host: restarting } = host(["It holds 1 conversation."]);
		const refused = new Error("Failed to restart: Access denied\nmore");

		await expect(
			restartSaid(
				restarting,
				{
					restart: async () => {
						throw refused;
					},
				},
				RESTARTING,
			),
		).rejects.toBe(refused);

		expect(said.at(-1)).toBe(
			"Restart step: the restart was refused, so the host runs on and no window is told: Failed to restart: Access denied",
		);
	});

	it("restarts all the same where saying the way back throws, reporting why", async () => {
		const said: unknown[] = [];
		const restart = vi.fn(async () => undefined);

		await restartSaid(
			{
				report: (line) => {
					said.push(line);
				},
				serving: {
					restartComing: () => undefined,
					wayBack: () => {
						throw new Error("the roster can't be read");
					},
				},
			},
			{ restart },
			RESTARTING,
		);

		expect(restart).toHaveBeenCalledOnce();
		expect(said[1]).toMatchObject({
			message: "The host couldn't say how what it holds comes back",
			cause: { message: "the roster can't be read" },
		});
	});

	it("says the restart and its steps of a host that can't say its way back", async () => {
		const { said, host: restarting } = host();

		await restartSaid(
			restarting,
			{ restart: async () => undefined },
			RESTARTING,
		);

		expect(said).toEqual([
			RESTARTING,
			"Restart step: asking systemd for the restart, without waiting for it",
			"Restart step: systemd has the restart queued, and stops the host for it",
		]);
	});
});
