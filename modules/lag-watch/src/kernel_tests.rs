use super::*;
use std::collections::BTreeMap;

#[test]
fn a_pressure_file_gives_its_totals() {
    let text = "some avg10=1.20 avg60=0.80 avg300=0.50 total=123456\n\
                full avg10=0.10 avg60=0.00 avg300=0.00 total=789\n";
    assert_eq!(
        stall(text),
        Stall {
            some: 123_456,
            full: 789
        }
    );
    assert_eq!(
        stall("some avg10=0.00 avg60=0.00 avg300=0.00 total=5\n").full,
        0
    );
}

#[test]
fn the_machine_is_read_from_its_pressure_or_not_at_all() {
    let proc = std::env::temp_dir().join(format!("lag-watch-machine-{}", std::process::id()));
    assert_eq!(machine(&proc), None, "no pressure folder read as a machine");
    fs::create_dir_all(proc.join("pressure")).expect("a pressure folder is made");
    let some = |total: u64| format!("some avg10=0.00 avg60=0.00 avg300=0.00 total={total}\n");
    fs::write(proc.join("pressure/cpu"), some(7)).expect("cpu is written");
    fs::write(proc.join("pressure/io"), some(9)).expect("io is written");
    let read = machine(&proc);
    fs::remove_dir_all(&proc).ok();
    let read = read.expect("a machine with pressure is read");
    assert_eq!(
        (read.cpu.some, read.memory.some, read.io.some),
        (7, 0, 9),
        "the machine's stalls weren't its pressure files'"
    );
}

#[test]
fn memory_available_is_meminfo_s_in_mib_or_none() {
    let meminfo = "MemTotal: 65536000 kB\nMemAvailable:   16777216 kB\n";
    assert_eq!(available_mib(meminfo), Some(16_384), "MemAvailable misread");
    assert_eq!(
        available_mib("MemTotal: 1 kB\n"),
        None,
        "a meminfo without MemAvailable read as some"
    );
}

#[test]
fn the_drive_io_cost_paces_is_read_from_the_root_s_row_that_says_so() {
    let stat = "253:0 rbytes=1 wbytes=2 rios=3 wios=4 dbytes=0 dios=0\n\
                259:0 rbytes=9 wbytes=8 rios=7 wios=6 dbytes=0 dios=0 cost.vrate=87.50 \
                cost.usage=123456 cost.wait=0 cost.indebt=0 cost.indelay=0\n";
    assert_eq!(
        paced(stat),
        Some(Paced {
            device: "259:0".to_owned(),
            usage_us: 123_456,
            vrate: 87.5
        }),
        "the paced drive's row was misread, or a row io.cost doesn't pace was taken"
    );
    assert_eq!(
        paced("259:0 rbytes=9 wbytes=8\n"),
        None,
        "a drive io.cost doesn't pace read as paced"
    );
}

#[test]
fn a_drive_s_reads_come_from_its_own_row_not_a_layer_over_it() {
    let stats = "  259       0 nvme0n1 5000 10 400000 4100 900 0 8000 300 0 2000 4400\n \
                 259       1 nvme0n1p1 70 0 900 8 0 0 0 0 0 9 8\n \
                 253       0 dm-0 4990 0 399000 99000 900 0 8000 700 0 9000 99700\n";
    assert_eq!(
        reads(stats, "259:0"),
        Some(Reads {
            reads: 5000,
            read_ms: 4100
        }),
        "the drive's reads were misread, or a partition's or a layer's taken"
    );
    assert_eq!(reads(stats, "8:0"), None, "a drive not listed read as some");
}

#[test]
fn a_keyed_file_gives_the_field_named_and_not_one_it_starts() {
    let text = "workingset_refault_anon 12\nworkingset_refault_anon_x 99\nanon 4096\n";
    assert_eq!(field(text, "workingset_refault_anon"), 12);
    assert_eq!(field(text, "anon"), 4096);
    assert_eq!(field(text, "file"), 0);
}

#[test]
fn a_thread_is_asleep_unless_its_stat_says_it_runs_or_is_ready() {
    assert!(
        asleep("7 (Chrome_ChildIOT) S 1 7 7 0 -1\n"),
        "a sleeping thread counted as ready"
    );
    assert!(
        asleep("7 (a (b) c) D 1 7 7 0 -1\n"),
        "a thread in disk sleep, named with brackets, counted as ready"
    );
    assert!(
        !asleep("7 (CrBrowserMain) R 1 7 7 0 -1\n"),
        "a ready thread counted as asleep"
    );
    assert!(!asleep(""), "an unread stat counted as asleep");
}

#[test]
fn a_schedstat_gives_run_wait_and_slices() {
    assert_eq!(
        sched("1621278039012 163383489014 6999273\n"),
        Some(Sched {
            run_ns: 1_621_278_039_012,
            wait_ns: 163_383_489_014,
            slices: 6_999_273,
            fair_ns: None,
            owed: (0, 0)
        })
    );
    assert_eq!(sched(""), None);
}

#[test]
fn a_sched_file_gives_the_time_blocked_only_while_it_is_kept() {
    let kept = "Chrome_ChildIOT (7, #threads: 30)\n\
                ----------------------------------------\n\
                se.sum_exec_runtime          :          1.019739\n\
                stats.sum_sleep_runtime      :       9000.000000\n\
                stats.sum_block_runtime      :        842.500125\n\
                stats.block_max              :        300.000000\n";
    assert_eq!(
        blocked(kept),
        Some(842_500_125),
        "the time blocked wasn't read from its line"
    );
    let unkept = "cat (7, #threads: 1)\n\
                  se.sum_exec_runtime          :          1.019739\n";
    assert_eq!(blocked(unkept), None, "a file without it read as blocked");
}

#[test]
fn a_sched_file_gives_the_wait_for_a_cpu_never_the_wait_for_a_disk() {
    let kept = "slack (7, #threads: 30)\n\
                ----------------------------------------\n\
                iowait_sum                   :        900.000000\n\
                wait_sum                     :         12.250000\n";
    assert_eq!(
        waited(kept),
        Some(12_250_000),
        "the wait wasn't read from its line"
    );
    let only_io = "slack (7, #threads: 30)\n\
                   ----------------------------------------\n\
                   iowait_sum                   :        900.000000\n";
    assert_eq!(
        waited(only_io),
        None,
        "a wait for a disk read as one for a CPU"
    );
}

#[test]
fn a_dotted_sched_file_gives_the_wait_for_a_cpu_never_the_wait_for_a_disk() {
    // 7.3.4 prints the bare key, but some older kernels print the stats
    // under a dotted prefix, so the wait is read there too. The wait for a
    // disk comes first, so a key read by its ending alone would take it.
    let kept = a_sched(
        "slack",
        "7",
        "se.statistics.iowait_sum     :        900.000000\n\
         se.statistics.wait_sum       :         12.250000\n",
    );
    assert_eq!(
        waited(&kept),
        Some(12_250_000),
        "the wait wasn't read from its dotted line"
    );
    let only_io = a_sched(
        "slack",
        "7",
        "se.statistics.iowait_sum     :        900.000000\n",
    );
    assert_eq!(
        waited(&only_io),
        None,
        "a dotted wait for a disk read as one for a CPU"
    );
}

#[test]
fn a_thread_s_name_can_t_forge_its_fair_count() {
    // The kernel prints the name a thread gave itself as it was given,
    // newlines and all, so this one's header spans three lines, the second
    // a wait of its own; as 7.3.4 printed it on 27 November.
    let forged = "\nwait_sum:9e9\n (7, #threads: 30)\n\
                  -------------------------------------------------------------------\n\
                  wait_sum                     :         12.250000\n";
    assert_eq!(
        waited(forged),
        Some(12_250_000),
        "a wait was read from the thread's name"
    );
    // Nor while schedstats are off and the kernel prints no wait at all.
    let unkept = "\nwait_sum:9e9\n (7, #threads: 30)\n\
                  -------------------------------------------------------------------\n\
                  se.sum_exec_runtime          :          1.019739\n";
    assert_eq!(
        waited(unkept),
        None,
        "a wait was read from the thread's name"
    );
    // Nor with a rule of its own, which is shorter than the kernel's.
    let ruled = "\n-\nwait_sum:1\n (7, #threads: 30)\n\
                 -------------------------------------------------------------------\n\
                 se.sum_exec_runtime          :          1.019739\n";
    assert_eq!(
        waited(ruled),
        None,
        "a wait was read past the name's own rule"
    );
}

#[test]
fn a_thread_s_fair_count_is_read_beside_its_schedstat() {
    let root = std::env::temp_dir().join(format!("lag-watch-wait-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    let kept = root.join("7/task/7/schedstat");
    write(&kept, "5000000 999000000 40\n");
    write(
        &kept.with_file_name("sched"),
        "slack (7, #threads: 1)\n----------------\nwait_sum : 2.000000\n",
    );
    assert_eq!(
        read_sched(&kept),
        Some(Sched {
            run_ns: 5_000_000,
            wait_ns: 999_000_000,
            slices: 40,
            fair_ns: Some(2_000_000),
            owed: (0, 0)
        }),
        "the fair count wasn't read beside the schedstat"
    );
    let unkept = root.join("8/task/8/schedstat");
    write(&unkept, "5000000 3000000 40\n");
    assert_eq!(
        read_sched(&unkept).map(|s| (s.wait_ns, s.fair_ns)),
        Some((3_000_000, None)),
        "a thread with no fair count lost its wait"
    );
    assert_eq!(read_sched(&root.join("9/task/9/schedstat")), None);
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn a_wait_is_the_lesser_of_the_two_counts() {
    let at = |wait_ns, fair_ns| Sched {
        wait_ns,
        fair_ns,
        ..Sched::default()
    };
    let then = at(1_000_000_000, Some(500_000_000));
    assert_eq!(
        at(1_999_000_000, Some(500_400_000)).waited_since(&then),
        400_000,
        "a sleep the schedstat counted read as a wait"
    );
    assert_eq!(
        at(1_000_125_000, Some(500_310_000)).waited_since(&then),
        125_000,
        "a sleep the fair count counted read as a wait"
    );
    assert_eq!(
        at(1_003_000_000, None).waited_since(&at(1_000_000_000, None)),
        3_000_000,
        "a thread with no fair count lost its wait"
    );
    assert_eq!(
        at(1_003_000_000, Some(100)).waited_since(&then),
        3_000_000,
        "a fair count that went back wasn't left for the schedstat's"
    );
}

/// Reads `reads` in turn, each crediting from the one before, and
/// gives what each window between them waited.
fn windows(reads: &[(u64, u64)]) -> Vec<u64> {
    let mut old = Sched {
        wait_ns: reads[0].0,
        fair_ns: Some(reads[0].1),
        ..Sched::default()
    };
    let mut waited = Vec::new();
    for &(wait_ns, fair) in &reads[1..] {
        let mut now = Sched {
            wait_ns,
            fair_ns: Some(fair),
            ..Sched::default()
        };
        waited.push(now.waited_since(&old));
        now.credit_since(&old);
        old = now;
    }
    waited
}

#[test]
fn a_wait_the_two_count_either_side_of_a_read_is_counted_once_both_have() {
    // A 500 ms wait that moved CPUs 200 ms in: the schedstat books
    // those 200 ms at the move, before the read; the fair count books
    // all 500 at the end, after it.
    assert_eq!(
        windows(&[(0, 0), (200, 0), (500, 500)]),
        [0, 500],
        "a wait split across a read was lost"
    );
    // A wait that ends between the two files' reads: the fair count
    // has it at the read, the schedstat only at the next.
    assert_eq!(
        windows(&[(0, 0), (0, 300), (300, 300)]),
        [0, 300],
        "a wait ending between the files was lost"
    );
}

#[test]
fn a_sleep_one_count_books_is_let_go_after_a_window() {
    // The schedstat books a 4 s sleep; the fair count never matches it,
    // so it's let go and later waits are counted as they come.
    assert_eq!(
        windows(&[(0, 0), (4_000, 10), (4_020, 30), (4_050, 60)]),
        [10, 20, 30],
        "a sleep one count booked passed as a wait"
    );
    assert_eq!(
        windows(&[(0, 0), (10, 300), (30, 320), (60, 350)]),
        [10, 20, 30],
        "a sleep the fair count booked passed as a wait"
    );
    // Let go means let go: when the fair count later runs ahead with a
    // sleep of its own, the schedstat's old 4 s isn't there to pair with.
    assert_eq!(
        windows(&[(0, 0), (4_000, 10), (4_020, 30), (4_040, 530)]),
        [10, 20, 20],
        "a sleep one count booked was kept past a window"
    );
}

#[test]
fn a_sleep_one_count_booked_lends_the_other_s_excess_only_beside_it() {
    // A real wait of 20 a window, the fair count 10 over it each window
    // (a sleeper queued before it leaves), and one 4 s sleep the
    // schedstat books. The fair count's excess is counted only in the
    // windows either side of the sleep, never after.
    assert_eq!(
        windows(&[
            (0, 0),
            (20, 30),
            (4_040, 60),
            (4_060, 90),
            (4_080, 120),
            (4_100, 150)
        ]),
        [20, 40, 30, 20, 20],
        "the fair count's excess went on being counted after a sleep"
    );
}

#[test]
fn a_wait_queued_at_two_reads_loses_what_the_schedstat_booked_before_them() {
    // Reads at 0, 10, 20 and 30 s, and a thread queued from 9 s to 21 s
    // that moved CPUs at 9.5 s: the schedstat books 500 ms at the move,
    // let go at the read at 20 s, and 11 500 at the end; the fair count
    // books all 12 000 at the end. This loss is the price the comment on
    // `waited_since` owns; a change to how long what's owed is kept
    // shows here.
    assert_eq!(
        windows(&[(0, 0), (500, 0), (500, 0), (12_000, 12_000)]),
        [0, 0, 11_500],
        "what the schedstat booked two reads before a wait ended wasn't let go"
    );
    // Two waits in a row, each moved while queued: one of 500 ms moved
    // 200 in, ending in the second window; one of 600 ms moved 300 in,
    // ending in the third. The fair count's 200 of the first pairs with
    // the second's early 300, so the first's early 200 is never paid.
    assert_eq!(
        windows(&[(0, 0), (200, 0), (800, 500), (1_100, 1_100)]),
        [0, 500, 400],
        "the lesser early part of two waits in a row wasn't lost"
    );
}

#[test]
fn growth_that_paid_the_other_count_s_debt_isn_t_owed_again() {
    // The fair count books 10 a window before the schedstat does; the
    // schedstat's 10 pays it, then the fair count runs 10 ahead with
    // nothing to pair with. Owing the 10 that paid would count 20 where
    // each count grew by 10 in all.
    assert_eq!(
        windows(&[(0, 0), (0, 10), (10, 10), (10, 20)]),
        [0, 10, 0],
        "the schedstat's growth that paid the fair count was owed again"
    );
    assert_eq!(
        windows(&[(0, 0), (10, 0), (10, 10), (20, 10)]),
        [0, 10, 0],
        "the fair count's growth that paid the schedstat was owed again"
    );
}

#[test]
fn what_is_owed_is_let_go_when_the_fair_count_goes_back() {
    // A 4 s sleep the schedstat books, then the fair count goes back, as
    // when schedstats are turned off and on, then a sleeper the fair count
    // books: the 4 s owed before mustn't pair with it.
    assert_eq!(
        windows(&[(0, 0), (4_000, 10), (4_010, 5), (4_020, 505)]),
        [10, 10, 10],
        "what was owed before the fair count went back was kept past it"
    );
}

/// A stand-in `sched` file for thread `pid` of `comm`: the header, the
/// kernel's rule of dashes under it, then `stats`.
pub fn a_sched(comm: &str, pid: &str, stats: &str) -> String {
    format!("{comm} ({pid}, #threads: 9)\n{}\n{stats}", "-".repeat(67))
}

/// Writes `text` to a stand-in kernel file, making its folders.
pub fn write(path: &Path, text: &str) {
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
}

#[test]
fn the_watched_threads_are_found_by_their_names() {
    let root = std::env::temp_dir().join(format!("lag-watch-proc-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    write(&root.join("10/comm"), "niri\n");
    write(&root.join("10/schedstat"), "1 2 3\n");
    write(&root.join("20/comm"), "pipewire\n");
    write(&root.join("20/task/20/comm"), "pipewire\n");
    write(&root.join("20/task/21/comm"), "data-loop.0\n");
    write(&root.join("30/comm"), "chrome\n");
    write(&root.join("self/comm"), "niri\n");
    let found = seen(&root, None, &root.join("tuple.service"));
    assert_eq!(
        found,
        [
            self::found("niri", "niri", root.join("10/schedstat"), false),
            self::found(
                "pipewire",
                "data-loop.0",
                root.join("20/task/21/schedstat"),
                false
            )
        ]
    );
}

#[test]
fn only_the_niri_drawing_the_desktop_is_watched_once_it_is_known() {
    let root = std::env::temp_dir().join(format!("lag-watch-nested-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    write(&root.join("10/comm"), "niri\n");
    write(&root.join("40/comm"), "niri\n");
    write(&root.join("50/comm"), "niri\n");
    let tuple = root.join("tuple.service");
    assert_eq!(
        seen(&root, Some(40), &tuple),
        [found("niri", "niri", root.join("40/schedstat"), false)]
    );
    assert_eq!(seen(&root, None, &tuple).len(), 3);
}

/// The account the tests' processes are Joel's in.
pub const ACCOUNT: &str = "/user.slice/user-1000.slice/user@1000.service";

/// A process named `comm`, in the scope of an app Joel opened.
pub fn opened(proc: &Path, pid: &str, comm: &str) {
    write(&proc.join(pid).join("comm"), &format!("{comm}\n"));
    let scope = format!("{ACCOUNT}/app.slice/app-niri-a-70.scope");
    write(&proc.join(pid).join("cgroup"), &format!("0::{scope}\n"));
}

/// The threads found in a first look, with no app's process known yet.
fn seen(proc: &Path, compositor: Option<u32>, unit: &Path) -> Vec<Thread> {
    threads(proc, compositor, unit, &mut Apps::of_account(ACCOUNT))
}

#[test]
fn a_thread_s_nice_and_start_are_read_past_a_name_holding_spaces_and_brackets() {
    let stat = "72 (chrome (a) b) S 70 1 1 0 -1 4194560 1 0 0 0 5 6 0 0 25 5 30 0 99\n";
    assert_eq!(nice(stat), Some(5));
    assert_eq!(started(stat), Some(99));
    assert_eq!(
        nice("72 (chrome) S 70 1 1 0 -1 4194560 1 0 0 0 5 6 0 0 12 -8"),
        Some(-8)
    );
    assert_eq!(nice("72 (chrome) S 70"), None);
    assert_eq!(started("72 (chrome) S 70"), None);
    assert_eq!(nice(""), None);
}

fn found(label: &'static str, name: &str, schedstat: PathBuf, call: bool) -> Thread {
    Thread {
        label,
        name: name.to_string(),
        schedstat,
        call,
    }
}

#[test]
fn a_call_s_threads_are_found_while_it_carries_one() {
    let root = std::env::temp_dir().join(format!("lag-watch-call-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    let proc = root.join("proc");
    write(&root.join("tuple.service/cgroup.procs"), "60\n");
    write(&proc.join("60/comm"), ".tuple-wrapped\n");
    write(&proc.join("60/task/60/comm"), ".tuple-wrapped\n");
    write(&proc.join("60/task/61/comm"), "Signaling\n");
    write(&proc.join("60/task/62/comm"), "AudioEncoder\n");
    opened(&proc, "30", "chrome");
    write(&proc.join("30/task/31/comm"), "WebRTC_Network\n");
    write(&proc.join("30/task/32/comm"), "ThreadPoolAudio\n");
    write(&proc.join("30/task/33/comm"), "AudioOutputDevi\n");
    write(&proc.join("30/task/34/comm"), "ThreadPoolForeg\n");
    let task = |pid: &str, tid: &str| proc.join(format!("{pid}/task/{tid}/schedstat"));
    // A tab with a peer connection playing sound is no call of
    // Chrome's until a page records the microphone, in any of its
    // processes.
    let chrome = |proc: &Path| -> Vec<Thread> {
        seen(proc, None, &root.join("tuple.service"))
            .into_iter()
            .filter(|t| t.label == "chrome")
            .collect()
    };
    assert_eq!(chrome(&proc), []);
    // Nor while only a Chrome Joel didn't open records one, a test's.
    write(&proc.join("50/comm"), "chrome\n");
    write(
        &proc.join("50/cgroup"),
        &format!("0::{ACCOUNT}/app.slice/call-under-load.service\n"),
    );
    write(&proc.join("50/task/51/comm"), "AudioInputDevic\n");
    assert_eq!(chrome(&proc), []);
    // Nor an agent's, in the jobs slice.
    write(&proc.join("55/comm"), "chrome\n");
    write(
        &proc.join("55/cgroup"),
        &format!("0::{ACCOUNT}/jobs.slice/jobs-work.slice/work-1-2.scope\n"),
    );
    write(&proc.join("55/task/56/comm"), "AudioInputDevic\n");
    assert_eq!(chrome(&proc), []);
    // A Chrome Joel started from a terminal carries his call, though
    // its drawing isn't read.
    write(&proc.join("45/comm"), "chrome\n");
    write(
        &proc.join("45/cgroup"),
        &format!("0::{ACCOUNT}/app.slice/kitty-70-0.scope\n"),
    );
    write(&proc.join("45/task/46/comm"), "WebRTC_Network\n");
    opened(&proc, "40", "chrome");
    write(&proc.join("40/task/41/comm"), "AudioInputDevic\n");
    assert_eq!(
        seen(&proc, None, &root.join("tuple.service")),
        [
            found("chrome", "AudioInputDevic", task("40", "41"), true),
            found("chrome", "AudioOutputDevi", task("30", "33"), false),
            found("chrome", "WebRTC_Network", task("30", "31"), false),
            found("chrome", "WebRTC_Network", task("45", "46"), false),
            found("tuple", ".tuple-wrapped", task("60", "60"), false),
            found("tuple", "AudioEncoder", task("60", "62"), true),
            found("tuple", "Signaling", task("60", "61"), false),
        ]
    );
    // Out of a call, neither has a thread worth reading.
    fs::remove_file(proc.join("60/task/62/comm")).unwrap();
    fs::remove_file(proc.join("40/task/41/comm")).unwrap();
    assert_eq!(seen(&proc, None, &root.join("tuple.service")), []);
    // Nor without Tuple at all.
    assert_eq!(seen(&proc, None, &root.join("gone.service")), []);
}

#[test]
fn a_call_s_threads_count_only_while_one_carrying_it_is_read() {
    let at = |n: &str| PathBuf::from(format!("/proc/{n}/schedstat"));
    let mut read = BTreeMap::new();
    read.insert(
        found("tuple", "Signaling", at("61"), false),
        Sched::default(),
    );
    read.insert(found("niri", "niri", at("10"), false), Sched::default());
    read.insert(
        found("chrome", "AudioThread", at("31"), true),
        Sched::default(),
    );
    while_in_a_call(&mut read);
    let labels: Vec<&str> = read.keys().map(|t| t.label).collect();
    assert_eq!(labels, ["chrome", "niri"]);
}

/// How many times the stand-in's threads are read, each a walk of /proc,
/// before its encoder counts as missed: enough reads, a millisecond
/// apart, to outlast the other tests' threads ending around it.
const STAND_IN_READS: usize = 50;

// A stand-in for Tuple's daemon: this test's own process, whose thread
// names itself as WebRTC's encoder does (prctl's PR_SET_NAME, which
// std's thread names are set by), read from the kernel's own /proc.
#[test]
fn a_stand_in_s_named_threads_are_read_from_the_kernel() {
    let root = std::env::temp_dir().join(format!("lag-watch-stand-in-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    write(
        &root.join("tuple.service/cgroup.procs"),
        &format!("{}\n", std::process::id()),
    );
    let (named, go) = std::sync::mpsc::channel();
    let (stop, stopped) = std::sync::mpsc::channel::<()>();
    let encoder = std::thread::Builder::new()
        .name("AudioEncoder".into())
        .spawn(move || {
            named.send(()).unwrap();
            let _ = stopped.recv();
        })
        .unwrap();
    go.recv().unwrap();
    // This process runs the other tests' threads beside it, and by the
    // kernel's proc_task_readdir a thread exiting as `task/` is listed can
    // end the listing early or skip the threads after it: on 4 December the
    // merge train at 581326e1 missed the encoder once and found it on a
    // rebuild. So it is read until found, up to `STAND_IN_READS` times,
    // saying how many reads it took when one wasn't enough.
    let read_once = || seen(Path::new("/proc"), None, &root.join("tuple.service"));
    let is_encoder = |t: &Thread| t.label == "tuple" && t.name == "AudioEncoder";
    let reads = (1..=STAND_IN_READS).find_map(|n| {
        if n > 1 {
            std::thread::sleep(std::time::Duration::from_millis(1));
        }
        let found = read_once();
        let carrying = found.iter().find(|t| is_encoder(t))?.clone();
        Some((n, found, carrying))
    });
    let own = || tasks(&Path::new("/proc").join(std::process::id().to_string()));
    let (n, found, carrying) = reads.unwrap_or_else(|| {
        panic!(
            "the encoder wasn't found by its name in {STAND_IN_READS} reads; the kernel \
             names this process's threads {:?}",
            own().into_iter().map(|(name, _)| name).collect::<Vec<_>>()
        )
    });
    if n > 1 {
        eprintln!("the stand-in's encoder was found on read {n}");
    }
    let read = sched(&text(&carrying.schedstat));
    stop.send(()).unwrap();
    encoder.join().unwrap();
    assert!(carrying.call, "the encoder carries no call: {carrying:?}");
    assert!(read.is_some_and(|s| s.slices > 0), "{read:?}");
    assert!(
        found.iter().filter(|t| t.label == "tuple").count() > 1,
        "the stand-in's other threads weren't read: {found:?}"
    );
}

/// Two listings each cut short at a different thread, as the kernel's can
/// be when a thread exits mid-listing, together give each thread once by
/// its path: one of a name another thread shares too, and one that named
/// itself between them under the name it took.
#[test]
fn a_thread_one_listing_misses_is_found_by_the_other() {
    let task = |tid: &str, name: &str| {
        (
            name.to_string(),
            PathBuf::from(format!("/proc/60/task/{tid}/schedstat")),
        )
    };
    let lists = [
        vec![
            task("60", ".tuple-wrapped"),
            task("61", "Signaling"),
            task("63", "data-loop"),
            task("64", ".tuple-wrapped"),
        ],
        vec![
            task("60", ".tuple-wrapped"),
            task("62", "AudioEncoder"),
            task("64", "AudioDeviceBuff"),
            task("65", "data-loop"),
        ],
    ];
    let calls = std::cell::Cell::new(0);
    let (mut found, missed) = listed_twice(|| {
        let n = calls.get();
        calls.set(n + 1);
        lists[n.min(1)].clone()
    });
    found.sort_by(|a, b| a.1.cmp(&b.1));
    assert_eq!(
        found,
        [
            task("60", ".tuple-wrapped"),
            task("61", "Signaling"),
            task("62", "AudioEncoder"),
            task("63", "data-loop"),
            task("64", "AudioDeviceBuff"),
            task("65", "data-loop"),
        ],
        "a thread one listing missed was lost, one was kept twice or by its name alone, or \
         one that named itself between them kept the name it started with"
    );
    assert_eq!(
        missed,
        [task("62", "AudioEncoder"), task("65", "data-loop")],
        "what the second listing alone found was said wrongly"
    );
    assert_eq!(calls.get(), 2, "the threads weren't listed exactly twice");
}

#[test]
fn what_a_second_listing_alone_gave_is_told_by_tid_and_only_when_it_gave_any() {
    let process = Path::new("/proc/60");
    assert_eq!(
        told(process, &[]),
        None,
        "a second listing that gave nothing new was told, so each minute would be"
    );
    let missed = [(
        "Audio\nEncoder".to_string(),
        PathBuf::from("/proc/60/task/62/schedstat"),
    )];
    assert_eq!(
        told(process, &missed).as_deref(),
        Some(
            "lag-watch: a second listing of /proc/60 gave threads the first didn't, each \
             skipped or born between: [(\"62\", \"Audio\\nEncoder\")]"
        ),
        "a thread the second listing alone gave wasn't told by its tid and escaped name, or \
         was told as a sure skip"
    );
}

#[test]
fn a_cgroup_is_read_whole_or_not_at_all() {
    let root = std::env::temp_dir().join(format!("lag-watch-cg-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    write(
        &root.join("app.slice/cpu.pressure"),
        "some avg10=0 avg60=0 avg300=0 total=10\n",
    );
    write(&root.join("app.slice/memory.swap.current"), "4096\n");
    write(
        &root.join("app.slice/memory.stat"),
        "workingset_refault_anon 3\nworkingset_refault_file 4\n",
    );
    write(
        &root.join("app.slice/memory.events"),
        "low 0\nhigh 0\nmax 0\noom 2\noom_kill 1\noom_group_kill 0\n",
    );
    let g = group(&root.join("app.slice")).unwrap();
    assert_eq!((g.cpu.some, g.swap, g.refaults, g.killed), (10, 4096, 7, 1));
    assert_eq!(group(&root.join("gone.slice")), None);
}
