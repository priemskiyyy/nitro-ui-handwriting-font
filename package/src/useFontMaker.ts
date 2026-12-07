import { useState } from "react";

import { createFontMaker, type FontMaker } from "./createFontMaker";

export type UseFontMakerOptions = {
  /** The family name to start with. Later changes are ignored: the name is `maker.family`, which a field sets. */
  initialFamily?: string;
};

/**
 * A font maker for the component's life. Nothing re-renders until a component reads one of its values.
 *
 * @example
 * ```tsx
 * const maker = useFontMaker({ initialFamily: "My Handwriting" });
 * const progress = useHandwritingValue(maker.progress);
 * const font = useHandwritingValue(maker.font);
 *
 * <Button title="Scan" onPress={() => maker.choosePhoto("CAMERA")} />
 * <Text font={font?.asset} fontSize={44}>Hello</Text>
 * <TextInput defaultValue="My Handwriting" onTextChanged={({ text }) => maker.family.set(text)} />
 * <Button title="Export" onPress={() => maker.exportFont()} />
 * ```
 */
export const useFontMaker = ({
  initialFamily,
}: UseFontMakerOptions = {}): FontMaker => {
  const [maker] = useState(() => createFontMaker({ family: initialFamily }));
  return maker;
};
