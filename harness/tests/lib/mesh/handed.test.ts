/**
 * What the mesh hands a session is said on the session's bus as it is
 * handed, since pi tells an extension of a message only where a run
 * reads it: a note put in while the session rests is told to none.
 */

import { describe, expect, it } from "vitest";
import { onHanded, sayHanded } from "../../../lib/mesh/handed.ts";
import type { Message } from "../../../lib/mesh/message.ts";
import { fakePi } from "../../support/fake-pi.ts";

const NEED: Message = {
	v: 1,
	id: "1797492734081-K3STRL-1-29475cbb",
	at: "2026-12-17T07:32:14.081Z",
	from: "K3STRL",
	to: ["@T3RN01"],
	intent: "finding",
	text: "the tide table for December is wrong",
	pid: 1,
	bears: "typed-line",
};

describe("what the mesh hands a session", () => {
	it("is heard as it was said, each message whole", () => {
		const bus = fakePi().events;
		const heard: Message[][] = [];
		onHanded(bus, (messages) => heard.push([...messages]));

		sayHanded(bus, [NEED]);

		expect(heard).toEqual([[NEED]]);
	});

	it("is heard by nobody once its hearer stops", () => {
		const bus = fakePi().events;
		const heard: Message[][] = [];
		const stop = onHanded(bus, (messages) => heard.push([...messages]));

		stop();
		sayHanded(bus, [NEED]);

		expect(heard).toEqual([]);
	});

	it("says nothing where nothing was handed", () => {
		const bus = fakePi().events;
		const heard: Message[][] = [];
		onHanded(bus, (messages) => heard.push([...messages]));

		sayHanded(bus, []);

		expect(heard).toEqual([]);
	});

	it("takes nothing said there that is no message", () => {
		const bus = fakePi().events;
		const heard: Message[][] = [];
		onHanded(bus, (messages) => heard.push([...messages]));

		bus.emit("agentic-harness.pi/mesh/handed", {
			messages: [{ id: 7 }, "words", NEED],
		});
		bus.emit("agentic-harness.pi/mesh/handed", "words");

		expect(heard).toEqual([[NEED]]);
	});
});
