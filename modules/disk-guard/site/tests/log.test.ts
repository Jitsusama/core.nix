// The log and the stores as the disk's page draws them: what each drive
// was written a day and how worn it is, a drive followed from day to day by
// the kernel's name for it, what memory the machine swapped out, said once,
// and what keeps the Nix store, for the day in day.ts and for the days a
// machine's drives come and go on.

import assert from "node:assert/strict";
import { test as it } from "node:test";
import { logOf, storesOf } from "../draw.ts";
import { at, GIB, read, theDay, told } from "./day.ts";
import { MIB, NOW, withDrive, words, written } from "./drawn.ts";

it("the log says what the drive was written a day, at the most, and how worn it is", () => {
  const said = words(logOf(read(), NOW));
  assert.ok(
    said.includes(
      "1.7 TiB a day written to the drive over the nine days kept before the newest, and 2.2 TiB at the most, on 8 Dec.",
    ),
    `the log should open on the drive's writes a day, not ${said}`,
  );
  assert.ok(
    said.includes("On 10 Dec, the newest day kept, 661.2 GiB. Days are UTC's."),
    "the newest day should be said apart, as the drive's own writes and no more",
  );
  assert.ok(
    said.includes(
      "11 in a hundred of the drive's rated life is used, after 63.3 TiB written in 1,161 hours powered on.",
    ),
    "the drive's wear should be said as it last said it",
  );
  assert.ok(!said.includes("nvme0n1"), "one drive needs no name to be told from another");
});

it("what memory swapped out is said once, of the machine, and as no part of a drive's writes", () => {
  const one = words(logOf(read(), NOW));
  assert.ok(
    one.endsWith(
      "On 10 Dec the machine swapped 111.8 GiB of memory out, " +
        "which is among what a drive was written where swap is on one.",
    ),
    `the log should close on what the machine swapped out, not ${one}`,
  );
  // A second drive written under a gigabyte a day, on a day 111.8 GiB was swapped out.
  const drawn = logOf(read(told({ written: withDrive("sda", 1e9) })), NOW);
  const said = words(drawn);
  assert.equal(said.match(/swapped/gu)?.length, 1, "with two drives it is still said once");
  assert.ok(
    said.includes("On 10 Dec, the newest day kept, 953.7 MiB. Days are UTC's."),
    `the second drive's newest day should be its own writes alone, not ${said}`,
  );
  assert.ok(
    said.includes("On 10 Dec, the newest day kept, 661.2 GiB. Days are UTC's."),
    "and the first drive's its own",
  );
  assert.ok(!drawn.includes('class="swapped"'), "and no bar of a drive's chart marks it");
  const dry = written().map((each) => ({ ...each, swapped_out_bytes: 0 }));
  assert.ok(
    !logOf(read(told({ written: dry })), NOW).includes("swapped"),
    "a day nothing was swapped out on says nothing of it",
  );
});

it("the log says each drive by its name where there are two, and waits where no day is kept", () => {
  const drawn = logOf(read(told({ written: withDrive("mmcblk0", 1e9) })), NOW);
  assert.ok(
    drawn.includes("written to <code>mmcblk0</code> over") &&
      drawn.includes("written to <code>nvme0n1</code> over"),
    "each drive should be said by the kernel's name for it",
  );
  assert.ok(
    drawn.includes("of <code>nvme0n1</code>&#39;s rated life is used"),
    "and its wear under the same name",
  );
  assert.equal(
    words(logOf(read(told({ written: [] })), NOW)),
    "The guard keeps each day's writes here once it has run a day.",
    "with no day kept, the log says what will fill it",
  );
});

it("a drive there on only some days keeps a tally of its own, and leaves the others' alone", () => {
  // A card in for two days, whose name sorts before the drive's, so it leads those days' lists.
  const card = withDrive("mmcblk0", 3 * MIB, ["2026-12-03", "2026-12-05"]);
  const said = words(logOf(read(told({ written: card })), NOW));
  assert.ok(
    said.includes(
      "1.7 TiB a day written to nvme0n1 over the nine days kept before the newest, and 2.2 TiB at the most, on 8 Dec.",
    ),
    `the drive's tally should be as it is with no card, not ${said}`,
  );
  assert.ok(
    said.includes(
      "11 in a hundred of nvme0n1's rated life is used, after 63.3 TiB written in 1,161 hours powered on.",
    ),
    "and its wear its own",
  );
  assert.ok(
    said.includes(
      "3.0 MiB a day written to mmcblk0 over the day kept before its newest, and 3.0 MiB at the most, on 3 Dec.",
    ),
    `the card's tally should be of its own two days, not ${said}`,
  );
  assert.ok(
    said.includes("On 5 Dec, the newest day kept that held it, 3.0 MiB. Days are UTC's."),
    "and its newest day said as its own, not the newest kept",
  );
  assert.ok(!said.includes("of mmcblk0's rated life"), "a card that says no wear has none said");
  const once = withDrive("mmcblk0", 3 * MIB, ["2026-12-05"]);
  assert.ok(
    words(logOf(read(told({ written: once })), NOW)).includes(
      "3.0 MiB written to mmcblk0 on 5 Dec, the one day kept that held it.",
    ),
    "a card in for one day says that day alone",
  );
});

it("a drive's wear is all from the one day, the newest that holds every part of it", () => {
  const days = written().map((each) =>
    each.day === "2026-12-10"
      ? { ...each, disks: each.disks.map((disk) => ({ ...disk, hours_on: null })) }
      : each,
  );
  const said = words(logOf(read(told({ written: days })), NOW));
  assert.ok(
    said.includes(
      "11 in a hundred of the drive's rated life is used, after 62.7 TiB written in 1,145 hours powered on. " +
        "As the drive last said of itself, on 9 Dec.",
    ),
    `a newest day short of the hours should leave the wear to the day before, whole, not ${said}`,
  );
});

it("a day dated after today is left unsaid, as the command leaves it", () => {
  // A clock that ran a month ahead for one beat left a day the guard still keeps.
  const ahead = [
    ...written(),
    {
      day: "2027-01-09",
      swapped_out_bytes: 5 * GIB,
      disks: [{ name: "nvme0n1", written_bytes: 12 * MIB }],
    },
  ];
  const account = read(told({ written: ahead }));
  assert.equal(
    words(logOf(account, NOW)),
    words(logOf(read(), NOW)),
    "the log should read as it does with no such day kept",
  );
  assert.ok(
    words(logOf(account, at("2027-01-09T12:00"))).includes(
      "On 9 Jan, the newest day kept, 12.0 MiB",
    ),
    "and say the day once the calendar reaches it",
  );
});

it("the stores say what the store holds, what no root keeps, and each kind by what it's for", () => {
  const { store } = read(
    told({ store: { ...(theDay()["store"] as object), at: at("2026-12-10T06:41") } }),
  );
  const said = words(storesOf(store, NOW));
  assert.ok(
    said.startsWith(
      "121.3 GiB unpacked in 81,204 paths of the Nix store. No root keeps 9.8 GiB of it, in 6,512 paths: " +
        "the most a collection would take. As the guard read it at 06:41.",
    ),
    `the stores should open on the store's totals, not ${said}`,
  );
  assert.ok(
    said.includes(
      "Systems to boot back into made by each switch 12 roots 21.6 GiB alone · 14.9 with others",
    ),
    "each kind should be said by what it's for, who makes it and what it keeps",
  );
  assert.ok(
    said.includes("Other roots 6 roots 1.2 GiB alone · 2.0 with others") &&
      said.includes("Running programs 212 roots 0.5 GiB alone · 19.0 with others"),
    `a kind its machine says nothing of is said by its kind's name, not ${said}`,
  );
  assert.ok(
    said.endsWith("More than one kind keeps 55.7 GiB."),
    "what more than one kind keeps closes the stores",
  );
  assert.ok(
    storesOf(store, NOW).includes("<code>nix profile</code>"),
    "what a declaration sets between backticks is drawn as code",
  );
});

it("the stores wait where the guard has read none", () => {
  assert.equal(
    words(storesOf(null, NOW)),
    "The guard reads what keeps the Nix store with the night's count, and has read none yet.",
    "with no store read, the stores say what will fill them",
  );
});
