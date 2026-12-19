# Bridge comparison

Times the same calls through four ways of joining Swift and Rust:

    ./compare

    rsw           the .rsw tool's ordinary build
    rsw merged    the .rsw tool's build where the glue is optimized away
    BoltFFI       github.com/boltffi/boltffi, version 0.32.1
    UniFFI        github.com/mozilla/uniffi-rs, version 0.31.2

The result is a table of nanoseconds per call, fastest of five rounds.

## Before the first run

BoltFFI generates its bindings with a command-line tool that has to be
installed once. It takes a few minutes to compile:

    cargo install boltffi_cli --version 0.32.1 --locked

UniFFI needs nothing installed; its generator is built inside its own folder.
The first run downloads and compiles both libraries, so it is slow. Later runs
take seconds.

## What is measured

    two integers in, one out             add(a, b)
    two small structs in, a number out   distance(a, b) on two Points
    a string in, a number out            text_length(text), 42 characters
    a string in, a new string out        greet(name)
    Rust calling back into Swift         sum_of calls Swift 1,000 times; cost per callback
    1,000 and 10,000 structs in          total_length(points); cost per struct
    1,000 and 10,000 structs out         make_points(count); cost per struct
    a method on a long-lived object      counter.add(1) on a Rust object Swift holds
    Rust calling a callback it kept      the object calls the listener it was built with; cost per callback
    a call that can fail                 checked_divide(a, b), once succeeding and once failing
    an awaited call, ready at once       add_later(a, b), an async fn with nothing to wait for
    an awaited call, woken once          add_once_woken(a, b), which has to wait and be woken first
    an awaited call that can fail        checked_divide_later(a, b), succeeding

Each folder is a complete small project. The Rust function bodies are the same
in all three, and `Harness.swift` times them all identically. Only the bridge
differs.

## Reading the table fairly

- "under 0.1" means the optimizer folded the call into the loop around it.
  For `rsw merged` that is the intended result, not a measurement error.
- The callback row is not like for like. The .rsw tool lends Swift a protocol
  value, BoltFFI takes a closure, and UniFFI takes an object behind a trait.
  Each is the natural way to do it in that tool.
- The awaited rows measure what each bridge adds to an async call: creating
  the Rust future, polling it from Swift and collecting the result. In the
  woken row the future wakes itself, so no second thread is involved. A wake
  that really comes from another thread adds the operating system's hand-over
  between threads, which costs far more than any of these bridges and is the
  same for all of them.
- Cancellation differs between the three. BoltFFI makes every awaited call
  cancellable, so all three of its awaited rows pay for that. The .rsw tool
  makes a call cancellable when it can fail, so only its last awaited row pays.
  UniFFI does not pass a Swift task's cancellation on to Rust at all.
- These are tiny calls, chosen to expose bridge overhead. In an app, a call
  that does real work on either side makes most of these differences vanish.
- Speed is one criterion. This does not measure what each tool can express:
  streams, richer types, other languages.
