# Tests

    tests/run                   everything that can run on this machine
    tests/run glue stand-ins    only the stages named
    tests/run --update          write the glue snapshots again instead of comparing
    tests/run --plain-only      leave out the --merged builds

The run ends with a count and a list of what was skipped and why. A stage is
skipped when the machine lacks the tool it needs, never silently.

## The stages

| Stage | What it checks | Needs |
| --- | --- | --- |
| `scanner` | The scanner's own tests: what it finds in accepted source, and that each refusal is reported on the right line in the expected words. | cargo |
| `server` | The language server's own tests. | cargo |
| `grammar` | The corpus in `tree-sitter-rsw/test/`. | the tree-sitter CLI |
| `glue` | The glue generated for each fixture is the same, byte for byte, as the copy in `tests/glue/`. | cargo |
| `rust` | The Rust half of every example, and of the comparison project, compiles against its generated glue. | cargo |
| `stand-ins` | A C program plays Swift's part against each fixture's Rust half, under the address and undefined-behaviour sanitizers, and must print what the Swift program prints. | cargo, a C compiler |
| `programs` | Every fixture and example is built and run, plain and `--merged`, and what it prints is compared with `tests/expected/`. | swiftc |

## The fixtures

`tests/fixtures/` holds two projects that exist to be tested. Between them
they declare one of every kind of thing that can cross:

- `crossing/` has every kind of call that returns at once: scalars, enums,
  shared structs, text, lists, protocols lent and kept, Rust structs, objects,
  and functions that can fail with each kind of error.
- `waiting/` has every way an awaited call can go: ready at once, woken while
  still being polled, woken later from another thread, failing, and cancelled.

Each has a `src/main.swift` that calls everything and prints one line per
call, and the lines it should print are in `tests/expected/`.

## The stand-ins

Swift does not run everywhere this repository is worked on, and the half of
the glue most able to do damage is the Rust half: it frees memory by hand and
is called from any thread. So `tests/stand-ins/` holds a C program for each
fixture that calls the Rust half of the glue exactly as the generated Swift
does. It has to print the same lines as the fixture's `main.swift`, so both
are held to one file in `tests/expected/`.

After those lines a stand-in goes on to check what Swift has no way to print:
that everything Rust was given to keep is released exactly once, that a
cancelled call has let go of what it held by the time Swift is told, and that
cancelling from one thread while another polls ends each call exactly one way.

What the stand-ins cannot show is that the generated Swift compiles and does
the same. Only the `programs` stage shows that.

## The glue snapshots

`tests/glue/<fixture>/` holds the three generated files for each fixture. A
change to the generator shows up as a difference in files that can be read
and judged in review. When the change is meant:

    tests/run glue --update

and commit the result with the change that caused it.

## What is left out of a comparison

Counts of milliseconds become `N ms` before two outputs are compared, and the
workspace example's "Swift heard" lines are dropped, because Apple's language
model words them differently from one macOS version to the next.

## Adding a refusal

A source the scanner should turn down goes in `scanner/tests/refusals/` as a
file of its own. Then

    cd scanner && UPDATE_EXPECTED=1 cargo test --test refusals

writes the `.expected` file beside it, one `line: message` per problem. Read
it before committing it.
