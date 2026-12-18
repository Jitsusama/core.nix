// When a key or button was pressed, as the compositor says, and the clock
// it says it on, as a QML singleton, so the launcher can time a key from
// its press to its frame. QML's KeyEvent carries no time, and QML's
// JavaScript has only the realtime clock, so neither is reachable from the
// shell's own code. Beside them, how long the shell's thread has run and
// waited for a CPU, which neither reaches either, and which turns of its
// event loop held it. keytimes.cpp says how the times are read.
#pragma once

#include <QObject>
#include <QVariantList>
#include <QtQml/qqmlregistration.h>
#include <array>
#include <cstddef>

// glib's own name for a source of its loop, so its header stays out of this one.
struct _GSource;

class KeyTimes : public QObject {
    Q_OBJECT
    QML_ELEMENT
    QML_SINGLETON

public:
    explicit KeyTimes(QObject *parent = nullptr);
    ~KeyTimes() override;

    // When the key or button the shell is handling now was pressed, in
    // milliseconds of the monotonic clock, or 0 when it's handling none, as
    // when the launcher opens through IPC, so a change no press made is
    // never timed from an old one.
    Q_INVOKABLE double pressed() const;

    // When the shell last heard a key, a button or the wheel, in
    // milliseconds of the monotonic clock, as it heard it rather than as
    // the compositor stamped it, or 0 before any: an open launcher
    // collects only once it's been quiet a while (Collector.js's
    // idleCollectionDue), since a collection in the middle of a key, a
    // scroll or a click stalls its frames. The filter sees every one, so
    // no path an input takes to the launcher can miss it.
    Q_INVOKABLE double lastInputHeard() const;

    // The monotonic clock now, in milliseconds.
    Q_INVOKABLE double now() const;

    // How many milliseconds the calling thread has run on a CPU, and how
    // many it has waited for one while it could have run, since it began,
    // so an opening's stall says what of it was the shell's thread at work,
    // what was the machine's other work ahead of it, and what was the
    // thread asleep: Joel's journal called a mean 39 ms of each opening's
    // longest stall unnamed, beside bursts of other programs starting
    // (2026-11-15). `waited` is 0 where the kernel keeps no schedstat.
    Q_INVOKABLE double ran() const;
    Q_INVOKABLE double waited() const;

    // The calling thread's major page faults since it began, each a page
    // read back in from swap or a file, zswap's compressed pool among
    // them, or -1 where they can't be read, so a stall it slept through
    // says how often it waited on its own memory: Joel's "s" slept 448 ms
    // of 566 searching, in synchronous work that never waits on the event
    // loop, with memory short (2026-11-21). Reclaiming pages to allocate,
    // or waiting on a page another thread is reading in, is no major
    // fault of its own, so none doesn't clear memory.
    Q_INVOKABLE double faulted() const;

    // The turns of the shell's event loop that held its thread `HELD_LEAST_MS`
    // or more and overlap the span `from` to `to`, oldest first, each as
    // `[began, ended]` in milliseconds of the monotonic clock, the turn
    // running now among them as ended now. A turn is what the loop does
    // between waking and looking for more: every event, socket and timer
    // that was ready, one after the other, and a key that comes meanwhile is
    // heard only at the next. An opening's stall is the gap between two
    // ticks 16 ms apart, which can't say whether one turn held the thread
    // for all of it or three did with a key's turn between them: 12 of
    // Joel's 20 openings past 30 ms on 9 and 10 Dec 2026 were held 34 to
    // 45 ms by some thirty pieces of a few ms each. Only the last
    // `TURNS_KEPT` are kept, and none where Qt's loop isn't glib's.
    Q_INVOKABLE QVariantList heldTurns(double from, double to) const;
    // When the oldest turn still kept began, or 0 while every turn there
    // has been is kept: a span reaching back before it may have had turns
    // that are no longer told, which reads otherwise as none having run.
    Q_INVOKABLE double turnsKeptSince() const;
    static constexpr double HELD_LEAST_MS = 2;
    static constexpr std::size_t TURNS_KEPT = 256;
    // How long a turn holds the thread before it is said as it ends
    // (heldLong): a tenth of a second, twice what a key is given.
    static constexpr double HELD_LONG_MS = 100;

    // A turn began as the loop found what was ready, or ended as it went to
    // look again: the loop's own source says each (keytimes.cpp), and a
    // test, with times of its own. An end with no beginning ends nothing.
    void turnBegan(double at);
    void turnEnded(double at);

signals:
    // A key, a button or the wheel has just been heard, as lastInputHeard
    // says, and Qt has yet to hand it on, so what's connected runs before
    // anything the input does. The desktop test's collection pressed into
    // by a key begins here (Launcher.qml's collectOnNextInput): a key
    // aimed by the clock at a collection's start missed every one of 24 on
    // a loaded builder (2026-11-29).
    void inputArriving();
    // A turn of the loop that held the thread `HELD_LONG_MS` or more has
    // ended, from `began` to `ended` on the monotonic clock. Said once
    // the loop turns again, so what hears it runs in a turn of its own
    // and is no part of the hold. The ring of kept turns is asked of a
    // span by whoever already knows one, as an opening's stall does, so
    // a hold nothing was waiting on went unsaid: the shut shell's thread
    // stood held 9 s and 32 s on 18 Dec 2026 with no line of either.
    void heldLong(double began, double ended);

protected:
    bool eventFilter(QObject *watched, QEvent *event) override;

private:
    double handling = 0;
    double inputHeard = 0;
    // Which press is being handled, so the one after it isn't let go of
    // when the one before is.
    quint64 presses = 0;
    // The loop's turns kept, written round and round, with how many were
    // ever kept and when the one running now began, 0 between turns.
    struct Turn {
        double began = 0;
        double ended = 0;
    };
    std::array<Turn, TURNS_KEPT> turns{};
    std::size_t turnsKept = 0;
    double turning = 0;
    _GSource *loop = nullptr;
};
