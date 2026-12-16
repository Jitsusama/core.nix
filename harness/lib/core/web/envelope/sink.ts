/**
 * Where anything too large to return goes.
 *
 * A response has a byte budget and an image has none, so
 * captures are written to a private per-session directory and
 * the answer carries the path. This lives beside the paging and
 * artifact rules rather than with the page reader, because
 * everything that outgrows a response needs it: screenshots,
 * traces, network archives, whole DOMs.
 */

import * as fs from "node:fs";
import * as os from "node:os";
import * as path from "node:path";
import { stateDir } from "../../../internal/paths.ts";
import {
	artifactSessionKey,
	claimArtifactDirectory,
} from "../../internal/artifacts/ownership.ts";
import type { SessionRef } from "../../session/index.ts";

/** Where every session's bundle directory is rooted. */
export const BUNDLE_ROOT = stateDir("web-bundles");

/** The last pid-owned temp layout, still swept separately from durable session bundles. */
export const LEGACY_PID_BUNDLE_ROOT = path.join(os.tmpdir(), "pi-web");

/**
 * Where bundles used to be written, still swept so nothing is
 * orphaned.
 *
 * The directory was named after web_read because that was the only
 * thing writing to it. It now holds screenshots, HAR archives, DOM
 * captures and visual baselines from four browser tools, and a
 * person looking at their temp directory to find out what wrote
 * two hundred megabytes there was told the wrong answer.
 *
 * Two of them: the original was hard-coded under /tmp, and the
 * next version moved it under the real temp directory without
 * renaming it.
 */
export const LEGACY_BUNDLE_ROOTS: readonly string[] = [
	"/tmp/pi-web-read",
	path.join(os.tmpdir(), "pi-web-read"),
];

/** Bundle directories are private to the user who made them. */
export const DIR_MODE = 0o700;

/**
 * An artifact's owner writes it and its group may read it. Where it is
 * made nobody but its owner gets to it, the folder above being theirs
 * alone; the group's read is for a copy laid elsewhere, which keeps
 * these bits: one put in a folder shared by group, as a hypha's
 * attachments are, is then read there, and at 0600 it never was. So
 * what a page showed is as open as the folder it is copied into.
 */
export const FILE_MODE = 0o640;

/** Somewhere to put what a response cannot carry. */
export interface BundleSink {
	dir: string;
	/** Write a text artifact and return its path. */
	writeText(name: string, content: string): string;
	/** Write a binary artifact from base64 and return its path. */
	writeBinary(name: string, base64: string): string;
}

/** The caller's stable bundle directory; plain library calls without identity retain their pid. */
export function sessionDir(ref?: SessionRef): string {
	return path.join(BUNDLE_ROOT, encodeURIComponent(artifactSessionKey(ref)));
}

/** A filesystem sink that creates a private bundle dir. */
export function diskSink(root?: string, ref?: SessionRef): BundleSink {
	const owned = root === undefined || ref !== undefined;
	root ??= sessionDir(ref);
	fs.mkdirSync(root, { recursive: true, mode: DIR_MODE });
	if (owned) claimArtifactDirectory(root, ref);
	// The "r-" prefix keeps the temp dir inside root, where the
	// reaper looks, rather than creating a sibling of it.
	const dir = fs.mkdtempSync(path.join(root, "r-"));
	fs.chmodSync(dir, DIR_MODE);
	// A sink a browser session holds for days may find its folder gone:
	// a capture nothing wrote in for a week is aged out (`../aging.ts`).
	// It is made again, so the next write lands rather than failing
	// until the session is opened anew.
	const written = (name: string, write: (filePath: string) => void) => {
		const filePath = path.join(dir, name);
		try {
			write(filePath);
		} catch (error) {
			if (
				!(error instanceof Error && "code" in error && error.code === "ENOENT")
			)
				throw error;
			fs.mkdirSync(dir, { recursive: true, mode: DIR_MODE });
			write(filePath);
		}
		return filePath;
	};
	return {
		dir,
		writeText: (name, content) =>
			written(name, (filePath) =>
				fs.writeFileSync(filePath, content, {
					encoding: "utf-8",
					mode: FILE_MODE,
				}),
			),
		writeBinary: (name, base64) =>
			written(name, (filePath) =>
				fs.writeFileSync(filePath, Buffer.from(base64, "base64"), {
					mode: FILE_MODE,
				}),
			),
	};
}
