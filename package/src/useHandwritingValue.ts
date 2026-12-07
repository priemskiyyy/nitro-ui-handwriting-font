import { useEffect, useEffectEvent, useSyncExternalStore } from "react";

import type { ObservableValue } from "./ObservableValue";

/**
 * Reads a font maker's value and re-renders when it changes. `onChange`, if given, runs after each later change with
 * the new value, always the latest callback, for what isn't rendering: a haptic, a log, a measurement.
 *
 * @example
 * ```ts
 * const font = useHandwritingValue(maker.font);
 * const progress = useHandwritingValue(maker.progress, (next) => {
 *   if (next.status === "READY") haptics.success();
 * });
 * ```
 */
export const useHandwritingValue = <TValue>(
  value: ObservableValue<TValue>,
  onChange?: (value: TValue) => void
): TValue => {
  const handleChange = useEffectEvent(() => {
    if (typeof onChange !== "function") {
      return;
    }
    onChange(value.get());
  });

  const hasOnChange = typeof onChange === "function";

  // A listener of its own, so an error thrown by the callback never breaks React's reading of the value.
  useEffect(() => {
    if (!hasOnChange) {
      return;
    }
    return value.subscribe(() => {
      handleChange();
    });
  }, [value, hasOnChange]);

  return useSyncExternalStore(value.subscribe, value.get);
};
