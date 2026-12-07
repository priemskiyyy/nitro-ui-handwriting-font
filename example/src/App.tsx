import type React from "react";
import { useState } from "react";
import {
  ScrollView,
  ScrollViewContent,
  useKeyboardInset,
  useSafeAreaInsets,
  View,
} from "nitro-ui-renderer";
import { createValue, useFontMaker } from "nitro-ui-handwriting-font";

import Composer from "components/Composer";
import Header from "components/Header";
import HeroCard from "components/HeroCard";
import SpecimenGrid from "components/SpecimenGrid";
import { usePalette } from "hooks/usePalette";

const SAMPLE = "The quick brown fox jumps over the lazy dog";

const App: React.FunctionComponent = () => {
  const palette = usePalette();
  const insets = useSafeAreaInsets();
  const keyboardInset = useKeyboardInset();
  const maker = useFontMaker({ initialFamily: "My Handwriting" });
  // Typed into the composer and read by the sample alone, so typing re-renders nothing else.
  const [sample] = useState(() => createValue(SAMPLE));

  return (
    <View
      layout={{
        flex: 1,
        paddingTop: insets.top,
        // NitroUI's keyboard inset is measured from the safe area's bottom edge, not the screen's.
        paddingBottom: insets.bottom + keyboardInset,
      }}
      style={{ background: palette.DESK }}
    >
      <ScrollView layout={{ flex: 1 }}>
        <ScrollViewContent
          layout={{
            paddingHorizontal: 20,
            paddingTop: 16,
            paddingBottom: 28,
            gap: 28,
          }}
        >
          <Header maker={maker} />
          <HeroCard maker={maker} sample={sample} />
          <SpecimenGrid maker={maker} />
        </ScrollViewContent>
      </ScrollView>
      <Composer maker={maker} sample={sample} />
    </View>
  );
};

export default App;
