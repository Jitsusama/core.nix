// A Qt timer goes once per start, or again and again where it's told to
// repeat, as walltimer.h says. It's set precise, kept to the millisecond,
// though Qt makes one this short precise anyway, so a longer interval
// given it later isn't let run 5% late. One that repeats and comes due
// while the thread is held ends once when the thread is free, not once
// for each time it missed (walltimer_test.cpp's heldEndsOnce), so the gap
// between two ends is how long the thread was held and up to an interval
// more.

#include "walltimer.h"

WallTimer::WallTimer(QObject *parent) : QObject(parent) {
    timer.setSingleShot(true);
    timer.setTimerType(Qt::PreciseTimer);
    connect(&timer, &QTimer::timeout, this, &WallTimer::ended);
}

void WallTimer::ended() {
    if (timer.isSingleShot())
        goes(false);
    emit triggered();
}

void WallTimer::goes(bool now) {
    if (going == now)
        return;
    going = now;
    emit runningChanged();
}

int WallTimer::interval() const { return timer.interval(); }

void WallTimer::setInterval(int given) {
    const int interval = given < 0 ? 0 : given;
    if (interval == timer.interval())
        return;
    timer.setInterval(interval);
    emit intervalChanged();
}

bool WallTimer::repeat() const { return !timer.isSingleShot(); }

void WallTimer::setRepeat(bool repeat) {
    if (repeat == !timer.isSingleShot())
        return;
    timer.setSingleShot(!repeat);
    emit repeatChanged();
}

bool WallTimer::running() const { return going; }

void WallTimer::start() {
    if (!going)
        restart();
}

void WallTimer::restart() {
    timer.start();
    goes(true);
}

void WallTimer::stop() {
    timer.stop();
    goes(false);
}
