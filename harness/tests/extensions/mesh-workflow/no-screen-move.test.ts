/**
 * A move to plain pi asked of a hosted session with no screen of pi's,
 * as the session meets it: taken only where its machine's node says it
 * laid the steer for its person, since the window that shows such a
 * session is not pi's and only its person takes it back to pi's screen.
 * A session pi draws takes the move by the name its file claims, as it
 * always has.
 */

import { mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { afterEach, expect, it, vi } from "vitest";
import { withSession } from "../../../lib/core/session/index.ts";
import {
	boundWithNoScreen,
	forgetNoScreen,
} from "../../../lib/internal/session/no-screen.ts";
import { createPresences } from "../../../lib/mesh/presence.ts";
import { inboxOf } from "../../../lib/mesh/steer.ts";
import { markingNode } from "../../lib/mesh/support/marking-node.ts";
import { hosted, inHost, peer, stops } from "./support/hosted.ts";

vi.mock("../../../lib/mesh/present.ts", () => ({
	keepPresent() {},
	whenPresent: () => () => {},
}));

/** How long steering's first look, made as a start ends, is waited for. */
const STEER_TAKEN_MS = 6000;

const ID = "alpha-AAAAAAAA";

/** The one steer the stand-in node says it laid for the person. */
const LAID = "2-move.json";

afterEach(() => withSession(ID, () => forgetNoScreen()));

/**
 * A hosted conversation, bound with no screen where `noScreen`, on a
 * machine whose node knows the word and laid only {@link LAID}.
 */
async function conversation(noScreen: boolean) {
	hosted.paths = { ...hosted.paths, steer: join(hosted.root, "steer") };
	const runtime = join(hosted.root, "run");
	mkdirSync(join(runtime, "mycelium"), { recursive: true });
	const node = await markingNode(
		join(runtime, "mycelium", "work.sock"),
		(asked) => {
			const steer = asked.WasSteered;
			const laid =
				typeof steer === "object" &&
				steer !== null &&
				"name" in steer &&
				steer.name === LAID;
			return JSON.stringify({
				Ok: { WasSteered: laid ? { surface: "portal", at: 5 } : null },
			});
		},
	);
	stops.push(() => node.close());
	await inHost();
	if (noScreen) withSession(ID, () => boundWithNoScreen());
	const session = await peer(
		ID,
		[],
		{},
		{ MYCELIUM_REALM: "work", XDG_RUNTIME_DIR: runtime },
	);
	const presences = createPresences(join(hosted.paths.mesh, "presence"));
	const address = presences.of(ID)?.addresses[0] ?? "";
	const inbox = inboxOf(hosted.paths.steer ?? "", address);
	mkdirSync(inbox, { recursive: true });
	return {
		told: () => session.messages.map((one) => one.content).join("\n"),
		moving: () => presences.of(ID)?.moving?.to,
		put: (name: string) =>
			writeFileSync(
				join(inbox, name),
				JSON.stringify({ act: "move", to: "pi", from: "joel" }),
			),
	};
}

it("takes a move to plain pi, where it has no screen of pi's, only on its node's word that it laid it", async () => {
	const { told, moving, put } = await conversation(true);

	put("1-move.json");
	await vi.waitFor(
		() =>
			expect(told()).toContain(
				"A steer asking to move this session lay in its steer inbox under the person's name. It was not taken.",
			),
		{ timeout: STEER_TAKEN_MS },
	);
	expect(moving(), "one its node laid nothing for").toBeUndefined();

	put(LAID);
	await vi.waitFor(() => expect(moving()).toBe("pi"), {
		timeout: STEER_TAKEN_MS,
	});
}, 20_000);

it("takes a move to plain pi by the name its file claims where pi draws its screen, as before", async () => {
	const { moving, put } = await conversation(false);

	put("1-move.json");

	await vi.waitFor(() => expect(moving()).toBe("pi"), {
		timeout: STEER_TAKEN_MS,
	});
}, 20_000);
