import { MessageScrollerButton } from "agentui/native";
import { mount, signal, Text, View } from "nsh";
import { Window } from "nsh/desktop";

mount(() => {
  const pressed = signal(0);
  // Matches the 0.1.42 MessageScrollerState shape without intent, following, or item.
  const legacyState = {
    position: { id: "m-2", offset: 12 },
    atEnd: false,
    atStart: false,
    distance: 120,
    scrollOffset: 40,
    contentHeight: 800,
    viewportHeight: 400,
    underfilled: false,
  };
  return (
    <Window id="main" title="Legacy state">
      <View class="flex-1 bg-background p-4 gap-2">
        <MessageScrollerButton
          state={legacyState}
          onPress={() => pressed.set(pressed() + 1)}
        />
        <Text>{`pressed:${pressed()}`}</Text>
      </View>
    </Window>
  );
});
