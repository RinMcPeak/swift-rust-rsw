/*
 Timing code shared by every variant, so each bridge is measured the same way.

 A benchmark is run several times and the fastest round is reported, which
 filters out interruptions from the rest of the machine. Every call returns a
 number that is added into a checksum; printing the checksum stops the
 optimizer from discarding the calls, and lets the variants be checked against
 each other for the same answers.
*/

import Dispatch

let roundsPerBenchmark = 5

func measure(_ name: String, calls: Int, unitsPerCall: Int = 1, _ work: (Int) -> Int) {
    var fastestRound = UInt64.max
    var checksum = 0

    for _ in 0..<roundsPerBenchmark {
        checksum = 0
        let started = DispatchTime.now().uptimeNanoseconds
        for index in 0..<calls {
            checksum &+= work(index)
        }
        let elapsed = DispatchTime.now().uptimeNanoseconds - started
        fastestRound = min(fastestRound, elapsed)
    }

    let nanosecondsPerUnit = Double(fastestRound) / Double(calls * unitsPerCall)
    print("RESULT \(name) \(nanosecondsPerUnit) \(checksum)")
}

/* The same measurement for calls that are awaited, one after another, by a single task. */
func measureAwaiting(_ name: String, calls: Int, _ work: (Int) async -> Int) async {
    var fastestRound = UInt64.max
    var checksum = 0

    for _ in 0..<roundsPerBenchmark {
        checksum = 0
        let started = DispatchTime.now().uptimeNanoseconds
        for index in 0..<calls {
            let answer = await work(index)
            checksum &+= answer
        }
        let elapsed = DispatchTime.now().uptimeNanoseconds - started
        fastestRound = min(fastestRound, elapsed)
    }

    let nanosecondsPerCall = Double(fastestRound) / Double(calls)
    print("RESULT \(name) \(nanosecondsPerCall) \(checksum)")
}

/* Long enough that Swift stores it on the heap, as real text usually is. */
let sentence = "a sentence long enough to live on the heap"
