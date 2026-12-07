internal import QuartzCore

/// What `work` gives, and how many milliseconds it took.
func measure<Result>(_ work: () throws -> Result) rethrows -> (Result, milliseconds: Double) {
  let start = CACurrentMediaTime()
  let result = try work()
  return (result, (CACurrentMediaTime() - start) * 1_000)
}
