# Pins of Outside Code

What `merge-net ready` reads as a pin of code from outside, which heads
wait for a review round because of one, and which merge on their gate
with none. It was a section of [net.md][1], which says the rest of what
stands before a merge, and has a page to itself so a change to how pins
are judged moves this one and leaves that page's passes as they were. It
is in short paragraphs for the same reason as that page: a change words
the paragraph it belongs in, or begins one, and joins none.

## What Waits for a Round

Only when no round read
the head does `ready` ask about a pin. A head whose only change is flake.lock moving mycelium,
whose own changes merge through our rounds, needs none when GitHub says
the newer commit is what a pull request into mycelium's own trunk merged
as, and that each of the at most 100 commits it brings came through such
a pull request. Its lock must also be what Nix makes of that commit, with
every other field and node as it was; Nix is asked with an empty fetcher
cache made for that ask, so each ask downloads the pinned repo. The
cache is a folder under `pin-caches` in merge-net's state folder, gone
when the ask ends; each ask first removes any there over an hour old,
which an ask that was killed leaves. Nix's answer must be about that
source alone: a head is turned down when the answer names another repo,
commit or host, any field beside the source, its hash and its time, or
was asked for more than the source, each of which an entry in the
machine's flake registry can cause, and the refusal names the field.

`ready` says so, and a lock-only
head turned down says why and waits for a round, since what it brings in
no session of ours wrote. So does any other unread head adding, in any
file (source is read more narrowly, below), a line that sets a fetch's
pin (`url`, `urls`, `rev`, `tag`,
`hash`, `sha256`, `sha512`, `checksum`, `integrity` or a
name ending in `Hash`; `resolved` too, where its key is quoted or a
string opens right after its `=` on the same line, as a package lock
writes it, and not where a binding of that name is given anything
else), renames
read as a removal and an addition and every file as text; one touching a
flake.nix, a flake.lock or a Cargo.lock at any depth, whose pins need
no such line; one whose change git can't read; and
one changing a file of merge-net's that judges this: `gits.rs`, or under
`earlier/` its `critical.rs`, `patch.rs`, `pins.rs`, `same.rs`, `seen.rs`
or `under.rs`.

Source is a file whose name ends `.rs`, `.qml`, `.js`, `.mjs`, `.ts` or
`.py`. A line of one sets a pin only where it holds the word `fetch`
too, as a Nix expression a program hands to nix does: on 9 December a
stand-in's JSON answer in a Rust test, a string with a `url` in it, held
its head for a round with no outside code in it to read.

What that leaves unread before a merge is known and kept. In source, a
hash or a flake's input written with no fetcher named on its line, a
fetcher's arguments a line apart from its name, and a file of one of
these endings that Nix itself evaluates each go on with no round first.
So does a package lock written out in Nix whose `resolved` is given on
the line after its name, or by a name and not a string.
The council beside the merge reads them, as it reads what a program
fetches when it runs, which this gate never read. A line of source that
holds the word for another reason, `fetched` or a function of that
name, still waits. Today the word reads only merge-net's own test data,
so whether it stays is weighed at the judge's next change.

A head that meets main at more than one commit, as one stacked on a change
that landed after the head took main in, is judged by what it lands: main
against the merge. Git reads its change from whichever of those commits it
likes and a round from one of them, and from the wrong one a pin the head
kept over main's shows as no change at all. Where what it lands pins
outside code, or changes a file that judges this, it is told to take main
in, whether or not a round read it: a merge of main leaves it meeting main
at that commit alone, where it waits for a round as any head that pins.
The merge is the plain one, whatever the tree's attributes or the asker's
config say of how a file merges, since that is the merge that lands.
One that lands nothing of the kind goes on as any head, though its change
read from one of them holds a pin main already has. Where no round read it,
it is told that the host may refuse it: git here merges such a head with
no conflict, the host has refused one as a conflict all the same, and
taking main in mends that. One a round read is not told so.

It passes, too, when the head
is a clean rebase of a commit one read, by the same patch id taken with
its context lines and whitespace, so a block moved within its file is
another change. A round over a range of commits stands for its head only
when the range starts on main, at a commit that held each file the head
pins or judges by as main did where the head left it or as main does
now (one git reads as another file renamed, only where both names stood there as where
the head left main), or its diff is the
head's whole change against main, as from a stacked parent since squashed into main, so one
over the newest commit alone doesn't. A stack round's witness counts too
when its diff from the witness below it in that round is the head's
change against main, as for an upper change rebased once the lower
landed; a squash or a reworded subject asks
for a round again.

A head that added commits past one a round read in full isn't that commit's
patch. Where it would wait for a round, the newest such commit under it
that a round kept on this machine read counts all the same when each file
the head's change pins or judges by merges as that round read it: the file
is at the head as it is at that commit, and was on main under the head as
it was under that commit. What the head pins was then read, and what else
it adds merges as any change of ours does, on its green gate with its
round beside it. A head that took main in and put a lock back as the
commit read had it waits, since merging it undoes main's move unread; so
does one whose commit read meets main at more than one commit, where which
file main moved can't be told. A round that left a critical finding nobody decided,
or whose record can't be read, stands in for nothing, and neither does one
only a mirror holds, since a mirror carries no findings.

[1]: net.md
