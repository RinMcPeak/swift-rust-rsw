/*
 Plays Swift's part for tests/fixtures/crossing: it calls the Rust half of the
 glue directly, with C functions standing in for the Swift values Rust calls
 back, and prints the lines that the fixture's main.swift prints. Both are
 compared with tests/expected/crossing.txt.
*/

#include "glue.h"
#include "swift_like.h"

static const char *DIRECTIONS[] = { "north", "east", "south", "west" };
static const char *MATH_ERRORS[] = { "divideByZero", "tooLarge" };

/* Ramp, the Sampler. */
static double ramp_sample(const void *instance, int32_t index) {
    (void)instance;
    return index * 0.5;
}

/* Compass, the Guide. */
static InteropString compass_name(const void *instance) {
    (void)instance;
    return interop_string_copying(lent("compass"));
}

static bool compass_is_open(const void *instance, int32_t direction) {
    (void)instance;
    return direction != 3;
}

static void compass_step(const void *instance, Point *result, const Point *point, int32_t direction) {
    (void)instance;
    static const double across[] = { 0, 1, 0, -1 };
    static const double up[] = { 1, 0, -1, 0 };
    result->x = point->x + across[direction];
    result->y = point->y + up[direction];
}

static const InteropGuide COMPASS = { NULL, compass_name, compass_is_open, compass_step };

/* Tally, the Listener that Rust keeps. Rust must release each one it is given exactly once. */
typedef struct {
    long total;
    int released;
} Tally;

static void tally_changed(const void *instance, int32_t value) {
    ((Tally *)instance)->total += value;
}

static void tally_release(const void *instance) {
    ((Tally *)instance)->released++;
}

static InteropBoxedListener kept(Tally *tally) {
    InteropBoxedListener listener = { tally, tally_changed, tally_release };
    return listener;
}

static void print_points(const char *label, InteropList list) {
    const Point *points = list.items;
    printf("%s:", label);
    for (uintptr_t index = 0; index < list.count; index++) {
        printf(" %s,%s", as_swift_prints(points[index].x), as_swift_prints(points[index].y));
    }
    printf("\n");
    interop_release_list_of_Point(list);
}

static void print_thrown_text(const char *label, InteropString error) {
    printf("%s: threw ", label);
    print_and_release(error);
    printf("\n");
}

static void checked_divide(int32_t a, int32_t b) {
    int32_t value = 0, error = 0;
    if (interop_checked_divide(&value, &error, a, b)) {
        printf("checkedDivide: %d\n", value);
    } else {
        printf("checkedDivide: threw %s\n", MATH_ERRORS[error]);
    }
}

static void parsed(const char *text) {
    int32_t value = 0;
    InteropString error = { 0 };
    if (interop_parsed(&value, &error, lent(text))) {
        printf("parsed: %d\n", value);
    } else {
        print_thrown_text("parsed", error);
    }
}

static void require_positive(int32_t value) {
    InteropString error = { 0 };
    if (interop_require_positive(&error, value)) {
        printf("requirePositive: ()\n");
    } else {
        print_thrown_text("requirePositive", error);
    }
}

static void points_up_to(int32_t count) {
    InteropList list = { 0 };
    int32_t error = 0;
    if (interop_points_up_to(&list, &error, count)) {
        printf("pointsUpTo: %lu\n", (unsigned long)list.count);
        interop_release_list_of_Point(list);
    } else {
        printf("pointsUpTo: threw %s\n", MATH_ERRORS[error]);
    }
}

static void journey_or_reason(int32_t steps) {
    InteropJourney journey = { 0 };
    InteropString error = { 0 };
    if (interop_journey_or_reason(&journey, &error, COMPASS, steps)) {
        printf("journeyOrReason: %d\n", journey.steps);
        interop_release_string(journey.guide);
    } else {
        print_thrown_text("journeyOrReason", error);
    }
}

static void add_below(void *counter, int64_t amount, int64_t limit) {
    int64_t sum = 0;
    InteropString error = { 0 };
    if (interop_Counter_add_below(counter, &sum, &error, amount, limit)) {
        printf("Counter.addBelow: %lld\n", (long long)sum);
    } else {
        print_thrown_text("Counter.addBelow", error);
    }
}

int main(void) {
    interop_nothing();
    printf("add: %d\n", interop_add(2, 3));
    printf("scaled: %lld\n", (long long)interop_scaled(10, 2.5, true));
    printf("isEven: %s %s\n", interop_is_even(4) ? "true" : "false", interop_is_even(7) ? "true" : "false");
    printf("opposite: %s %s %s %s\n", DIRECTIONS[interop_opposite(0)], DIRECTIONS[interop_opposite(1)],
           DIRECTIONS[interop_opposite(2)], DIRECTIONS[interop_opposite(3)]);

    Point origin = { 0, 0 }, corner = { 3, 4 }, middle = { -1, -1 };
    printf("distance: %s\n", as_swift_prints(interop_distance(&origin, &corner)));
    interop_midpoint(&middle, &origin, &corner);
    printf("midpoint: %s %s\n", as_swift_prints(middle.x), as_swift_prints(middle.y));

    printf("textLength: %d\n", interop_text_length(lent("h\xc3\xa9llo")));
    printf("greet: ");
    print_and_release(interop_greet(lent("world"), 2));
    printf("\n");

    InteropSampler ramp = { NULL, ramp_sample };
    printf("sumOf: %s\n", as_swift_prints(interop_sum_of(ramp, 5)));

    InteropJourney journey = interop_walk(COMPASS, &origin, 4);
    printf("walk: ");
    print_and_release(journey.guide);
    printf(" to %s,%s going %s, %d steps, arrived %s\n", as_swift_prints(journey.end.x), as_swift_prints(journey.end.y),
           DIRECTIONS[journey.last], journey.steps, journey.arrived ? "true" : "false");

    Point two_points[] = { { 3, 4 }, { 6, 8 } };
    InteropSlice points = { two_points, 2 };
    printf("totalLength: %s\n", as_swift_prints(interop_total_length(points)));
    double three_numbers[] = { 1.5, 9.25, -3 };
    InteropSlice numbers = { three_numbers, 3 };
    printf("largest: %s\n", as_swift_prints(interop_largest(numbers)));

    print_points("makePoints", interop_make_points(3));
    InteropList squares = interop_squares(5);
    const int64_t *squared = squares.items;
    printf("squares: [%lld, %lld, %lld, %lld, %lld]\n", (long long)squared[0], (long long)squared[1],
           (long long)squared[2], (long long)squared[3], (long long)squared[4]);
    interop_release_list_of_i64(squares);

    checked_divide(21, 7);
    checked_divide(1, 0);
    checked_divide(INT32_MIN, -1);
    parsed(" 42 ");
    parsed("forty");
    require_positive(1);
    require_positive(0);
    points_up_to(2);
    points_up_to(2000);
    journey_or_reason(1);
    journey_or_reason(-1);

    Tally tally = { 0, 0 }, second_tally = { 0, 0 };
    void *counter = interop_Counter_new(kept(&tally));
    long long after_five = interop_Counter_add(counter, 5);
    long long after_two_more = interop_Counter_add(counter, 2);
    printf("Counter.add: %lld %lld\n", after_five, after_two_more);
    interop_Counter_notify(counter, 4);
    printf("Counter.notify: the listener heard %ld\n", tally.total);
    printf("Counter.label: ");
    print_and_release(interop_Counter_label(counter, lent("count ")));
    printf("\n");
    add_below(counter, 1, 10);
    add_below(counter, 5, 10);

    void *later = interop_Counter_starting_at(100, kept(&second_tally));
    printf("Counter.startingAt: %lld\n", (long long)interop_Counter_add(later, 1));

    /* What Swift cannot print: Rust lets go of each listener once, and only when its counter goes. */
    if (tally.released != 0 || second_tally.released != 0) {
        fprintf(stderr, "a listener was released while its counter was still alive\n");
        return 1;
    }
    interop_Counter_release(counter);
    interop_Counter_release(later);
    if (tally.released != 1 || second_tally.released != 1) {
        fprintf(stderr, "a listener was released %d and %d times, not once each\n", tally.released, second_tally.released);
        return 1;
    }
    return 0;
}
