/**
 * A run's settle reaches the carrying an ordered carry waits in,
 * through a whole session: pi's `agent_settled` is heard by the
 * session's runs (peer/runs.ts), which say it to the carrying its
 * state holds (peer/state.ts, peer/order-stands.ts). With either link
 * dropped a waiting carry still goes, at its next look and up to half
 * a second later, so nothing else would say the link is gone.
 */

import { describe, expect, it, vi } from "vitest";
import { noNode, startSession } from "./support/mesh.ts";

// How often the carrying a session's orders are taken by was told of
// a settle.
const told = vi.hoisted(() => ({ settles: 0 }));
vi.mock(
	"../../../extensions/mesh-workflow/ordered-carry.ts",
	async (importOriginal) => {
		const carry =
			await importOriginal<
				typeof import("../../../extensions/mesh-workflow/ordered-carry.ts")
			>();
		return {
			...carry,
			createOrderedCarrying: (
				...args: Parameters<typeof carry.createOrderedCarrying>
			) => {
				const made = carry.createOrderedCarrying(...args);
				return {
					...made,
					settled: () => {
						told.settles += 1;
						made.settled();
					},
				};
			},
		};
	},
);

/** Lets what a settle put off until it was said run. */
const said = () => new Promise<void>((done) => setImmediate(done));

describe("a session's run settling", () => {
	it("is said to the carrying its orders wait in, once the settle has been said", async () => {
		const { fire } = await startSession(noNode());
		told.settles = 0;

		await fire("agent_settled", { aborted: false });
		const within = told.settles;
		await said();

		expect(within, "never from within the settle").toBe(0);
		expect(told.settles).toBe(1);
	});
});
