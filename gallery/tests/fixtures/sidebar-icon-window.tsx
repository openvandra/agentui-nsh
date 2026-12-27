import { AgentApp, AgentAppSidebar, type AppSidebarProject, Button, Text } from "agentui/native";
import { mount, signal, View } from "nsh";
import { Window } from "nsh/desktop";

const projects: AppSidebarProject[] = ["a", "b"].flatMap((group) =>
  Array.from({ length: 20 }, (_, p) => ({
    id: group + p,
    path: "~/code/" + group + p,
    conversations: Array.from({ length: p < 10 ? 93 : 92 }, (_, i) => ({
      id: group + "-" + (i * 20 + p),
      title: "Conversation " + (i * 20 + p),
      drawnIcon: true,
    })),
  })),
);

mount(() => {
  let renders = 0;
  const total = signal(0);
  return (
    <Window id="main" title="Icon window">
      <AgentApp
        sidebar={() => (
          <AgentAppSidebar
            layout="tree"
            defaultProjectsOpen
            shown={Number.POSITIVE_INFINITY}
            searchable
            addable
            newConversations
            projects={projects}
            renderIcon={() => {
              renders++;
              return <View class="size-4 rounded-sm bg-foreground" />;
            }}
          />
        )}
      >
        <Button testID="read-renders" onPress={() => total.set(renders)}>Read renders</Button>
        <Text>{"iconRenders:" + total()}</Text>
      </AgentApp>
    </Window>
  );
});
