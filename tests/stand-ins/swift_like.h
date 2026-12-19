/*
 Small helpers for the stand-ins, which play Swift's part against the Rust half
 of the glue. A stand-in has to print exactly what the Swift program prints, so
 numbers are written the way Swift writes them.
*/

#ifndef SWIFT_LIKE_H
#define SWIFT_LIKE_H

#include <stdio.h>
#include <stdlib.h>
#include <string.h>

/* A Double as Swift prints it: the shortest text that reads back as the same number, with `.0` on a whole one. */
static const char *as_swift_prints(double value) {
    static char texts[8][40];
    static int next = 0;
    char *text = texts[next++ % 8];
    for (int digits = 1; digits <= 17; digits++) {
        snprintf(text, 40, "%.*g", digits, value);
        if (strtod(text, NULL) == value) {
            break;
        }
    }
    if (!strpbrk(text, ".en")) {
        strcat(text, ".0");
    }
    return text;
}

/* Text lent to Rust for the length of one call. */
static InteropText lent(const char *text) {
    InteropText lending = { (const uint8_t *)text, strlen(text) };
    return lending;
}

/* Prints a String that Rust returned, then hands it back, which is what Swift does once it has copied it. */
static void print_and_release(InteropString owned) {
    printf("%.*s", (int)owned.length, (const char *)owned.bytes);
    interop_release_string(owned);
}

#endif
