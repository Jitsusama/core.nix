// What polkit's prompt says for each ask, run in Qt's own JavaScript
// engine, the one the shell runs it in. The `polkits-prompt-says-what-runs`
// check copies Polkit.js beside this file and runs
// `qml -platform offscreen polkit.qml`. Each case gives the command line
// /proc keeps for the process calling polkit, NUL between its words, the
// action, polkit's message and details, and what the prompt has to say.
import QtQuick
import "Polkit.js" as Polkit

QtObject {
    function line(...words) {
        return words.map(word => `${word}\u0000`).join("");
    }

    Component.onCompleted: {
        const failures = [];
        let asked = 0;
        const expect = (what, ask, wanted) => {
            asked++;
            const got = `${Polkit.asker(ask.cmdline, ask.action)} | `
                + Polkit.reason(ask.message, ask.cmdline, ask.details ?? {});
            if (got !== wanted)
                failures.push(`${what} said\n  ${got}\nnot\n  ${wanted}`);
        };
        const units = "org.freedesktop.systemd1.manage-units";
        const exec = "org.freedesktop.policykit.exec";
        const transient = "Authentication is required to start transient unit 'run-u42.service'.";

        // An agent's run0, which systemd's words name only as a transient unit.
        expect("run0", {
            cmdline: line("/run/wrappers/bin/run0", "nix-collect-garbage", "-d"),
            action: units,
            message: transient
        }, "run0 nix-collect-garbage -d | To run it as root.");
        expect("run0 as another account", {
            cmdline: line("run0", "--unit=gc", "-u", "builder", "nix", "store", "gc"),
            action: units,
            message: transient
        }, "run0 --unit=gc -u builder nix store gc | To run it as builder.");
        expect("run0 with its account joined", {
            cmdline: line("run0", "--user=builder", "id"),
            action: units,
            message: transient
        }, "run0 --user=builder id | To run it as builder.");
        expect("run0 whose option takes the next word", {
            cmdline: line("run0", "--setenv", "A=b", "env"),
            action: units,
            message: transient
        }, "run0 --setenv A=b env | To run it as root.");
        expect("run0 keeping the account's own", {
            cmdline: line("run0", "--empower", "make", "install"),
            action: units,
            message: transient
        }, "run0 --empower make install | To run it with root's powers.");

        // pkexec, whose own words repeat the command with its store paths whole.
        expect("pkexec", {
            cmdline: line("pkexec", "/nix/store/0123456789abcdfghijklmnpqrsvwxyz-tlp-1.7/bin/tlp",
                "start"),
            action: exec,
            message: "Authentication is needed to run `/nix/store/0123456789abcdfghijklmnpqrsvwxyz"
                + "-tlp-1.7/bin/tlp start' as the super user",
            details: { user: "root" }
        }, "pkexec tlp-1.7/bin/tlp start | To run it as root.");
        expect("pkexec as another account", {
            cmdline: line("pkexec", "--user", "builder", "id"),
            action: exec,
            message: "Authentication is needed to run `id' as user builder",
            details: { user: "builder" }
        }, "pkexec --user builder id | To run it as builder.");

        // Anything else says polkit's own words for the action.
        expect("systemctl", {
            cmdline: line("systemctl", "start", "polkit-allowed.service"),
            action: units,
            message: "Authentication is required to start 'polkit-allowed.service'."
        }, "systemctl start polkit-allowed.service | To start 'polkit-allowed.service'.");
        expect("a word holding a space", {
            cmdline: line("timedatectl", "set-timezone", "America/New York"),
            action: "org.freedesktop.timedate1.set-timezone",
            message: "Authentication is required to set the system timezone"
        }, "timedatectl set-timezone 'America/New York' | To set the system timezone.");
        expect("a message that asks nothing", {
            cmdline: line("virsh", "start", "vm"),
            action: "org.libvirt.unix.manage",
            message: "System policy prevents management of local virtualized systems"
        }, "virsh start vm | System policy prevents management of local virtualized systems.");

        // An asker gone before the prompt read it is named by the action's owner.
        expect("an asker gone", {
            cmdline: "",
            action: units,
            message: "Authentication is required to start 'polkit-allowed.service'."
        }, "systemd | To start 'polkit-allowed.service'.");
        expect("libvirt, gone", { cmdline: "", action: "org.libvirt.unix.manage", message: "x" },
            "libvirt | X.");
        expect("pkexec, gone", { cmdline: "", action: exec, message: "y." }, "pkexec | Y.");
        expect("an action of no maker", { cmdline: "", action: "thing", message: "z" },
            "polkit | Z.");

        // A long command gives way at its middle, its start and its end kept,
        // and whole words left out rather than pieces of them: a piece of one
        // joined to a piece of another reads as a flag that isn't there. The
        // ellipsis holds to the words beside it, so no line can start or end
        // with it.
        const hash = "0123456789abcdfghijklmnpqrsvwxyz";
        const longs = [
            ["run0", "echo", ...Array(40).fill("abcdefg"), "end"],
            ["run0", "--setenv", "NIX_PATH=nixpkgs=flake:nixpkgs", "nix", "build", "--no-link",
                "--print-out-paths", "--rebuild", `/nix/store/${hash}-quickshell-0.3.2.drv^out`,
                `/nix/store/${hash}-qtdeclarative-6.12.0.drv^out`, "--keep-going"]];
        for (const words of longs) {
            const long = Polkit.asker(line(...words), units);
            const said = long.split(/[ \u00a0]/u);
            const whole = words.map(word => word.replace(`/nix/store/${hash}-`, ""));
            asked++;
            if (long.length > 120 || long.length < 100 || said[0] !== "run0"
                || said[said.length - 1] !== whole[whole.length - 1]
                || !long.includes("\u00a0\u2026\u00a0")
                || said.some(word => word !== "\u2026" && !whole.includes(word)))
                failures.push(`a long command said ${long}`);
        }
        // Past the longest, a runner's options give way first, as one, so the
        // program it runs and that program's first word follow the runner, as
        // they say what runs; a program run by none keeps its first word too
        // (VKCF3Z, 2026-11-15).
        const tail = Array(12).fill(`/nix/store/${hash}-qtdeclarative-6.12.0.drv^out`);
        const ahead = [
            [["run0", "--setenv", "NIX_PATH=nixpkgs=flake:nixpkgs", "--unit", "a-build", "--",
                "nix", "build", ...tail], "run0\u00a0\u2026\u00a0nix build"],
            [["pkexec", "--user", "joel", "--keep-cwd", "nix", "build", ...tail],
                "pkexec\u00a0\u2026\u00a0nix build"],
            [["run0", "nix", "build", ...tail], "run0 nix build"],
            [["systemctl", "restart", ...tail], "systemctl restart"]];
        for (const [argv, start] of ahead) {
            const long = Polkit.asker(line(...argv), units);
            asked++;
            if (!long.startsWith(start) || !/[ \u00a0]/u.test(long.charAt(start.length))
                || long.length > 120 || !long.endsWith("6.12.0.drv^out"))
                failures.push(`a long ${argv[0]} command said ${long}`);
        }
        // A word longer than a line gives way at its own middle, as it breaks
        // only at a space.
        const path = `/home/joel/${"d".repeat(60)}/end.qml`;
        const pathed = Polkit.asker(line("run0", "cat", path), units);
        asked++;
        if (pathed !== `run0 cat /home/joel/ddddddddd\u2026ddddddddddd/end.qml`)
            failures.push(`a command with a long word said ${pathed}`);

        // Lines break only at a command's spaces: its words' letters held
        // together, a path's slashes, a flag's dash and the ellipsis among them.
        const held = word => word.split("").join("\u2060");
        const joined = ["run0 /a/b -d", "tlp\u2026end x"];
        const wanted = [`${held("run0")} ${held("/a/b")} ${held("-d")}`,
            `${held("tlp\u2026end")} x`];
        for (const [at, text] of joined.entries()) {
            asked++;
            if (Polkit.joined(text) !== wanted[at])
                failures.push(`${text} was joined as ${escape(Polkit.joined(text))}`);
        }

        // The process shown: the subject a service asks for, pkexec itself for pkexec.
        const pids = [
            ["a service's", { "polkit.caller-pid": "1", "polkit.subject-pid": "42" }, "42"],
            ["pkexec's", { "polkit.caller-pid": "43", "polkit.subject-pid": "42",
                command_line: "id", program: "/run/current-system/sw/bin/id" }, "43"],
            ["none", {}, ""],
            ["no details", null, ""]
        ];
        for (const [what, details, wanted] of pids) {
            asked++;
            const got = Polkit.askerPid(details);
            if (got !== wanted)
                failures.push(`${what} pid was ${got}, not ${wanted}`);
        }

        // What the asking process says of itself, as asker-says answers it:
        // the quest it's for by its title, as its own word, and nothing for
        // a process that says none, a quest with no title, an answer not
        // come, or one not in the harness's shape (ISXEG8, 2026-11-15). Never
        // the quest's id, which means nothing to Joel there; a long title
        // gives way at a whole word, so the line stays one (VKCF3Z,
        // 2026-11-15).
        const quest = "QEST-20261110-H6EDLC";
        const answer = (id, title) => JSON.stringify({ schema: "asker-says.says/1", quest: id,
            session: "0f3a9c2e-4b7d-4e1a-9c3f-a1b2c3d4e5f6", by: 42, title: title });
        // A line's room, in letters, standing in for the card's measure.
        const lineFits = 60;
        const longTitle = "Reduce the Mirror's Push-Path Pre-Receive Latency: Batch Secret Diffs"
            + " and Bound Unrelated-History Detection";
        const sayings = [
            ["a quest's", answer(quest, "Launcher Speed"), "It says it's for Launcher Speed."],
            ["a quest's minted bare", answer("H6EDLC", "Launcher Speed"),
                "It says it's for Launcher Speed."],
            ["a long title's", answer(quest, longTitle),
                "It says it's for Reduce the Mirror's Push-Path Pre-Receive\u00a0\u2026"],
            // A cut never ends on a small word, so it reads as a cut, not
            // as a sentence missing its end (VKCF3Z, 2026-11-15).
            ["a title cut after a small word's",
                answer(quest, "Make Window Management Work Well With Many Monitors"),
                "It says it's for Make Window Management Work Well\u00a0\u2026"],
            ["a title cut after small words'",
                answer(quest, "Make Window Management Work Out of the Way of Monitors"),
                "It says it's for Make Window Management Work Out\u00a0\u2026"],
            // The same small words as the terminal kit's cut (#4802).
            ["a title cut after so's",
                answer(quest, "Make Window Management Quick So Everything Follows"),
                "It says it's for Make Window Management Quick\u00a0\u2026"],
            ["a title cut after from's",
                answer(quest, "Make Window Management Work From Everywhere"),
                "It says it's for Make Window Management Work\u00a0\u2026"],
            ["a marked title's", answer(quest, "Read `OctokitClient`'s  <b>pages</b>"),
                "It says it's for Read OctokitClient's <b>pages</b>."],
            ["an untitled quest's", answer(quest, null), ""],
            ["a blank title's", answer(quest, "  "), ""],
            ["no quest's", answer(null, "Launcher Speed"), ""],
            ["a misshapen quest's", answer("QEST-20261110-<b>JOEL</b>", "Launcher Speed"), ""],
            ["a document's", answer("PLAN-20261110-H6EDLC", "Launcher Speed"), ""],
            ["no answer's", "", ""],
            ["a broken answer's", "{\"quest\":", ""]
        ];
        for (const [what, said, wanted] of sayings) {
            asked++;
            const got = Polkit.says(said, line => line.length <= lineFits);
            if (got !== wanted)
                failures.push(`${what} saying was "${got}", not "${wanted}"`);
        }

        // A command is shown as written, never read as rich text.
        const tagged = Polkit.plain("run0 echo '<b>a</b> & b'");
        asked++;
        if (tagged !== "run0 echo '&lt;b&gt;a&lt;/b&gt; &amp; b'")
            failures.push(`a tagged command said ${tagged}`);

        // What the journal says of each ask, whatever the reports: as it
        // begins, and how it ended, so an ask that failed is read, not guessed.
        // Each is lived from polkit handing it over at 1000 ms, through what
        // the prompt hears of it, each [what, at], to its end.
        function lived(action, keys, heard, end) {
            let ask = Polkit.begun(action, 1000, keys);
            for (const [what, at] of heard)
                ask = Polkit.heard(ask, what, at);
            return Polkit.finished(ask, end);
        }
        const unitsSaid = "polkit: org.freedesktop.systemd1.manage-units";
        const execSaid = "polkit: org.freedesktop.policykit.exec";
        const journalled = [
            ["a beginning", Polkit.began(units), `${unitsSaid} asked`],
            ["an answer",
                lived(units, false, [["keys", 1038.6], ["tried", 5400], ["answered", 5500]], 5512),
                `${unitsSaid} answered after 4.5 s; it had the keys 39 ms in`],
            ["an answer after a wrong password",
                lived(exec, false, [["keys", 1012], ["tried", 4000], ["wrong", 6000],
                    ["tried", 10000], ["answered", 10700]], 10700),
                `${execSaid} answered after 9.7 s, after 1 wrong password;`
                    + " it had the keys 12 ms in"],
            ["an Escape, and the cancel it makes",
                lived(exec, true, [["tried", 2000], ["wrong", 3000], ["tried", 7000],
                    ["wrong", 8000], ["refused", 16000], ["withdrawn", 16001]], 16002),
                `${execSaid} refused with Escape after 15.0 s, after 2 wrong passwords;`
                    + " it had the keys 0 ms in"],
            ["an answer polkit then calls cancelled",
                lived(units, true, [["answered", 4000], ["withdrawn", 4001]], 4002),
                `${unitsSaid} answered after 3.0 s; it had the keys 0 ms in`],
            ["an ask left 25 s", lived(units, false, [["withdrawn", 26004]], 26004),
                `${unitsSaid} withdrawn by polkit after 25.0 s, unanswered;`
                    + " it never had the keys"],
            ["an ask withdrawn after a wrong password",
                lived(units, false, [["keys", 1100], ["tried", 7000], ["wrong", 9000],
                    ["withdrawn", 26000]], 26000),
                `${unitsSaid} withdrawn by polkit after 25.0 s, after 1 wrong password;`
                    + " it had the keys 100 ms in"],
            ["an ask withdrawn while a password was checked",
                lived(units, false, [["keys", 1100], ["tried", 25500], ["withdrawn", 26000]],
                    26000),
                `${unitsSaid} withdrawn by polkit after 25.0 s, while a password was checked;`
                    + " it had the keys 100 ms in"],
            ["an ask whose keys the lock took",
                lived(units, false, [["keys", 1020], ["keys-gone", 3000], ["withdrawn", 26000]],
                    26000),
                `${unitsSaid} withdrawn by polkit after 25.0 s, unanswered;`
                    + " it had the keys 20 ms in and lost them 2000 ms in"],
            ["keys lost and given back",
                lived(units, false, [["keys", 1040], ["keys-gone", 1500], ["keys", 1900],
                    ["answered", 3000]], 3000),
                `${unitsSaid} answered after 2.0 s; it had the keys 40 ms in`],
            ["keys going as the prompt is put away",
                lived(exec, false, [["keys", 1010], ["tried", 3000], ["answered", 3500],
                    ["keys-gone", 3501]], 3502),
                `${execSaid} answered after 2.5 s; it had the keys 10 ms in`],
            ["keys gone before it had them",
                lived(units, false, [["keys-gone", 1200], ["withdrawn", 26000]], 26000),
                `${unitsSaid} withdrawn by polkit after 25.0 s, unanswered; it never had the keys`],
            ["an end nothing said", lived(units, false, [], 1300),
                `${unitsSaid} ended without saying how after 0.3 s; it never had the keys`]
        ];
        for (const [what, got, wanted] of journalled) {
            asked++;
            if (got !== wanted)
                failures.push(`${what} journalled\n  ${got}\nnot\n  ${wanted}`);
        }

        for (const failure of failures)
            console.log(failure);
        console.log(`${asked - failures.length} of ${asked} asks read as they should`);
        Qt.exit(failures.length === 0 ? 0 : 1);
    }
}
