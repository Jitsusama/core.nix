/**
 * A send that puts work off to a day or an hour goes, and its sender
 * is told once which words did (lib/mesh/put-off.ts).
 *
 * On 16 December at 20:22Z the person asked for flow and not
 * scheduling: a date stands only where he passed it in. Refused, the
 * send would hold back whatever else it says, as a cause told as fact
 * was refused 2,372 times in a week with no save
 * (mesh-untested-causes.test.ts).
 */

import { join } from "node:path";
import { afterEach, describe, expect, it, vi } from "vitest";
import { folderTransport } from "../../../lib/mesh/transport.ts";
import { fixture, peer, send, startSession } from "./support/mesh.ts";

/** A send's answer to a mesh_send with these arguments. */
async function sent(
	tools: Awaited<ReturnType<typeof startSession>>["tools"],
	args: Record<string, string>,
): Promise<string> {
	const answer = await tools
		.get("mesh_send")
		?.execute("call-1", { to: "p9r1ki", intent: "fyi", ...args });
	return answer?.content[0]?.text ?? "";
}

describe("a send that puts work off to a day", () => {
	afterEach(() => {
		vi.useRealTimers();
	});

	it("goes, and says which words to mend and what an open row is", async () => {
		vi.useFakeTimers({
			now: new Date("2026-12-16T20:25:00Z"),
			toFake: ["Date"],
		});
		peer("session-p", ["P9R1KI"], []);
		const { tools } = await startSession();
		const transport = folderTransport(join(fixture.paths.mesh, "messages"));
		const dated = "The rig's mend is mine by 18:00Z Fri 18 Dec.";

		const answer = await send(tools, "p9r1ki", "fyi", dated);

		expect(answer).toMatch(/^Sent as /);
		expect(answer).toContain(
			'It puts work off to a day or an hour ("The rig\'s mend is mine by 18:00Z Fri 18 Dec.")',
		);
		expect(answer).toContain("only where the person passed it in");
		expect(transport.ids()).toHaveLength(1);

		for (const plain of [
			"The rig's mend merged at 20:07:43Z Wed 16 Dec.",
			"The rig's mend waits on core#13205's merge; no answer in 30 minutes, then I ask.",
			'Joel, 20:22Z Wed 16 Dec: "the rig\'s mend by Fri 18 Dec".',
		]) {
			expect(await send(tools, "p9r1ki", "fyi", plain), plain).not.toContain(
				"puts work off",
			);
		}
		expect(transport.ids()).toHaveLength(4);
	});

	it("says it once: the message that mends it is not read again", async () => {
		vi.useFakeTimers({
			now: new Date("2026-12-16T20:25:00Z"),
			toFake: ["Date"],
		});
		peer("session-p", ["P9R1KI"], []);
		const { tools } = await startSession();
		const transport = folderTransport(join(fixture.paths.mesh, "messages"));
		await sent(tools, { text: "The rig's mend is mine by 18:00Z Fri 18 Dec." });
		const first = transport.ids()[0] ?? "";

		const mended = await sent(tools, {
			text: "The rig's mend keeps its day, Fri 18 Dec, which was passed to me.",
			supersedes: first,
		});

		expect(mended).toMatch(/^Sent as /);
		expect(mended).not.toContain("puts work off");
	});
});
