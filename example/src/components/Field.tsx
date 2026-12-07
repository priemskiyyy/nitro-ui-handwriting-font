import type React from "react";
import { useEffect, useRef } from "react";
import {
  TextInput,
  type TextInputRef,
  useKeyboardInset,
} from "nitro-ui-renderer";

import { usePalette } from "hooks/usePalette";

type FieldProps = {
  defaultValue: string;
  placeholder: string;
  /** How many lines tall it is: longer text scrolls inside it. */
  lineCount: number;
  onChange: (text: string) => void;
};

const VERTICAL_PADDING = 13;
const LINE_HEIGHT = 22;
/** How long the keyboard must be gone before a field still focused lets go. */
const KEYBOARD_GONE_MILLISECONDS = 300;

/** A text field whose Return key puts the keyboard away. */
const Field: React.FunctionComponent<FieldProps> = ({
  defaultValue,
  placeholder,
  lineCount,
  onChange,
}) => {
  const palette = usePalette();
  const input = useRef<TextInputRef | null>(null);
  const keyboardInset = useKeyboardInset();

  // Android's Back hides the keyboard but leaves the field focused, so it lets go once the keyboard has stayed gone.
  // Not at once: NitroUI's inset can read 0 for a frame as a keyboard starts to come up, which would blur the field
  // just focused, so the keyboard never appears. A keyboard coming back cancels the wait.
  useEffect(() => {
    if (keyboardInset > 0) {
      return undefined;
    }
    const wait = setTimeout(() => {
      if (input.current?.isFocused === true) {
        input.current.blur();
      }
    }, KEYBOARD_GONE_MILLISECONDS);
    return () => {
      clearTimeout(wait);
    };
  }, [keyboardInset]);

  return (
    <TextInput
      ref={input}
      // NitroUI 0.3 has no Return key handling, so on iOS a one-line field's Return does nothing. A multiline one types a
      // newline, which this catches.
      multiline
      defaultValue={defaultValue}
      placeholder={placeholder}
      onBeforeTextChange={(edit) => {
        if (!edit.proposedText.includes("\n")) {
          return edit.proposedText;
        }
        // The field isn't touched inside its own edit callback.
        queueMicrotask(() => {
          input.current?.blur();
        });
        return edit.proposedText.replaceAll("\n", "");
      }}
      onTextChanged={(change) => {
        onChange(change.text);
      }}
      layout={{
        flex: 1,
        // NitroUI 0.3 measures a multiline field taller than its text, so it can't grow with it.
        height: lineCount * LINE_HEIGHT + 2 * VERTICAL_PADDING,
        paddingHorizontal: 16,
        paddingVertical: VERTICAL_PADDING,
      }}
      style={{ background: palette.TRACK, cornerRadius: 16 }}
    />
  );
};

export default Field;
