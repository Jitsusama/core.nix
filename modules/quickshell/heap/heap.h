// How much of the shell's JavaScript heap is live, as a QML singleton, so
// the launcher can say it beside the collection it runs on closing. From
// outside the shell only the heap's resident pages can be read, which Qt's
// collector keeps while any item in a chunk is live, so they overstate
// what's live by two to three times; heap.cpp says what's read instead.
#pragma once

#include <QObject>
#include <QVariantMap>
#include <QtQml/qqmlregistration.h>

class QJSEngine;
class QQmlEngine;

class Heap : public QObject {
    Q_OBJECT
    QML_ELEMENT
    QML_SINGLETON

public:
    explicit Heap(QJSEngine *engine, QObject *parent = nullptr);

    static Heap *create(QQmlEngine *qmlEngine, QJSEngine *engine);

    // The heap as it stands, in megabytes: `live`, what its items take;
    // `held`, the chunks and large items it keeps for them; `resident`, the
    // pages of what's held in memory, lent ones not yet taken among them,
    // and each chunk's header, which `held` leaves out, so it may pass
    // `held` by a little, or -1 when the kernel won't say; and `outside`,
    // what its strings and objects hold beyond the heap; and `free`, of what
    // it holds, the resident pages with nothing in them, which could go
    // back to the kernel without moving anything, or -1 as `resident` is;
    // `chunks`, what its chunks hold, large items aside; `collectsAt`, what
    // they may hold before a miss in the free lists starts the collector,
    // once the room is made; and `collectsOutsideAt`, what may be held
    // outside before the collector starts. Read after a collection, live
    // is what survived it.
    Q_INVOKABLE QVariantMap weigh() const;

    // Where the heap stands against the collector, as weigh() says it but
    // without walking a chunk, so it's cheap enough to read as an opening
    // is asked: `chunks`, `collectsAt`, `outside` and `collectsOutsideAt`,
    // in megabytes; `room`, the room left, or -1 with none; `made`, what's
    // been made in the chunks since the room was left or the last
    // collection ended, whichever came later, which a miss past
    // `collectsAt` starts the collector at once it reaches `room`;
    // `collectsEarlyIn`, how much more may be made before a collection
    // starts early to keep slots free (keepFree), or -1 when none will;
    // `madeInAll`, what's been made in the chunks since the engine began,
    // so two readings say what was made between them; and `collecting`,
    // whether a collection is under way between its slices. Openings whose
    // longest stall the collector ran in say it, read once their room is
    // left: the room each limit had as they began, which nothing else says.
    Q_INVOKABLE QVariantMap standing() const;

    // How many milliseconds Qt's collector has spent collecting since the
    // module was made, its slices between other work included, so a key
    // timed from one reading to the next says how much of it was the
    // collector's (Joel's slowest keys waited on it, 2026-11-12).
    Q_INVOKABLE double collected() const;

    // Starts a collection in Qt's own slices, as a miss in its free lists
    // starts one, rather than all at once, as gc() runs one, and says
    // whether it did: none starts while one is under way, Qt's or one
    // asked here, nor while Qt holds the collector off, so asking again
    // mid-cycle starts no second. The first slice runs here, and the event
    // loop runs the rest (heap.cpp), so a key heard between them waits for
    // one slice, not the whole collection. slicesEnded() is emitted once
    // it's ended, however it ends: by its own slices, by one a miss steps on
    // (qtdeclarative-collector-keeps-up.patch), or finished by gc().
    Q_INVOKABLE bool collectInSlices();

    // The collection collectInSlices() last started, so far: `total`, the
    // collector's milliseconds in it; `longest`, the most of them in one
    // slice, its first or one the event loop ran, which is what a key heard
    // between them may wait for; and `slices`, how many those were. A
    // slice a miss stepped on inside other work is in the total only.
    Q_INVOKABLE QVariantMap slices() const;

    // What jemalloc, which Quickshell allocates through, holds outside the
    // heap, in megabytes: `used`, what's allocated and not yet freed;
    // `resident`, its pages in memory; and `kept`, the pages it was handed
    // back and keeps for a while before giving them to the kernel. Empty
    // where the process doesn't allocate through jemalloc.
    Q_INVOKABLE QVariantMap allocator() const;

    // Lets this many megabytes be made in the heap's chunks before a miss
    // in its free lists starts the collector, and its strings hold as many
    // more outside it, counted from the ask and again from the end of
    // every collection: up to 1024, and none for 0 or what isn't a number,
    // outside the heap as Qt lowers its limit. The room is in what's made,
    // not in new chunks: a miss before it's made takes a chunk only where
    // no free run fits, and once a room or free slots are asked for, a miss
    // starts the collector only while the chunks hold more than the room
    // and those free slots beyond what the last collection left in use,
    // where Qt lets them hold twice it, so what's held follows what's live.
    // Asked as an opening is asked, so the opening's allocations don't
    // start one, whatever was made while it was shut, and the closing's
    // collects what they left; another is asked after that collection, for
    // the time it's shut, which is then about what's made between two
    // collections (heap.cpp).
    Q_INVOKABLE void leaveRoom(double megabytes);

    // Keeps this many megabytes of the chunks free: once the room is made,
    // a collection starts as soon as what's been made since the last one
    // leaves less than this free, without waiting for a miss, in a heap
    // that holds this and the room beyond what's live; a smaller one grows
    // to that at its misses first. Up to 1024, and none for 0 or what isn't
    // a number. Asked once, for the room an opening is left, so an opening
    // finds its room in slots the heap already holds: taking new chunks for
    // it, each then kept by the few items that outlive the opening, is how
    // what the shell held climbed while what was live stayed (heap.cpp).
    Q_INVOKABLE void keepFree(double megabytes);

    // Gives the heap's free pages, the ones weigh() counts as `free`, back
    // to the kernel, and says how many megabytes of them were resident.
    // Asked once a collection is done, since a collection under way may
    // still be reading them; it gives nothing back while one is.
    Q_INVOKABLE double giveBack();

    // Lends the same free pages back to the kernel, which takes them only
    // when memory runs short, and says how many megabytes of them were
    // resident: a page lent and not yet taken is still resident, so it's
    // counted again at each lending until the kernel takes it. Until then,
    // a page Qt writes again keeps its frame, where one given back faults
    // in a zeroed one (on a CPU that tracks dirty pages in software, the
    // write still takes a fault, though one that zeroes nothing); one it
    // took comes back zeroed, as Qt zeroes what it makes anyway. Asked after
    // the closing's collection, and, as giveBack(), never during one. A
    // span the kernel refuses to take lent is warned of once and not
    // counted.
    Q_INVOKABLE double lendBack();

    // How many megabytes of the whole process the kernel holds lent, to
    // take when memory runs short: smaps_rollup's LazyFree, which counts
    // what was lent and not yet taken, so what the shell's weight, which
    // counts it as resident, would lose under pressure. -1 when the kernel
    // doesn't say.
    Q_INVOKABLE double lent() const;

    // What's live, by what each item is: `classes`, the `top` largest of
    // Qt's classes, each a list of its name, megabytes and count; and
    // `shapes`, the `top` largest shapes, each its class, its first six
    // property names joined by commas, how many names it has, its
    // megabytes and its count, a name taken from data said as `~`; `places`,
    // the `top` largest places in the code closures and calls' contexts
    // came from, each its file, line and name, as `Launcher.qml:943
    // spotsFrom`, its megabytes and its count; `total`,
    // the megabytes of every class; `ms`, how long counting took; and
    // `said`, all of it as one line. While a collection is under way it
    // counts nothing and answers only `busy`.
    Q_INVOKABLE QVariantMap census(int top) const;

    // What's live, by the QML property that holds it: properties of one
    // name declared in one file counted together, the file named after its
    // folder, as `launcher/Spend.qml rows`, and each file's functions as
    // `File.qml (functions)`. Each item is counted once, for the first
    // holder reaching it in the order of their names, so what several share,
    // as the shapes of objects made alike, goes to the one sorting first;
    // what the engine keeps of its own is counted before any. `holders`, the
    // `top` that hold the most, each its name, its megabytes and its count;
    // `names` and `named`, how many there were and how many it named before
    // `namingMs` had passed, what the rest hold being `unnamed`;
    // `themselves`, the megabytes of the objects, their properties' storage
    // and the QML contexts, which no property is said to hold; `engine`, its
    // builtins, global object, shapes, names and compiled code; `contexts`,
    // what's reached from the contexts and the scripts they import and no
    // property; `objects`, what's reached from the objects otherwise, their
    // children and the like; `rest`, what none of them reaches: what's held
    // from C++, and what was made since the last collection and is no longer
    // reached; `total`, `ms` and `said`, as census() says them. It
    // marks what each reaches with the collector's own marks and clears
    // them before it returns, so while a collection is under way it counts
    // nothing and answers only `busy`, and with marks already set outside
    // one, which the sweep should leave none of, `busy` and `marked`.
    Q_INVOKABLE QVariantMap holders(int top, int namingMs = 100) const;

    // What letting go of one holder, named as holders() names it, would
    // free: what its values reach that the next collection's own marking
    // wouldn't reach without them, from the engine, the JavaScript stack,
    // the values C++ keeps and the objects that stay alive unreached,
    // through every other property of the objects those reach. Every other
    // holder stays as it is, so memory it shares with another is kept by
    // that other. What an object nothing reaches holds, the sweep's
    // anyway, isn't counted. It counts the heap's own items, and the text
    // their strings keep outside the heap that letting go would really
    // free: text only those strings share is counted once, and text shared
    // with a QString still reached beyond them, or one no collection has
    // freed yet, isn't counted: the first keeps it, and the second can't
    // be told apart from the first until a collection frees it.
    // So it differs from weigh()'s `outside`, Qt's own count, which charges
    // each string for its text whether it's shared or not. What C++ keeps
    // for an object the collector would delete isn't counted, nor is the
    // storage of an object of the holder's own file that only the holder
    // keeps, a few bytes each, though all its values reach is.
    // `held`, whether any property so named holds a value the heap keeps;
    // `freed`, its megabytes; `outside`, the megabytes of that text;
    // `count`; `ms`; `said`, one line naming it, or saying no property
    // holds anything so named; and, only when one holds something,
    // `holder`. It marks with the collector's own marks and clears them, so
    // it answers `busy`, and `marked`, as holders() does.
    Q_INVOKABLE QVariantMap freedBy(const QString &holder) const;

signals:
    // The collection collectInSlices() started has ended (slices()).
    void slicesEnded();

protected:
    bool eventFilter(QObject *watched, QEvent *event) override;

private:
    // Times one slice the event loop runs of a collection asked here, and
    // says it's ended once none is under way.
    void sliceRun(double ms);

    QJSEngine *engine;
    // The collection asked here: whether its slices are still being timed,
    // the collector's count as it began, its longest slice and how many.
    bool slicing = false;
    double slicedFrom = 0;
    double longestSlice = 0;
    int slicesRun = 0;
};
