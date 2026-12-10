// That a WallTimer ends on its time, once a start, from its latest start,
// and not at all once stopped; that one told to repeat ends again and
// again from one start until it's stopped, and once after the thread was
// held past several of its times; that each says whether it's going, one
// that goes once stopped before it says it ended; that a start while it's
// going keeps the time it has; and that QML reads its repeat and its
// running by those names. Run by keytimes_test.cpp's main, which holds
// the application these turn the event loop of; each that doesn't hold
// is said on stderr.
#include "walltimer_test.h"

#include "walltimer.h"

#include <QCoreApplication>
#include <QEventLoop>
#include <QMetaMethod>
#include <QMetaProperty>
#include <QTimer>
#include <cstdio>

namespace {

// The launcher's bound on a key's hold for its answers (Launcher.qml's
// answersWaitedFor). There's no
// render loop here to hold QML's own Timer back, so this holds the type to
// its word rather than telling it from that one, which walltimer.h's
// sources and the keys lab do.
constexpr int HELD_FOR_MS = 8;
// How long a try waits for it to end at all. Only its lower bounds are
// held tight, since load can make a timer late but never early: this test
// failed once under a gate's load with a ceiling of 12 ms (2026-11-17), and
// a flake here fails the machine's Quickshell build.
constexpr int ENDS_WITHIN_MS = 200;
// Tries at the bound, spaced apart so one burst of load can't spoil them
// all; a restart is held to its word only in a try whose second start came
// before the first end, and none such is said rather than failed.
constexpr int TRIES = 10;
constexpr int TRIED_APART_MS = 20;

bool expectTimer(const char *what, bool holds, const char *said) {
    if (!holds)
        std::fprintf(stderr, "FAIL a wall timer %s: %s\n", what, said);
    return holds;
}

// Turns the event loop for `ms`.
void turnFor(int ms) {
    QEventLoop loop;
    QTimer::singleShot(ms, &loop, &QEventLoop::quit);
    loop.exec();
}

// How long after it's started `timer` says it's triggered, or -1 when it
// doesn't within `within` ms.
double endedAfter(WallTimer &timer, int within) {
    QEventLoop loop;
    double ended = -1;
    const double began = monotonicNow();
    const auto heard = QObject::connect(&timer, &WallTimer::triggered, &loop, [&] {
        ended = monotonicNow() - began;
        loop.quit();
    });
    QTimer::singleShot(within, &loop, &QEventLoop::quit);
    timer.restart();
    loop.exec();
    QObject::disconnect(heard);
    return ended;
}

bool endsOnTime(WallTimer &timer) {
    double soonest = -1;
    bool early = false;
    for (int tried = 0; tried < TRIES; ++tried) {
        const double ended = endedAfter(timer, ENDS_WITHIN_MS);
        early = early || (ended >= 0 && ended < HELD_FOR_MS - 1);
        if (ended >= 0 && (soonest < 0 || ended < soonest))
            soonest = ended;
        turnFor(TRIED_APART_MS);
    }
    char said[96];
    if (soonest < 0)
        std::snprintf(said, sizeof said, "never ended in %d tries", TRIES);
    else
        std::snprintf(said, sizeof said, "soonest %.1f ms of %d%s", soonest, HELD_FOR_MS,
                      early ? ", one before its time" : "");
    return expectTimer("ends on its time", soonest >= 0 && !early &&
                                               soonest < ENDS_WITHIN_MS,
                       said);
}

// How one try of a start, and a start again before it ends, went: how many
// times it ended, and how long after the second start it first did. A try
// whose second start came too late to be before the end is no try at all,
// since the builder's load, not the timer, decided it.
struct Restarted {
    bool tried;
    int ends;
    double ended;
};

Restarted restartedOnce(WallTimer &timer) {
    double again = -1;
    double ended = -1;
    int ends = 0;
    const auto heard = QObject::connect(&timer, &WallTimer::triggered, [&] {
        if (++ends == 1)
            ended = monotonicNow();
    });
    timer.restart();
    QTimer::singleShot(HELD_FOR_MS / 2, &timer, [&] {
        if (ends == 0) {
            again = monotonicNow();
            timer.restart();
        }
    });
    turnFor(HELD_FOR_MS * 6);
    QObject::disconnect(heard);
    return {again >= 0, ends, again >= 0 && ended >= 0 ? ended - again : -1};
}

// Started again before it ends, it ends its interval from then, and once.
bool restartedEndsLater(WallTimer &timer) {
    Restarted last{false, 0, -1};
    for (int tried = 0; tried < TRIES && !last.tried; ++tried) {
        last = restartedOnce(timer);
        turnFor(TRIED_APART_MS);
    }
    if (!last.tried) {
        std::fprintf(stderr, "a wall timer started again: untried, load came first %d times\n",
                     TRIES);
        return true;
    }
    char said[96];
    if (last.ends != 1)
        std::snprintf(said, sizeof said, "it ended %d times", last.ends);
    else
        std::snprintf(said, sizeof said, "ended %.1f ms after its second start", last.ended);
    return expectTimer("started again ends its interval from then",
                       last.ends == 1 && last.ended >= HELD_FOR_MS - 1, said);
}

// It ends once a start, and not at all once stopped.
bool endsOnceAndStops(WallTimer &timer) {
    int ends = 0;
    const auto heard = QObject::connect(&timer, &WallTimer::triggered, [&ends] { ++ends; });
    timer.restart();
    turnFor(HELD_FOR_MS * 6);
    const bool once = expectTimer("ends once a start", ends == 1,
                                  ends == 0 ? "it never ended" : "it ended again");
    const int endedOnce = ends;
    timer.restart();
    timer.stop();
    turnFor(HELD_FOR_MS * 4);
    QObject::disconnect(heard);
    const bool stopped = expectTimer("stopped never ends", ends == endedOnce, "it ended");
    return once && stopped;
}

// Told to repeat, it ends again and again from one start, with no frame
// and nothing starting it again, until it's stopped; it says it's going
// from its start until then, and tells that twice, as it starts and as
// it stops. A start while it's going changes neither. The loop gives up
// after REPEATS_WITHIN_MS only so a timer that never repeats fails rather
// than hangs: no time is judged.
constexpr int REPEATS = 3;
constexpr int REPEATS_WITHIN_MS = 5000;

bool repeatsUntilStopped(WallTimer &timer) {
    QEventLoop loop;
    int ends = 0;
    int told = 0;
    const auto heard = QObject::connect(&timer, &WallTimer::triggered, &loop, [&] {
        if (++ends == REPEATS)
            loop.quit();
    });
    const auto tells = QObject::connect(&timer, &WallTimer::runningChanged, [&told] { ++told; });
    timer.setRepeat(true);
    timer.start();
    timer.start();
    const bool began = timer.running();
    QTimer::singleShot(REPEATS_WITHIN_MS, &loop, &QEventLoop::quit);
    loop.exec();
    const bool still = timer.running();
    timer.stop();
    const int atStop = ends;
    turnFor(HELD_FOR_MS * 4);
    QObject::disconnect(heard);
    QObject::disconnect(tells);
    const bool stopped = !timer.running();
    timer.setRepeat(false);
    char said[96];
    std::snprintf(said, sizeof said, "it ended %d times, then %d more once stopped", atStop,
                  ends - atStop);
    const bool again = expectTimer("told to repeat ends again and again until stopped",
                                   atStop >= REPEATS && ends == atStop, said);
    std::snprintf(said, sizeof said, "going %d at its start, %d as it ended, %d stopped, told %d",
                  began, still, !stopped, told);
    const bool goes = expectTimer("told to repeat says it's going from its start until stopped",
                                  began && still && stopped && told == 2, said);
    return again && goes;
}

// One that goes once says it's going from its start and stopped once it has
// ended, telling each, and says it stopped before it says it ended: its end
// reads it stopped, and a start from there goes again. Started so once from
// its first end, it ends twice and tells four times. It gives up as
// repeatsUntilStopped does, judging no time.
bool goesOnceThenStops(WallTimer &timer) {
    QEventLoop loop;
    int ends = 0;
    int told = 0;
    bool goingAtEnd = false;
    const auto heard = QObject::connect(&timer, &WallTimer::triggered, &loop, [&] {
        goingAtEnd = goingAtEnd || timer.running();
        if (++ends == 1)
            timer.start();
        else
            loop.quit();
    });
    const auto tells = QObject::connect(&timer, &WallTimer::runningChanged, [&told] { ++told; });
    timer.restart();
    const bool began = timer.running();
    QTimer::singleShot(REPEATS_WITHIN_MS, &loop, &QEventLoop::quit);
    loop.exec();
    QObject::disconnect(heard);
    QObject::disconnect(tells);
    char said[96];
    std::snprintf(said, sizeof said,
                  "going %d at its start, %d at an end, %d after; ended %d, told %d", began,
                  goingAtEnd, timer.running(), ends, told);
    return expectTimer("that goes once says it stopped before it says it ended",
                       began && !goingAtEnd && !timer.running() && ends == 2 && told == 4, said);
}

// One that repeats and comes due again and again while the thread is held
// ends once as the thread comes free, not once for each time it missed: the
// watch on an opening reads the gap between two ends as how long the thread
// was held, and a burst of ends after a hold would read as calm. The thread
// is held here until the clock is HELD_ENDS intervals on, and the loop then
// turned until the timer first ends: how long either took is judged nowhere.
constexpr int HELD_ENDS = 5;

bool heldEndsOnce(WallTimer &timer) {
    int ends = 0;
    const auto heard = QObject::connect(&timer, &WallTimer::triggered, [&ends] { ++ends; });
    timer.setRepeat(true);
    timer.start();
    const double freed = monotonicNow() + HELD_ENDS * HELD_FOR_MS;
    while (monotonicNow() < freed) {
    }
    const double givenUp = monotonicNow() + REPEATS_WITHIN_MS;
    while (ends == 0 && monotonicNow() < givenUp)
        QCoreApplication::processEvents();
    const int atFree = ends;
    timer.stop();
    timer.setRepeat(false);
    QObject::disconnect(heard);
    char said[96];
    std::snprintf(said, sizeof said, "it ended %d times as a thread held %d intervals came free",
                  atFree, HELD_ENDS);
    return expectTimer("that repeats ends once after the thread was held", atFree == 1, said);
}

// What QML reads of it is there by those names: `repeat` set and told as a
// property, and `running` read as one, told by runningChanged, which the
// launcher's bindings on the watch's tick wait on, and never set.
bool saysItselfToQml(WallTimer &timer) {
    const QMetaObject *meta = timer.metaObject();
    const QMetaProperty running = meta->property(meta->indexOfProperty("running"));
    int told = 0;
    const auto tells = QObject::connect(&timer, &WallTimer::repeatChanged, [&told] { ++told; });
    const bool set = timer.setProperty("repeat", true) && timer.repeat();
    const bool read = timer.property("repeat").toBool();
    timer.setProperty("repeat", false);
    QObject::disconnect(tells);
    const bool notified = running.isValid() && running.hasNotifySignal()
                          && running.notifySignal().name() == "runningChanged";
    const bool unset = running.isValid() && !running.isWritable()
                       && !timer.property("running").toBool();
    char said[96];
    std::snprintf(said, sizeof said, "repeat set %d, read %d, told %d; running told %d, unset %d",
                  set, read, told, notified, unset);
    return expectTimer("says its repeat and its running to QML by those names",
                       set && read && told == 2 && notified && unset && !timer.repeat(), said);
}

// A start while it's going keeps the time it has: started at every turn
// of the loop, it still ends, where one begun again each turn never
// would. It gives up as repeatsUntilStopped does, judging no time.
bool startKeepsItsTime(WallTimer &timer) {
    QEventLoop loop;
    QTimer everyTurn;
    bool ended = false;
    const auto again = QObject::connect(&everyTurn, &QTimer::timeout, [&] {
        if (!ended)
            timer.start();
    });
    const auto heard = QObject::connect(&timer, &WallTimer::triggered, &loop, [&] {
        ended = true;
        loop.quit();
    });
    timer.start();
    everyTurn.start(0);
    QTimer::singleShot(REPEATS_WITHIN_MS, &loop, &QEventLoop::quit);
    loop.exec();
    everyTurn.stop();
    timer.stop();
    QObject::disconnect(again);
    QObject::disconnect(heard);
    return expectTimer("started while it's going keeps the time it has", ended,
                       "started at every turn, it never ended");
}

} // namespace

bool wallTimed() {
    WallTimer timer;
    timer.setInterval(HELD_FOR_MS);
    const bool onTime = endsOnTime(timer);
    const bool restarted = restartedEndsLater(timer);
    const bool once = endsOnceAndStops(timer);
    const bool repeats = repeatsUntilStopped(timer);
    const bool goesOnce = goesOnceThenStops(timer);
    const bool keeps = startKeepsItsTime(timer);
    const bool heldOnce = heldEndsOnce(timer);
    const bool toQml = saysItselfToQml(timer);
    return onTime && restarted && once && repeats && goesOnce && keeps && heldOnce && toQml;
}
