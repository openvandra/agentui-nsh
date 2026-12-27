import { Markdown } from "agentui-nsh";
import { MessageScroller, Text } from "agentui-nsh/ui";
import { cleanup, mount, signal, Storage, View } from "nsh";
import { Window } from "nsh/desktop";

mount(() => {
  const rows = Array.from({ length: 1002 }, (_, i) => i);
  const body = signal("```ts\n" + "console.log(42);\n".repeat(2000) + "```\n");
  let following: boolean | undefined;
  let tick = 0;
  const timer = setInterval(() => {
    body.set(body() + "\nLine " + ++tick + "\n");
    if (tick % 50 === 0) void Storage.setItem("ticks", String(tick));
    if (tick === 300) clearInterval(timer);
  }, 16);
  cleanup(() => clearInterval(timer));
  return (
    <Window id="main" title="Stream">
      <MessageScroller
        each={rows}
        keyExtractor={(i) => String(i)}
        testID="transcript"
        autoScroll
        onPositionChange={({ atEnd }) => {
          if (following === atEnd) return;
          following = atEnd;
          void Storage.setItem("following", String(atEnd));
        }}
      >
        {(row) => (
          <View class="p-4">
            <If when={row() === 1001} else={<Text>{"Message " + row()}</Text>}>
              <Markdown streaming>{body()}</Markdown>
            </If>
          </View>
        )}
      </MessageScroller>
    </Window>
  );
});
