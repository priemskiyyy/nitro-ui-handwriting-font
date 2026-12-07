import { HandwritingFont } from "nitro-ui-handwriting-font";

/** Opens the share sheet with the template's PDF, to print it, or send it to a computer to print. */
export const printTemplate = () => {
  HandwritingFont.writeTemplate()
    .then((path) => HandwritingFont.share(path))
    .catch((error: unknown) => {
      console.error(error);
    });
};
