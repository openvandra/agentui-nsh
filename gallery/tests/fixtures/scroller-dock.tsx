import { AgentAppColumn, AgentAppDock, Composer, ComposerEditor, ComposerToolbar } from "agentui/native";
import { MessageScroller, MessageScrollerButton, Text, type MessageScrollerHandle, type MessageScrollerState } from "agentui-nsh/ui";
import { mount, signal, View } from "nsh";
import { Window } from "nsh/desktop";

mount(() => {
  const rows = Array.from({ length: 32 }, (_, i) => ({
    id: String(i),
    text: i % 2 ? "Synthetic reply. ".repeat(8) : "Question " + i,
  }));
  const handle = signal<MessageScrollerHandle | undefined>(undefined);
  const state = signal<MessageScrollerState | null>(null);
  return (
    <Window id="main" title="Scroll to end">
      <View class="flex-1 min-h-0 bg-background">
        <View class="flex-row gap-2 px-3 py-2 items-center">
          <Text>{state()?.atEnd ? "at-end" : "scrolled-up"}</Text>
        </View>
        <View class="relative flex-1 min-h-0">
          <MessageScroller
            each={rows}
            keyExtractor={(item) => item.id}
            ref={handle.set}
            onPositionChange={state.set}
            autoScroll
            testID="transcript"
          >
            {(item) => <View class="p-4 min-h-20"><Text>{item().text}</Text></View>}
          </MessageScroller>
          <View class="absolute left-0 right-0 bottom-4 items-center" style={{ pointerEvents: "box-none" }}>
            <MessageScrollerButton
              scroller={handle()}
              state={state()}
              direction="end"
              labels={{ scrollToEnd: "Scroll to end" }}
            />
          </View>
        </View>
        <View testID="composer-dock">
          <AgentAppDock>
            <AgentAppColumn>
              <Composer value={[]} onValueChange={() => {}} status="running">
                <ComposerEditor placeholder="Message" />
                <ComposerToolbar />
              </Composer>
            </AgentAppColumn>
          </AgentAppDock>
        </View>
      </View>
    </Window>
  );
});
