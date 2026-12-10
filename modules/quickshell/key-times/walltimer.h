// A timer that ends on its time, as a QML type, for a wait measured in
// milliseconds. QML's own Timer runs on the animation timer, which Qt
// Quick's threaded render loop steps only once a frame has swapped, so a
// wait shorter than a frame ends at the next swap or later: the launcher's
// 8 ms hold of a key for its answers never ended sooner than 11 ms in
// Joel's journal, a median 47, and 237 behind a held swap (2026-11-12 to
// 2026-11-16). This one is a Qt timer on the monotonic clock, which ends
// as soon as the event loop turns past its time. It goes once per start,
// as the hold needs, with the restart() and stop() the hold calls on
// QML's Timer. Told to `repeat`, it goes again each time it ends, as the
// tick of the launcher's watch on an opening does: on QML's Timer that
// tick came only as a frame swapped, so a frame that came late read as
// the thread held, though it slept (21 of the 22 stalls that began 150 ms
// or more into Joel's openings at 60 Hz on 2026-12-09 slept half or more
// of their time). `running` and start() are as QML's Timer has them, which
// the watch reads and calls, but for two things: `running` is read here
// and never set, and one told to repeat with no interval ends at every
// turn of the event loop until it's stopped.
#pragma once

#include <QObject>
#include <QTimer>
#include <QtQml/qqmlregistration.h>

class WallTimer : public QObject {
    Q_OBJECT
    QML_ELEMENT
    Q_PROPERTY(int interval READ interval WRITE setInterval NOTIFY intervalChanged)
    Q_PROPERTY(bool repeat READ repeat WRITE setRepeat NOTIFY repeatChanged)
    Q_PROPERTY(bool running READ running NOTIFY runningChanged)

public:
    explicit WallTimer(QObject *parent = nullptr);

    // How many milliseconds from its start it ends; one below 0 is taken
    // as 0, since Qt's timer would never end on it and hold a key for good.
    int interval() const;
    void setInterval(int interval);

    // Whether it goes again each time it ends, until it's stopped.
    bool repeat() const;
    void setRepeat(bool repeat);

    // Whether it's going: from a start until it's stopped, or until it ends
    // where it doesn't repeat, said so before it says it ended.
    bool running() const;

    // Starts it where it isn't going; one going keeps the time it has.
    Q_INVOKABLE void start();
    // Starts it from now, whether or not it was going.
    Q_INVOKABLE void restart();
    // Stops it, so it doesn't end until it's started again.
    Q_INVOKABLE void stop();

signals:
    void triggered();
    void intervalChanged();
    void repeatChanged();
    void runningChanged();

private:
    void ended();
    void goes(bool now);

    QTimer timer;
    bool going = false;
};
