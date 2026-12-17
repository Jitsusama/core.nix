/**
 * The last words a conversation's viewers are told as its screens let
 * them go: "closed" only of an end for good, so a window may read it as
 * that. On 15 December a window's reader couldn't tell a conversation
 * that quit for good from one its host had only let go, since a park
 * with no screen to keep its viewers on said "Conversation closed" too.
 */
import { describe, expect, it, vi } from "vitest";
import type {
	HostedMode,
	HostedModeOptions,
} from "../../../host/screen/hosted-mode.ts";
import { hostScreens } from "../../../host/screen/screens.ts";
import type { StartupAsker } from "../../../host/screen/startup-ask.ts";
import {
	CLOSED,
	RELEASED,
	STOPPED,
} from "../../../lib/core/viewer/last-words.ts";

/** pi's hosted screen as an end reaches it: it reads keys until its shutdown. */
class StoppingMode implements HostedMode {
	readonly ui = { requestRender: vi.fn() };
	readonly options: HostedModeOptions;

	constructor(options: HostedModeOptions) {
		this.options = options;
	}
	init(): Promise<void> {
		this.options.terminal.start(
			() => {},
			() => {},
		);
		return Promise.resolve();
	}
	run(): Promise<void> {
		return new Promise(() => {});
	}
	readonly shutdown = vi.fn(async () => {
		this.options.terminal.stop();
	});
}

/** A startup question nobody answers until it is cancelled. */
const unanswered: StartupAsker = () => {
	let settle: (label: string | undefined) => void = () => undefined;
	const answer = new Promise<string | undefined>((done) => {
		settle = done;
	});
	return { answer, repaint: vi.fn(), cancel: () => settle(undefined) };
};

function host() {
	const modes: StoppingMode[] = [];
	const screens = hostScreens({
		ask: unanswered,
		create: (_runtime, options) => {
			const mode = new StoppingMode(options);
			modes.push(mode);
			return mode;
		},
		report: vi.fn(),
	});
	const open = async (sessionId: string) => {
		await screens.screens.opened({
			sessionId,
			runtime: { sessionId },
			close: async () => {},
		});
		const mode = modes.at(-1);
		if (!mode) throw new Error(`no screen for ${sessionId}`);
		return mode;
	};
	/** A viewer joined to `sessionId`, and what it was told as it was let go. */
	const watch = (sessionId: string) => {
		const disconnect = vi.fn();
		screens.viewer.attach(
			{ v: 1, id: "r1", op: "attach", sessionId, rows: 40, columns: 120 },
			{ write: vi.fn(), disconnect, edit: vi.fn(), suspend: vi.fn() },
		);
		return disconnect;
	};
	return { ...screens, open, watch };
}

describe("the last words a conversation's viewers are told", () => {
	it("says each word of one kind of end alone", () => {
		expect(CLOSED).toBe("Conversation closed");
		expect(RELEASED).toBe("Conversation released");
		expect(STOPPED).toBe("Conversation stopped, not ended");
	});

	it("say closed only of an end for good, released of a release, and stopped of any other", async () => {
		const screens = host();
		await screens.open("stopped");
		await screens.open("closed");
		await screens.open("unsaid");
		await screens.open("released");
		const stopped = screens.watch("stopped");
		const closed = screens.watch("closed");
		const unsaid = screens.watch("unsaid");
		const released = screens.watch("released");

		await screens.screens.closed("stopped", "host stopped", false);
		await screens.screens.closed("closed", "closed, asked by a test", true);
		await screens.screens.closed("unsaid", "quit");
		await screens.screens.closed(
			"released",
			"released, asked by a test",
			false,
		);

		expect(stopped, "a host's stop").toHaveBeenCalledWith(STOPPED);
		expect(closed, "an end for good").toHaveBeenCalledWith(CLOSED);
		expect(unsaid, "an end not said to be otherwise").toHaveBeenCalledWith(
			CLOSED,
		);
		expect(released, "a release").toHaveBeenCalledWith(RELEASED);
	});

	it("say stopped to a viewer that joined before its screen started, as the conversation parks", async () => {
		const screens = host();
		void screens.screens.askProjectTrust?.("a", "/p", "Trust?", ["Trust"]);
		const early = screens.watch("a");

		await screens.screens.parked("a", () => Promise.resolve());

		expect(early).toHaveBeenCalledWith(STOPPED);
	});

	it("say stopped when pi's screen won't stop for a park", async () => {
		const screens = host();
		const mode = await screens.open("a");
		const watching = screens.watch("a");
		mode.shutdown.mockRejectedValueOnce(new Error("it would not stop"));

		await expect(
			screens.screens.parked("a", () => Promise.resolve()),
		).rejects.toThrow("it would not stop");

		expect(watching).toHaveBeenCalledWith(STOPPED);
	});
});
