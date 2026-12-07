import type React from "react";
import { Text, View } from "nitro-ui-renderer";

import { usePalette } from "hooks/usePalette";
import { useTapGesture } from "hooks/useTapGesture";
import type { ButtonKind } from "types/ButtonKind";

type ButtonProps = {
  label: string;
  kind: ButtonKind;
  onPress: () => void;
  /** How much of a row's spare width it takes, as a flex grow factor. */
  flex?: number;
};

const Button: React.FunctionComponent<ButtonProps> = ({
  label,
  kind,
  onPress,
  flex,
}) => {
  const palette = usePalette();
  const tap = useTapGesture(onPress);
  const isPrimary = kind === "PRIMARY";

  return (
    <View
      layout={{
        flexGrow: flex,
        height: 50,
        paddingHorizontal: 20,
        alignItems: "center",
        justifyContent: "center",
      }}
      style={{
        background: isPrimary ? palette.PEN : palette.TRACK,
        cornerRadius: 25,
      }}
      gestureRecognizers={tap}
    >
      <Text
        fontSize={16}
        fontWeight="semibold"
        numberOfLines={1}
        color={isPrimary ? palette.ON_PEN : palette.INK}
      >
        {label}
      </Text>
    </View>
  );
};

export default Button;
