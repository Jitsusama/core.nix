/**
 * A session on a worker machine asking its node to mark its hold
 * parked and wake it at a time: the one ask that carries the time its
 * quiet runs out to the only thing that may wake it there. Apart from
 * laid.test.ts, which is at its length.
 */

import { join } from "node:path";
import { describe, expect, it } from "vitest";
import { parkOwn } from "../../../../lib/internal/reload/laid.ts";
import { dir, node, useStandInNode } from "../../../support/worker-node.ts";

const AT = "2026-12-18T00:12:52.416Z";

describe("asking a node to park a session's hold until a time", () => {
	useStandInNode();
	const socket = () => join(dir, "worker.sock");

	it("names the time in the park's own ask, on a connection of its own", async () => {
		const heard = await node(() => ['{"Ok":"Parked"}']);

		expect(await parkOwn(socket(), AT)).toEqual({ ok: true });
		expect(heard.connections.map((on) => on.said)).toEqual([
			[{ ParkOwn: { wakes_at: AT } }],
		]);
	});

	it("names no time where none was given, so its node keeps none for the hold", async () => {
		const heard = await node(() => ['{"Ok":"Parked"}']);

		expect(await parkOwn(socket(), undefined)).toEqual({ ok: true });
		expect(
			heard.connections.map((on) => on.said),
			"a carry's landing parks a session that named no time",
		).toEqual([[{ ParkOwn: {} }]]);
	});

	// Only a refusal is the node's word that the hold isn't parked: a
	// carry's landing takes back what a wake starts the hold with on
	// that word alone (lib/internal/carry/parked-lands.ts).
	it("says its node's own words where the park is refused", async () => {
		await node(() => ['{"Err":"kestrel: this process runs in no hold here"}']);

		expect(await parkOwn(socket(), AT)).toEqual({
			ok: false,
			why: "kestrel: this process runs in no hold here",
		});
	});

	it.each([
		["another ask's answer", '{"Ok":"Ending"}'],
		["a line that doesn't read", "{"],
	])(
		"takes %s as no park, and as no word that it isn't parked",
		async (_what, line) => {
			await node(() => [line]);

			expect(await parkOwn(socket(), AT)).toEqual({
				ok: false,
				why: "its node answered what doesn't read",
				unanswered: true,
			});
		},
	);

	it("says what failed, and that its node never said, where it doesn't answer in time", async () => {
		await node(() => []);

		const answer = await parkOwn(socket(), AT, 100);

		expect(answer).toEqual({
			ok: false,
			why: "its node didn't answer in 0 s",
			unanswered: true,
		});
	});

	it("says its node never said where it hangs up or isn't there", async () => {
		await node((_asked, on) => {
			on.socket.destroy();
			return [];
		});

		expect(await parkOwn(socket(), AT), "hung up").toEqual({
			ok: false,
			why: "its node hung up without an answer",
			unanswered: true,
		});
		expect(
			await parkOwn(join(dir, "none.sock"), AT),
			"no socket",
		).toMatchObject({ ok: false, unanswered: true });
	});
});
