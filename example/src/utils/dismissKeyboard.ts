import { Keyboard } from "nitro-ui-renderer";

/** Hides the keyboard, wherever it was opened from. */
export const dismissKeyboard = () => {
  Keyboard.dismiss().catch((error: unknown) => {
    console.error(error);
  });
};
