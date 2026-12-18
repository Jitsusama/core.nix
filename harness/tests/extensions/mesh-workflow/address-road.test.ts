/**
 * The mesh's road for words the harness itself puts to one cell: a
 * session on the mesh answers for one over its bus, and what goes
 * through it goes to that cell's address alone, as a finding, with the
 * text untouched.
 */

import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import { findAddressRoad } from "../../../lib/mesh/address-road.ts";
import { shortId } from "../../../lib/mesh/message.ts";
import { folderTransport } from "../../../lib/mesh/transport.ts";
import { fixture, peer, startSession } from "./support/mesh.ts";
import { asker, tiedTo } from "./support/need.ts";
import { closeNodes, node } from "./support/node.ts";

afterEach(closeNodes);

/** The fixture's session beside one live cell, 5HJZ8Z. */
async function besideLive() {
	peer("session-c", ["5HJZ8Z"], []);
	const env = await node(
		[asker, { key: "cell:5HJZ8Z", title: "Carry a Session" }],
		[tiedTo("5HJZ8Z")],
	);
	return startSession(env, { isIdle: () => true });
}

const TEXT = "Two lines are left unticked:\n- [ ] Fit the rudder pin";

describe("the road a session on the mesh opens to one cell", () => {
	it("sends the words as a finding to that cell's address alone, text whole", async () => {
		const { emit } = await besideLive();

		const went = await findAddressRoad({ emit })?.({
			to: "5HJZ8Z",
			text: TEXT,
		});

		expect(went).toMatchObject({ sent: true, reached: ["5HJZ8Z"] });
		const transport = folderTransport(join(fixture.paths.mesh, "messages"));
		const [id] = transport.ids();
		const message = id === undefined ? undefined : transport.read(id);
		expect(message).toMatchObject({
			to: ["@5HJZ8Z"],
			intent: "finding",
			text: TEXT,
		});
		expect(went?.message, "the id its asker keeps").toBe(
			id === undefined ? undefined : shortId({ id }),
		);
	});

	it("sends nothing to what is no cell's address", async () => {
		const { emit } = await besideLive();

		const went = await findAddressRoad({ emit })?.({
			to: "#harness",
			text: TEXT,
		});

		expect(went).toMatchObject({ sent: false, reached: [] });
		expect(went?.said).toContain("«#harness» is no cell's address");
		expect(folderTransport(join(fixture.paths.mesh, "messages")).ids()).toEqual(
			[],
		);
	});
});
