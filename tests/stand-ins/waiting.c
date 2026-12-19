/*
 Plays Swift's part for tests/fixtures/waiting: it drives each Rust future the
 way the generated Swift does (start, poll until ready, complete) and prints
 the lines that the fixture's main.swift prints. Both are compared with
 tests/expected/waiting.txt.

 After those lines it checks what Swift has no way to print: that a cancelled
 call lets go of everything it held, and that cancelling from one thread while
 another polls never loses a call or ends one twice. Those checks print
 nothing unless they fail.
*/

#include "glue.h"
#include "swift_like.h"

#include <pthread.h>
#include <stdatomic.h>
#include <time.h>
#include <unistd.h>

enum { FAILED = 0, SUCCEEDED = 1, CANCELLED = 2 };

static void fail(const char *what) {
    fprintf(stderr, "waiting stand-in: %s\n", what);
    exit(1);
}

// ---------------------------------------------------------------------------
// A suspended Swift task, as Rust sees one
// ---------------------------------------------------------------------------

/* Rust may resume it from any thread, and must do so exactly once for each poll. */
typedef struct {
    pthread_mutex_t lock;
    pthread_cond_t resumed;
    int times_resumed;
    bool ready;
} Suspended;

static void resume(void *waiting, bool ready) {
    Suspended *task = waiting;
    pthread_mutex_lock(&task->lock);
    task->times_resumed++;
    task->ready = ready;
    pthread_cond_signal(&task->resumed);
    pthread_mutex_unlock(&task->lock);
}

typedef void (*Poll)(void *future, InteropResume resume, void *waiting);
typedef void (*Cancel)(void *future);

static bool ready_after_one_poll(void *future, Poll poll) {
    Suspended *task = calloc(1, sizeof(Suspended));
    pthread_mutex_init(&task->lock, NULL);
    pthread_cond_init(&task->resumed, NULL);

    poll(future, resume, task);
    pthread_mutex_lock(&task->lock);
    while (task->times_resumed == 0) {
        pthread_cond_wait(&task->resumed, &task->lock);
    }
    bool ready = task->ready;
    if (task->times_resumed != 1) {
        fail("one poll resumed the task more than once");
    }
    pthread_mutex_unlock(&task->lock);

    pthread_mutex_destroy(&task->lock);
    pthread_cond_destroy(&task->resumed);
    free(task);
    return ready;
}

/* What the generated Swift loop does. Returns how many polls it took. */
static int poll_until_ready(void *future, Poll poll) {
    int polls = 1;
    while (!ready_after_one_poll(future, poll)) {
        polls++;
    }
    return polls;
}

/* Cancels a future from another thread after a delay, as cancelling a Swift task from elsewhere does. */
typedef struct {
    void *future;
    Cancel cancel;
    int after_microseconds;
} Cancellation;

static void *cancel_later(void *argument) {
    Cancellation *cancellation = argument;
    usleep(cancellation->after_microseconds);
    cancellation->cancel(cancellation->future);
    return NULL;
}

static double milliseconds_now(void) {
    struct timespec now;
    clock_gettime(CLOCK_MONOTONIC, &now);
    return now.tv_sec * 1e3 + now.tv_nsec / 1e6;
}

// ---------------------------------------------------------------------------
// The Swift values Rust is given
// ---------------------------------------------------------------------------

typedef struct {
    long total;
    int released;
} Heard;

static void heard_changed(const void *instance, int32_t value) {
    ((Heard *)instance)->total += value;
}

static void heard_release(const void *instance) {
    ((Heard *)instance)->released++;
}

static InteropBoxedListener kept(Heard *heard) {
    InteropBoxedListener listener = { heard, heard_changed, heard_release };
    return listener;
}

// ---------------------------------------------------------------------------
// The lines main.swift prints
// ---------------------------------------------------------------------------

static void calls_that_cannot_fail(void) {
    void *future = interop_add_now(2, 3);
    if (poll_until_ready(future, interop_add_now_poll) != 1) {
        fail("a future with nothing to wait for took more than one poll");
    }
    printf("addNow: %d\n", interop_add_now_complete(future));

    future = interop_add_after_yields(20, 22);
    poll_until_ready(future, interop_add_after_yields_poll);
    printf("addAfterYields: %d\n", interop_add_after_yields_complete(future));

    future = interop_raced(21);
    poll_until_ready(future, interop_raced_poll);
    printf("raced: %d\n", interop_raced_complete(future));

    /* What was lent is overwritten as soon as the call has started: Rust has to have its own copy by then. */
    char name[] = "world";
    future = interop_greet_later(lent(name));
    memset(name, 'X', sizeof(name) - 1);
    poll_until_ready(future, interop_greet_later_poll);
    printf("greetLater: ");
    print_and_release(interop_greet_later_complete(future));
    printf("\n");

    Point *points = malloc(2 * sizeof(Point));
    points[0] = (Point){ 3, 4 };
    points[1] = (Point){ 6, 8 };
    InteropSlice lent_points = { points, 2 };
    future = interop_length_later(lent_points);
    free(points);
    poll_until_ready(future, interop_length_later_poll);
    printf("lengthLater: %s\n", as_swift_prints(interop_length_later_complete(future)));

    future = interop_points_later(3);
    poll_until_ready(future, interop_points_later_poll);
    InteropList list = interop_points_later_complete(future);
    const Point *listed = list.items;
    printf("pointsLater:");
    for (uintptr_t index = 0; index < list.count; index++) {
        printf(" %s,%s", as_swift_prints(listed[index].x), as_swift_prints(listed[index].y));
    }
    printf("\n");
    interop_release_list_of_Point(list);

    Point a = { 0, 0 }, b = { 4, 10 }, middle = { -1, -1 };
    future = interop_middle_later(&a, &b);
    a.x = 999;
    poll_until_ready(future, interop_middle_later_poll);
    interop_middle_later_complete(future, &middle);
    printf("middleLater: %s %s\n", as_swift_prints(middle.x), as_swift_prints(middle.y));

    future = interop_reading_later(2.5);
    poll_until_ready(future, interop_reading_later_poll);
    InteropReading reading = interop_reading_later_complete(future);
    printf("readingLater: ");
    print_and_release(reading.label);
    printf(" %s\n", as_swift_prints(reading.value));

    Heard heard = { 0, 0 };
    future = interop_notify_later(kept(&heard), 5);
    poll_until_ready(future, interop_notify_later_poll);
    interop_notify_later_complete(future);
    printf("notifyLater: the listener heard %ld\n", heard.total);
    if (heard.released != 1) {
        fail("a listener given to a finished call was not released exactly once");
    }

    void *counter = interop_Counter_new();
    future = interop_Counter_add_later(counter, 10, lent("abc"));
    poll_until_ready(future, interop_Counter_add_later_poll);
    printf("Counter.addLater: %lld\n", (long long)interop_Counter_add_later_complete(future));
    interop_Counter_release(counter);
}

static void divide_later(int32_t a, int32_t b) {
    int32_t value = 0, error = 0;
    void *future = interop_divide_later(a, b);
    poll_until_ready(future, interop_divide_later_poll);
    if (interop_divide_later_complete(future, &value, &error) == SUCCEEDED) {
        printf("divideLater: %d\n", value);
    } else {
        printf("divideLater: threw divideByZero\n");
    }
}

static void checked_points_later(int32_t count) {
    InteropList list = { 0 };
    InteropString error = { 0 };
    void *future = interop_checked_points_later(count);
    poll_until_ready(future, interop_checked_points_later_poll);
    if (interop_checked_points_later_complete(future, &list, &error) == SUCCEEDED) {
        printf("checkedPointsLater: %lu\n", (unsigned long)list.count);
        interop_release_list_of_Point(list);
    } else {
        printf("checkedPointsLater: threw ");
        print_and_release(error);
        printf("\n");
    }
}

static void checked_reading_later(double value) {
    InteropReading reading = { 0 };
    InteropString error = { 0 };
    void *future = interop_checked_reading_later(value);
    poll_until_ready(future, interop_checked_reading_later_poll);
    printf("checkedReadingLater: ");
    if (interop_checked_reading_later_complete(future, &reading, &error) == SUCCEEDED) {
        print_and_release(reading.label);
    } else {
        printf("threw ");
        print_and_release(error);
    }
    printf("\n");
}

static void calls_that_can_fail(void) {
    divide_later(21, 7);
    divide_later(21, 0);
    checked_points_later(2);
    checked_points_later(-1);
    checked_reading_later(1.5);
    checked_reading_later(-1);

    Heard heard = { 0, 0 };
    InteropString error = { 0 };
    void *future = interop_slow_notify(kept(&heard), 5);
    poll_until_ready(future, interop_slow_notify_poll);
    if (interop_slow_notify_complete(future, &error) != SUCCEEDED || heard.total != 1) {
        fail("a call that keeps a listener did not finish as it should");
    }
    printf("slowNotify: ()\n");

    int64_t sum = 0;
    void *counter = interop_Counter_new();
    future = interop_Counter_add_slowly(counter, 4, 5);
    poll_until_ready(future, interop_Counter_add_slowly_poll);
    if (interop_Counter_add_slowly_complete(future, &sum, &error) != SUCCEEDED) {
        fail("a method that can fail did not succeed");
    }
    printf("Counter.addSlowly: %lld\n", (long long)sum);
    interop_Counter_release(counter);
}

/* Polls once, has another thread cancel after a delay, and carries on polling as the Swift loop would. */
static int polls_when_cancelled_after(int milliseconds, void *future, Poll poll, Cancel cancel) {
    pthread_t canceller;
    Cancellation cancellation = { future, cancel, milliseconds * 1000 };
    pthread_create(&canceller, NULL, cancel_later, &cancellation);
    int polls = poll_until_ready(future, poll);
    pthread_join(canceller, NULL);
    return polls;
}

static void calls_cancelled_while_waiting(void) {
    int32_t value = 0, math_error = 0;
    InteropList list = { 0 };
    InteropString error = { 0 };
    double started = milliseconds_now();

    void *dividing = interop_slow_divide(21, 7, 5000);
    if (interop_guarded_calls_begun() != 0) {
        fail("a call began to run before it was first polled");
    }
    polls_when_cancelled_after(50, dividing, interop_slow_divide_poll, interop_slow_divide_cancel);
    if (interop_guarded_calls_begun() != 1) {
        fail("a call that was polled had not begun to run");
    }
    if (interop_slow_divide_complete(dividing, &value, &math_error) != CANCELLED) {
        fail("a cancelled call did not end as cancelled");
    }
    printf("slowDivide, cancelled: cancelled\n");

    void *listing = interop_slow_points(3, 5000);
    polls_when_cancelled_after(50, listing, interop_slow_points_poll, interop_slow_points_cancel);
    if (interop_slow_points_complete(listing, &list, &error) != CANCELLED) {
        fail("a cancelled call that returns a list did not end as cancelled");
    }
    printf("slowPoints, cancelled: cancelled\n");

    if (milliseconds_now() - started > 2000) {
        fail("cancelling did not cut a five-second wait short");
    }
    printf("abandoned: %lld\n", (long long)interop_abandoned());

    void *left_alone = interop_slow_divide(21, 7, 10);
    poll_until_ready(left_alone, interop_slow_divide_poll);
    if (interop_slow_divide_complete(left_alone, &value, &math_error) != SUCCEEDED) {
        fail("a call that was not cancelled did not succeed");
    }
    printf("slowDivide, left alone: %d\n", value);
}

// ---------------------------------------------------------------------------
// What Swift cannot print
// ---------------------------------------------------------------------------

static void cancelling_before_the_first_poll_ends_the_call(void) {
    int32_t value = 0, math_error = 0;
    long long abandoned_before = interop_abandoned();

    void *future = interop_slow_divide(21, 7, 5000);
    interop_slow_divide_cancel(future);
    if (poll_until_ready(future, interop_slow_divide_poll) != 1) {
        fail("a call cancelled before its first poll was not ready on that poll");
    }
    if (interop_slow_divide_complete(future, &value, &math_error) != CANCELLED) {
        fail("a call cancelled before its first poll did not end as cancelled");
    }
    /* It never ran, so the guard inside it was never made and nothing counts as abandoned. */
    if (interop_abandoned() != abandoned_before) {
        fail("a call cancelled before it ran was counted as abandoned part-way");
    }
}

static void cancelling_a_finished_call_keeps_its_value(void) {
    int32_t value = 0, math_error = 0;

    void *future = interop_slow_divide(21, 7, 5);
    poll_until_ready(future, interop_slow_divide_poll);
    interop_slow_divide_cancel(future);
    if (interop_slow_divide_complete(future, &value, &math_error) != SUCCEEDED || value != 3) {
        fail("cancelling after a call had finished threw its value away");
    }
}

static void a_cancelled_call_lets_go_of_what_it_was_given(void) {
    InteropString error = { 0 };
    int64_t sum = 0;

    Heard heard = { 0, 0 };
    void *notifying = interop_slow_notify(kept(&heard), 5000);
    polls_when_cancelled_after(20, notifying, interop_slow_notify_poll, interop_slow_notify_cancel);
    if (heard.released != 1) {
        fail("a cancelled call was still holding its listener when Swift was told it was ready");
    }
    if (interop_slow_notify_complete(notifying, &error) != CANCELLED || heard.total != 0) {
        fail("a cancelled call still told its listener");
    }
    if (heard.released != 1) {
        fail("a cancelled call released its listener more than once");
    }

    /* Swift lets go of the counter while the call is waiting: the call's own hold keeps it alive until cancelled. */
    long long dropped_before = interop_counters_dropped();
    void *counter = interop_Counter_new();
    void *adding = interop_Counter_add_slowly(counter, 4, 5000);
    interop_Counter_release(counter);
    if (ready_after_one_poll(adding, interop_Counter_add_slowly_poll)) {
        fail("a method given five seconds was ready at once");
    }
    if (interop_counters_dropped() != dropped_before) {
        fail("a counter was dropped while a call on it was still waiting");
    }
    interop_Counter_add_slowly_cancel(adding);
    poll_until_ready(adding, interop_Counter_add_slowly_poll);
    if (interop_counters_dropped() != dropped_before + 1) {
        fail("a cancelled method was still holding its counter when Swift was told it was ready");
    }
    if (interop_Counter_add_slowly_complete(adding, &sum, &error) != CANCELLED) {
        fail("a cancelled method did not end as cancelled");
    }
}

// ---------------------------------------------------------------------------
// Many threads at once
// ---------------------------------------------------------------------------

enum { THREADS = 8, CALLS_PER_THREAD = 600 };

static atomic_long wrong_answers;
static atomic_long calls_cancelled;
static atomic_long calls_finished;

static void *await_many(void *unused) {
    (void)unused;
    for (int32_t number = 0; number < CALLS_PER_THREAD; number++) {
        void *future = interop_raced(number);
        poll_until_ready(future, interop_raced_poll);
        if (interop_raced_complete(future) != number * 2) {
            atomic_fetch_add(&wrong_answers, 1);
        }
    }
    return NULL;
}

/* A call that finishes in about a millisecond, cancelled at about that moment: it must end exactly one way. */
static void *race_cancelling_against_finishing(void *argument) {
    int microseconds_before_cancelling = *(int *)argument;
    for (int32_t number = 1; number <= CALLS_PER_THREAD / 4; number++) {
        pthread_t canceller;
        int32_t value = 0, math_error = 0;
        void *future = interop_slow_divide(number * 7, 7, 1);
        Cancellation cancellation = { future, interop_slow_divide_cancel, microseconds_before_cancelling };
        pthread_create(&canceller, NULL, cancel_later, &cancellation);
        poll_until_ready(future, interop_slow_divide_poll);
        /* The canceller must be done with the future before complete gives it up. */
        pthread_join(canceller, NULL);

        InteropEnding ending = interop_slow_divide_complete(future, &value, &math_error);
        if (ending == CANCELLED) {
            atomic_fetch_add(&calls_cancelled, 1);
        } else if (ending == SUCCEEDED && value == number) {
            atomic_fetch_add(&calls_finished, 1);
        } else {
            atomic_fetch_add(&wrong_answers, 1);
        }
    }
    return NULL;
}

static void run_on_every_thread(void *(*work)(void *), int *arguments) {
    pthread_t threads[THREADS];
    for (int index = 0; index < THREADS; index++) {
        pthread_create(&threads[index], NULL, work, arguments ? &arguments[index] : NULL);
    }
    for (int index = 0; index < THREADS; index++) {
        pthread_join(threads[index], NULL);
    }
}

static void many_threads_at_once(void) {
    run_on_every_thread(await_many, NULL);
    if (atomic_load(&wrong_answers) != 0) {
        fail("calls awaited from several threads at once gave wrong answers");
    }

    int delays[THREADS] = { 0, 300, 700, 900, 1000, 1100, 1300, 2000 };
    run_on_every_thread(race_cancelling_against_finishing, delays);
    long expected = THREADS * (CALLS_PER_THREAD / 4);
    if (atomic_load(&wrong_answers) != 0 || atomic_load(&calls_cancelled) + atomic_load(&calls_finished) != expected) {
        fail("a call that was cancelled as it finished ended neither way, or both");
    }
    fprintf(stderr, "waiting stand-in: of %ld calls cancelled as they finished, %ld were cancelled and %ld finished\n",
            expected, atomic_load(&calls_cancelled), atomic_load(&calls_finished));
}

int main(void) {
    calls_that_cannot_fail();
    calls_that_can_fail();
    calls_cancelled_while_waiting();

    cancelling_before_the_first_poll_ends_the_call();
    cancelling_a_finished_call_keeps_its_value();
    a_cancelled_call_lets_go_of_what_it_was_given();
    many_threads_at_once();
    return 0;
}
