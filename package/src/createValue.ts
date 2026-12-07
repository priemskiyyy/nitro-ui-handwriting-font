import type { MutableValue } from "./MutableValue";

/**
 * A mutable value starting at `initial`. A listener that throws doesn't keep the others from hearing of the change:
 * its error is thrown again in a microtask, where the app's error handler sees it.
 */
export const createValue = <TValue>(initial: TValue): MutableValue<TValue> => {
  let current = initial;
  const listeners = new Set<() => void>();

  return {
    get: () => current,
    set: (value) => {
      if (Object.is(value, current)) {
        return;
      }
      current = value;
      for (const listener of [...listeners]) {
        try {
          listener();
        } catch (error) {
          queueMicrotask(() => {
            throw error;
          });
        }
      }
    },
    subscribe: (listener) => {
      // Each subscription is its own, so the same function subscribed twice is unsubscribed once per call.
      const subscription = () => {
        listener();
      };
      listeners.add(subscription);
      return () => {
        listeners.delete(subscription);
      };
    },
  };
};
