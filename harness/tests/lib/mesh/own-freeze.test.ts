/**
 * A session asking its node to freeze it where it stands: the one ask,
 * on a connection of its own, and each way it ends, a refusal, an ask
 * nothing answered while the asker ran, and a thaw.
 */

import { join } from "node:path";
import { describe, expect, it } from "vitest";
import { askFreeze } from "../../../lib/mesh/own-freeze.ts";
import { until } from "../../support/until.ts";
import { dir, node, useStandInNode } from "../../support/worker-node.ts";

/** Bounds short enough for a test, a beat well inside each. */
const QUICK = { withinMs: 60, beatMs: 5, graceMs: 20, stoppedForMs: 10_000 };

describe("asking a node to freeze a session where it stands", () => {
	useStandInNode();
	const room = () => ({ MYCELIUM_WORKER_SOCKET: join(dir, "worker.sock") });

	it("asks it first and only, on a connection of its own, and reads the answer as a thaw", async () => {
		const heard = await node(() => ['{"Ok":"Frozen"}']);

		const answer = await askFreeze(room(), QUICK);

		expect(answer.kind).toBe("thawed");
		expect(heard.connections.map((on) => on.said)).toEqual([
			[{ FreezeOwn: {} }],
		]);
	});

	it("says its node's own words where the freeze is refused", async () => {
		await node(() => [
			'{"Err":"kestrel freezes no parked program, as its configuration doesn\'t declare that its holders do, so park instead"}',
		]);

		expect(await askFreeze(room(), QUICK)).toEqual({
			kind: "refused",
			why: "kestrel freezes no parked program, as its configuration doesn't declare that its holders do, so park instead",
			older: false,
		});
	});

	it("tells a node from before the ask by its refusal", async () => {
		await node(() => [
			'{"Err":"not an ask of the worker socket: unknown variant `FreezeOwn`"}',
		]);

		expect(await askFreeze(room(), QUICK)).toMatchObject({
			kind: "refused",
			older: true,
		});
	});

	it("asks nothing where the machine names no worker socket", async () => {
		expect(await askFreeze({}, QUICK)).toEqual({
			kind: "unasked",
			why: "this machine names no worker socket",
		});
	});

	it("asks nothing where no node listens at the socket named", async () => {
		const answer = await askFreeze(room(), QUICK);

		expect(answer.kind).toBe("unasked");
	});

	it("gives up where no answer comes while it plainly ran, and hangs up", async () => {
		const heard = await node(() => []);
		let hungUp = false;

		const asking = askFreeze(room(), QUICK);
		await until("the ask is heard", () => heard.connections.length === 1);
		heard.connections[0]?.socket.on("close", () => {
			hungUp = true;
		});

		expect(await asking).toEqual({
			kind: "unanswered",
			why: "its node didn't answer in 0 s",
		});
		// A node that froze it after this would find its answer unwritable.
		await until("the node hears the hang-up", () => hungUp);
	});

	it("reads a node that hangs up with no answer, while it ran, as no freeze", async () => {
		await node((_asked, on) => {
			on.socket.end();
			return [];
		});

		expect(await askFreeze(room(), QUICK)).toEqual({
			kind: "unanswered",
			why: "its node hung up without an answer",
		});
	});

	describe("once its clock says it stood stopped", () => {
		/** A monotonic clock a test moves by hand. */
		const clock = () => {
			let at = 0;
			return {
				now: () => at,
				stops: (ms: number) => {
					at += ms;
				},
			};
		};

		it("reads the bound running out as a thaw", async () => {
			const heard = await node(() => []);
			const stood = clock();

			const asking = askFreeze(room(), { ...QUICK, now: stood.now });
			await until("the ask is heard", () => heard.connections.length === 1);
			stood.stops(90_000);

			expect(await asking).toEqual({ kind: "thawed", frozenMs: 90_000 });
		});

		it("reads a hang-up with no answer as a thaw", async () => {
			const stood = clock();
			await node((_asked, on) => {
				stood.stops(42_000);
				on.socket.end();
				return [];
			});

			expect(await askFreeze(room(), { ...QUICK, now: stood.now })).toEqual({
				kind: "thawed",
				frozenMs: 42_000,
			});
		});

		it("still reads a refusal as a refusal", async () => {
			const stood = clock();
			await node(() => {
				stood.stops(42_000);
				return ['{"Err":"kestrel is short of memory: park instead"}'];
			});

			expect(
				await askFreeze(room(), { ...QUICK, now: stood.now }),
			).toMatchObject({ kind: "refused" });
		});

		it("says how long it stood frozen with the answer", async () => {
			const stood = clock();
			await node(() => {
				stood.stops(3_000);
				return ['{"Ok":"Frozen"}'];
			});

			expect(await askFreeze(room(), { ...QUICK, now: stood.now })).toEqual({
				kind: "thawed",
				frozenMs: 3_000,
			});
		});
	});

	it("reads a line that is no answer, while it ran, as no freeze", async () => {
		await node(() => ['{"Ok":"Parked"}']);

		expect(await askFreeze(room(), QUICK)).toEqual({
			kind: "unanswered",
			why: "its node answered what doesn't read",
		});
	});
});
