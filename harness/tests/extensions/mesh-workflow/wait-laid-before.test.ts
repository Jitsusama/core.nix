/**
 * mesh_wait on a worker machine, said again for an item whose last
 * saying their machine's to-do daemon marked laid at the person's
 * side: the answer reads that mark, says this saying is unconfirmed
 * until the daemon says so again, and names no look to lay beside it.
 */

import { join } from "node:path";
import { describe, expect, it } from "vitest";
import { waitingOf } from "../../../lib/mesh/waiting.ts";
import { takeLaid } from "../../../lib/mesh/waiting-laid.ts";
import {
	agreed,
	dir,
	node,
	useStandInNode,
} from "../../support/worker-node.ts";
import { steward, TO_DO } from "./support/asks.ts";
import { fixture, noNode, startSession, stewarded } from "./support/mesh.ts";

useStandInNode();

const HYPHA = "QEST-20261021-7M6JKG";

const LAID_BEFORE =
	"As it was last said it stood laid at the person's side, by the word of their machine's to-do daemon; said anew, this saying is not confirmed there until that daemon says so again.";

/** A session on a worker machine with mesh_wait, its item written once. */
async function written() {
	stewarded();
	await node(agreed());
	fixture.paths = { ...fixture.paths, waiting: join(fixture.root, "waiting") };
	const { tools } = await startSession({
		...noNode(),
		MYCELIUM_WORKER_SOCKET: join(dir, "worker.sock"),
	});
	const raise = async (params: Record<string, unknown>) =>
		(await tools.get("mesh_wait")?.execute("call-1", params))?.content[0]
			?.text ?? "";
	await raise(TO_DO);
	const folder = fixture.paths.waiting ?? "";
	const [item] = waitingOf(folder, HYPHA);
	/** Their machine's daemon's word for the saying written. */
	const laid = () =>
		takeLaid(
			{ folder, quest: () => HYPHA, owner: () => item?.owner },
			{ want: `to-do:${HYPHA}:eero-login`, raised: item?.said },
		);
	return { raise, laid };
}

describe("a to-do on a worker machine said again once it was laid at the person's side", () => {
	it("is answered by that mark, and as unconfirmed for this saying", async () => {
		const { raise, laid } = await written();
		expect(laid(), "the word is taken").toBe(true);

		const again = await raise(TO_DO);

		expect(again).toContain("Wrote eero-login anew on this machine");
		expect(again).toContain(LAID_BEFORE);
		expect(again).toContain(
			"The person's steward was told of it, and nothing confirms it is at the person's side.",
		);
	});

	it("names no look to lay where its steward was told nothing of it", async () => {
		const { raise, laid } = await written();
		laid();
		steward(true);

		const changed = await raise({ ...TO_DO, title: "Sign in again" });

		expect(changed).toContain(
			`${LAID_BEFORE} The person's steward was told nothing of it as it now stands. Settle it with done: true once it no longer waits.`,
		);
		expect(changed, "the daemon reads it by the same road").not.toContain(
			"show_person",
		);
	});

	it("says nothing of a mark where its last saying had none", async () => {
		const { raise } = await written();

		const again = await raise(TO_DO);

		expect(again).not.toContain("stood laid");
	});
});
