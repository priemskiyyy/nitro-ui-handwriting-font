/**
 * A value to read now and be told about later, as `useSyncExternalStore` takes it: `get` returns the same object
 * until the value changes, and `subscribe` calls back after each change, never right away.
 */
export type ObservableValue<TValue> = {
  get: () => TValue;
  subscribe: (listener: () => void) => () => void;
};
