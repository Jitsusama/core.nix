/**
 * The mesh's road for a need the harness itself sends: a session on
 * the mesh answers for one over its bus, and what goes through it goes
 * the road mesh_send's `need` takes, as a finding to the live cell that
 * works on what it is about, with the text untouched.
 */

import { join } from "node:path";
import { afterEach, describe, expect, it, vi } from "vitest";
import { lineNeedIn, lineNeedText } from "../../../lib/mesh/line-need.ts";
import { shortId } from "../../../lib/mesh/message.ts";
import { findNeedRoad } from "../../../lib/mesh/need-road.ts";
import { folderTransport } from "../../../lib/mesh/transport.ts";
import {
	fixture,
	fromElsewhere,
	peer,
	session,
	startSession,
} from "./support/mesh.ts";
import { asker, expectSentToNobody, sending, tiedTo } from "./support/need.ts";
import { closeNodes, node } from "./support/node.ts";

afterEach(closeNodes);

/** The fixture's session beside one live cell, 5HJZ8Z, titled `title`. */
async function besideLive(title: string) {
	peer("session-c", ["5HJZ8Z"], []);
	const env = await node(
		[asker, { key: "cell:5HJZ8Z", title }],
		[tiedTo("5HJZ8Z")],
	);
	return startSession(env, { isIdle: () => true });
}

/** A line typed to the fixture's session, as its need carries it. */
const TEXT = lineNeedText({
	at: "2026-12-16T04:25:10.000Z",
	session,
	address: "7M6JKG",
	machine: "kestrel",
	how: "typed",
	words: "a carry should keep its tree's network.\nwhy doesn't it?",
});

describe("the road a session on the mesh opens for a need", () => {
	it("sends it as a finding to the live cell that works on it, text whole", async () => {
		const { emit } = await besideLive("Carry a Session");

		const went = await findNeedRoad({ emit })?.({ about: "carry", text: TEXT });

		expect(went).toMatchObject({ sent: true, reached: ["5HJZ8Z"] });
		expect(went?.said).toContain("went to 5HJZ8Z");
		const transport = folderTransport(join(fixture.paths.mesh, "messages"));
		const [id] = transport.ids();
		const message = id === undefined ? undefined : transport.read(id);
		expect(message).toMatchObject({ to: ["@5HJZ8Z"], intent: "finding" });
		expect(went?.message, "the id the session is told").toBe(
			id === undefined ? undefined : shortId({ id }),
		);
		expect(lineNeedIn(message?.text ?? "")?.words).toBe(
			"a carry should keep its tree's network.\nwhy doesn't it?",
		);
	});

	/** The one message the fixture's session sent, as the mesh keeps it. */
	const theSent = () => {
		const transport = folderTransport(join(fixture.paths.mesh, "messages"));
		const [id] = transport.ids();
		return id === undefined ? undefined : transport.read(id);
	};

	it("says its message bears a typed line, for a node to judge where it may go", async () => {
		const { emit } = await besideLive("Carry a Session");

		await findNeedRoad({ emit })?.({ about: "carry", text: TEXT });

		expect(theSent()?.bears).toBe("typed-line");
	});

	it("is the only sender of that word: a model's own send says no such thing", async () => {
		const { tools } = await besideLive("Carry a Session");

		await sending(tools, {
			to: "need",
			intent: "finding",
			text: "Does a carry keep its tree?",
			about: "carry",
			bears: "typed-line",
		});

		expect(theSent()).toMatchObject({ to: ["@5HJZ8Z"], intent: "finding" });
		expect(theSent()?.bears, "a word a model wrote").toBeUndefined();
	});

	// News to the one cell whose question this peer took up is taken for
	// its answer; a line the harness carries is nobody's answer.
	it("answers no question the cell it reaches asked this session", async () => {
		const { emit, sent } = await besideLive("Carry a Session");
		fromElsewhere({
			from: "5HJZ8Z",
			intent: "question",
			to: ["@7M6JKG"],
			text: "which tree did the carry leave?",
		});
		await vi.waitFor(() => expect(sent).toHaveLength(1));

		const went = await findNeedRoad({ emit })?.({ about: "carry", text: TEXT });

		expect(went).toMatchObject({ sent: true, reached: ["5HJZ8Z"] });
		expect(went?.said).not.toContain("It answers");
		const transport = folderTransport(join(fixture.paths.mesh, "messages"));
		const need = transport
			.ids()
			.map((id) => transport.read(id))
			.find((message) => message?.intent === "finding");
		expect(need).toMatchObject({ to: ["@5HJZ8Z"] });
		expect(need).not.toHaveProperty("re");
	});

	it("hands back the mesh's refusal where no cell works on it", async () => {
		const { emit } = await besideLive("Carry a Session");

		const went = await findNeedRoad({ emit })?.({ about: "fonts", text: TEXT });

		expect(went).toMatchObject({ sent: false, reached: [] });
		expect(went?.said).toContain("Not sent: no word of its about");
		expectSentToNobody();
	});
});
