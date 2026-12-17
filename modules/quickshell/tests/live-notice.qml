// A notice the notices daemon serves, as the shell is handed it, run in Qt's
// own JavaScript engine, the one the shell runs it in: what the cards read
// of it, and each act an ask of the daemon, an action's carrying the token
// niri gave. The `a-live-notice-asks-the-daemon` check copies
// modules/quickshell/LiveNotice.js and tests/lib/Expect.js beside this file
// and runs `qml -platform offscreen live-notice.qml`.
import QtQuick
import "Expect.js" as Expect
import "LiveNotice.js" as LiveNotice

QtObject {
    Component.onCompleted: {
        try {
            const asked = [];
            const ask = said => asked.push(said);
            const given = token => answer => answer(token);
            const record = {
                id: 7, app: "Slack", icon: "slack", entry: "slack", summary: "Ana",
                body: "<b>hi</b>", picture: "file:///ana.png", urgency: "critical",
                hints: { "x-waiting": "todo:1" }, expire: 0, transient: false,
                resident: false, reply: "Reply to Ana",
                actions: [{ id: "default", text: "Open" }, { id: "read", text: "Mark as read" }]
            };
            const card = { from: { glyph: "S", hue: "person", name: "Slack" },
                words: { plain: "hi", styled: "<b>hi</b>", links: [] } };
            const slack = LiveNotice.of(record, ask, given("tok"), card);
            Expect.same("its card's sender and words are the daemon's", [slack.from,
                slack.words], [card.from, card.words]);
            Expect.same("one saying nothing of how it stands says so", slack.said, "");
            const sent = LiveNotice.of(Object.assign({}, record, { at: 1794505228521 }), ask,
                given(""), Object.assign({}, card, { said: "sent" }));
            Expect.same("one sent says so, with when", [sent.said, sent.at],
                ["sent", 1794505228521]);

            Expect.same("it reads as Quickshell's did", [slack.id, slack.appName,
                slack.appIcon, slack.desktopEntry, slack.summary, slack.body, slack.image,
                slack.expireTimeout],
                [7, "Slack", "slack", "slack", "Ana", "<b>hi</b>", "file:///ana.png", 0]);
            Expect.same("its urgency is Quickshell's number", slack.urgency, 2);
            Expect.same("its hints are its own", slack.hints["x-waiting"], "todo:1");
            Expect.same("it takes a reply, said as it asks", [slack.hasInlineReply,
                slack.inlineReplyPlaceholder], [true, "Reply to Ana"]);
            Expect.same("its actions are named as they were", slack.actions.map(action =>
                [action.identifier, action.text]),
                [["default", "Open"], ["read", "Mark as read"]]);

            slack.actions[0].invoke();
            slack.dismiss();
            slack.expire();
            slack.sendInlineReply("on my road");
            Expect.same("each act is an ask, the action's with its token", asked, [
                { ask: "invoke", notice: 7, action: "default", token: "tok" },
                { ask: "dismiss", notices: [7] },
                { ask: "expire", notices: [7] },
                { ask: "reply", notice: 7, text: "on my road" }
            ]);

            asked.length = 0;
            const plain = LiveNotice.of({ id: 8, app: "mail", urgency: "low", reply: null },
                ask, given(""));
            Expect.same("one plain takes no reply and offers nothing", [plain.hasInlineReply,
                plain.inlineReplyPlaceholder, plain.actions.length], [false, "", 0]);
            Expect.same("low is Quickshell's low", plain.urgency, 0);
            LiveNotice.of(Object.assign({}, record, { id: 9 }), ask, given(""))
                .actions[1].invoke();
            Expect.same("with no token, the action is still asked", asked,
                [{ ask: "invoke", notice: 9, action: "read", token: "" }]);
            Expect.same("no notice says nothing and offers nothing", [LiveNotice.none.summary,
                LiveNotice.none.actions.length, LiveNotice.none.urgency,
                LiveNotice.none.from.name, LiveNotice.none.words.styled], ["", 0, 1, "", ""]);

            // A notice seen is the same record but for a field no card
            // reads, so the one open is kept, and one said anew is taken.
            const again = LiveNotice.of(Object.assign({}, record, { missed: false }), ask,
                given("tok"), card);
            const reworded = LiveNotice.of(Object.assign({}, record, { summary: "Bo" }), ask,
                given("tok"), card);
            Expect.same("one saying the same is the one held, one saying more is the new",
                [LiveNotice.kept(slack, again) === slack,
                    LiveNotice.kept(slack, reworded) === reworded,
                    LiveNotice.kept(undefined, again) === again], [true, true, true]);
            // Each a card or an act reads: an action's id under the same
            // words, a hint a card is found by, a reply, how it stands.
            const moved = [
                [{ actions: [{ id: "open", text: "Open" }, record.actions[1]] }, card],
                [{ hints: { "x-waiting": "todo:2" } }, card], [{ reply: "Answer Ana" }, card],
                [{ urgency: "normal" }, card], [{ picture: "file:///bo.png" }, card],
                [{}, Object.assign({}, card, { said: "answered" })],
                [{}, Object.assign({}, card, { words: { plain: "hi", styled: "hi", links: [] } })]
            ].map(([fields, shown]) => LiveNotice.of(Object.assign({}, record, fields), ask,
                given("tok"), shown));
            Expect.same("one differing in anything a card or an act reads is the new",
                moved.map(now => LiveNotice.kept(slack, now) === now),
                moved.map(() => true));
            Expect.same("sets and lists are the same only with the same under each place",
                [LiveNotice.same({ 7: slack }, { 7: slack }),
                    LiveNotice.same({ 7: slack }, { 7: again }),
                    LiveNotice.same({ 7: slack }, { 7: slack, 8: plain }),
                    LiveNotice.same({ 7: slack, 8: plain }, { 7: slack }),
                    LiveNotice.same([slack, plain], [slack, plain]),
                    LiveNotice.same([slack, plain], [plain, slack]),
                    LiveNotice.same({}, {}),
                    // One closed and the next opened by one line, as a
                    // conversation folded is, and one resting for another.
                    LiveNotice.same({ 7: slack }, { 8: slack }),
                    LiveNotice.same({ 7: true }, { 8: true })],
                [true, false, false, false, true, false, true, false, false]);
            // The history's record reads what sounds and what lies for Joel
            // by the names the daemon's record says them under (notice.rs).
            const told = Object.assign({}, record, { chimes: true, followed: true,
                alarms: true, standsFor: 1794505228000, raisedAt: 1794505229000 });
            const kept = LiveNotice.past(told, card);
            // And when it was raised, which the knock reads it by (Knock.js's
            // heard).
            Expect.same("the history keeps what sounds and what lies for him, when it was "
                + "raised, and its words plain",
                [kept.chimes, kept.followed, kept.alarms, kept.standsFor, kept.raisedAt,
                    kept.body],
                [true, true, true, 1794505228000, 1794505229000, "hi"]);
            const unsaid = LiveNotice.past(record, card);
            Expect.same("one from a daemon that says none of them neither sounds nor lies",
                [unsaid.chimes, unsaid.followed, unsaid.alarms, unsaid.standsFor],
                [false, false, false, 0]);
            Qt.exit(0);
        } catch (error) {
            Expect.fail(error.message);
        }
    }
}
