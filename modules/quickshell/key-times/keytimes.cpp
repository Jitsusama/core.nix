// Every event the shell is given passes the application's own filters
// first, so one filter sees each key's and button's press before QML does,
// and keeps its timestamp. On Wayland that's the time the compositor gave
// the press, which niri takes from libinput, which takes it from the
// kernel's input event: the moment the device said it went down, in
// milliseconds of the monotonic clock. The filter only looks at an event's
// type, so it costs nothing to the rest.
//
// A press is handled in full before the event loop turns again, so the
// time is let go of on the loop's next turn, and a launcher that changes
// for some other reason afterwards finds none.
//
// The compositor's time is 32 bits of milliseconds, which wrap every 49.7
// days, so it's widened against the clock now: a press is always handled
// within 49 days of its making.
//
// A held key's repeats are Qt's own, made on its timer as the compositor's
// repeat rate says, and Qt gives every one the time the key first went
// down (qwaylandinputdevice.cpp's mRepeatKey.time). So a repeat is timed
// from when Qt made it instead: timed from the press, a held arrow's
// twentieth step read 790 ms from its key though it was drawn in 13, and
// put Joel's median at 375 ms (2026-11-11, 09:38).
//
// Every key, button and wheel event it sees is also kept as the last input
// heard, by the clock as it's seen, since a key a program typed may carry
// no time at all, and said arriving once its times are kept, before the
// filter lets it go on.
//
// keytimes_test.cpp holds it to each.

#include "keytimes.h"

#include <QCoreApplication>
#include <QInputEvent>
#include <QMetaObject>
#include <cstdint>
#include <cstdio>
#include <ctime>
#include <fcntl.h>
#include <sys/resource.h>
#include <unistd.h>

namespace {

double monotonicNow() {
    timespec now{};
    clock_gettime(CLOCK_MONOTONIC, &now);
    return static_cast<double>(now.tv_sec) * 1000.0 + static_cast<double>(now.tv_nsec) / 1e6;
}

} // namespace

KeyTimes::KeyTimes(QObject *parent) : QObject(parent) {
    QCoreApplication::instance()->installEventFilter(this);
}

double KeyTimes::pressed() const { return handling; }

double KeyTimes::lastInputHeard() const { return inputHeard; }

double KeyTimes::now() const { return monotonicNow(); }

double KeyTimes::ran() const {
    timespec ran{};
    clock_gettime(CLOCK_THREAD_CPUTIME_ID, &ran);
    return static_cast<double>(ran.tv_sec) * 1000.0 + static_cast<double>(ran.tv_nsec) / 1e6;
}

// The kernel's schedstat for the thread reading it: nanoseconds run,
// nanoseconds waited on a run queue, and slices run. It's read afresh
// each time, a few microseconds, since a file kept open would answer for
// the thread that opened it.
double KeyTimes::waited() const {
    const int file = open("/proc/thread-self/schedstat", O_RDONLY | O_CLOEXEC);
    if (file < 0)
        return 0;
    char text[96];
    const ssize_t got = read(file, text, sizeof text - 1);
    close(file);
    if (got <= 0)
        return 0;
    text[got] = '\0';
    unsigned long long ran = 0;
    unsigned long long waited = 0;
    if (std::sscanf(text, "%llu %llu", &ran, &waited) != 2)
        return 0;
    return static_cast<double>(waited) / 1e6;
}

// The kernel's count for the thread reading it alone (RUSAGE_THREAD), a
// system call with no file to open.
double KeyTimes::faulted() const {
    rusage usage{};
    if (getrusage(RUSAGE_THREAD, &usage) != 0)
        return -1;
    return static_cast<double>(usage.ru_majflt);
}

bool KeyTimes::eventFilter(QObject *watched, QEvent *event) {
    const auto type = event->type();
    if (type == QEvent::KeyPress || type == QEvent::MouseButtonPress || type == QEvent::Wheel)
        inputHeard = monotonicNow();
    if (type == QEvent::KeyPress || type == QEvent::MouseButtonPress) {
        const auto stamp = static_cast<std::uint32_t>(static_cast<QInputEvent *>(event)->timestamp());
        const double now = monotonicNow();
        const auto since = static_cast<std::uint32_t>(static_cast<std::uint64_t>(now)) - stamp;
        const bool repeat =
            type == QEvent::KeyPress && static_cast<QKeyEvent *>(event)->isAutoRepeat();
        // A key a program typed can come with no time, as wtype's do in the
        // test machine, which widened would read as pressed a moment after
        // the clock began; it's a press of unknown time instead.
        if (stamp == 0)
            handling = 0;
        else
            handling = repeat ? now : now - static_cast<double>(since);
        const quint64 press = ++presses;
        QMetaObject::invokeMethod(
            this,
            [this, press] {
                if (presses == press)
                    handling = 0;
            },
            Qt::QueuedConnection);
    }
    if (type == QEvent::KeyPress || type == QEvent::MouseButtonPress || type == QEvent::Wheel)
        emit inputArriving();
    return QObject::eventFilter(watched, event);
}
