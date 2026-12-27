import { AgentTurn, type AgentTurnPart } from "agentui/native";
import { mount, Scroll, Storage, setColorScheme, View } from "nsh";
import { Window } from "nsh/desktop";

Promise.all([Storage.getItem("mode"), Storage.getItem("scheme")]).then(([mode, scheme]) => {
  const count = mode === "short" ? 32 : mode === "diff" ? 6000 : 600;
  const path = "src/trails.ts";
  const lines = Array.from({ length: count }, (_, i) => "const mile" + (i + 1) + " = " + (i + 1) + ";");
  const add = mode === "add";
  const remove = mode === "remove";
  const diff = [
    "--- " + (add ? "/dev/null" : "a/" + path),
    "+++ " + (remove ? "/dev/null" : "b/" + path),
    add ? "@@ -0,0 +1,600 @@" : remove ? "@@ -1,600 +0,0 @@" : "@@ -21," + count + " +21," + count + " @@ route",
    ...lines.map((line, i) => (add ? "+" : remove ? "-" : i === 1 ? "-" : i === 2 ? "+" : " ") + line),
  ].join("\n") + (add || remove ? "\n" : "");
  const parts: AgentTurnPart[] = [{ type: "tool", id: "review", status: "done", kind: add ? "write" : "edit", path, diff }];
  mount(() => {
    setColorScheme(scheme === "light" ? "light" : "dark");
    return (
      <Window id="main" title="Review">
        <Scroll class="flex-1 bg-background text-foreground" testID="document">
          <View class="p-4 gap-3">
            <AgentTurn id="example" status="done" parts={parts} />
          </View>
        </Scroll>
      </Window>
    );
  });
});
