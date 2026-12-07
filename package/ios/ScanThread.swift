internal import Foundation

/// A thread of its own that runs jobs one at a time, in the order they come, so a scan's tracing and fontc never run
/// on the main thread, which JavaScript shares in NitroUI. It gets the 8 MB stack a Mac's main thread has, rather than
/// a dispatch queue's half megabyte, as fontc's work is written for a compiler's command line.
final class ScanThread {
  private static let stackSize = 8 * 1024 * 1024

  private let condition = NSCondition()
  private var jobs: [() -> Void] = []
  private var isStopping = false

  init(name: String) {
    let thread = Thread { [self] in runJobs() }
    thread.name = name
    thread.stackSize = Self.stackSize
    thread.qualityOfService = .userInitiated
    thread.start()
  }

  /// Runs `job` on the thread, after every job before it.
  func run(_ job: @escaping () -> Void) {
    condition.lock()
    defer { condition.unlock() }
    jobs.append(job)
    condition.signal()
  }

  /// Ends the thread once the jobs it has are done.
  func stop() {
    condition.lock()
    defer { condition.unlock() }
    isStopping = true
    condition.signal()
  }

  private func runJobs() {
    while let job = nextJob() {
      // A thread of its own has no pool to drain what a job autoreleases until it ends.
      autoreleasepool { job() }
    }
  }

  /// The next job, once there is one, or nil once the thread is stopping and has none left.
  private func nextJob() -> (() -> Void)? {
    condition.lock()
    defer { condition.unlock() }
    while jobs.isEmpty, !isStopping {
      condition.wait()
    }
    guard !jobs.isEmpty else {
      return nil
    }
    return jobs.removeFirst()
  }
}
