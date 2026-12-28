import {
  AgentApp,
  AgentAppHeader,
  AgentAppSidebar,
  type AppSidebarProject,
  DropdownMenuItem,
  FoldProvider,
} from "agentui/native";
import { mount, platform, signal, Text, View } from "nsh";

const projects: AppSidebarProject[] = [
  {
    id: "acme-web",
    path: "~/code/acme-web",
    name: "acme-web",
    conversations: [
      {
        id: "long-zh",
        title: "项目构建流水线自动回归测试与端到端性能基线核对任务记录完整标题测试",
        drawnIcon: true,
      },
      {
        id: "parent-row",
        title: "Acme Workspace",
        icon: "Robot01",
        children: [
          {
            id: "child-running",
            title: "Running worker verification",
            icon: "Robot01",
            status: "running",
          },
          {
            id: "child-waiting",
            title: "Needs approval check",
            icon: "Robot01",
            status: "waiting",
          },
          {
            id: "child-failed",
            title: "Failed build step",
            icon: "Robot01",
            status: "error",
          },
          {
            id: "child-unread",
            title: "Unread response",
            icon: "Robot01",
            status: "unread",
          },
          {
            id: "child-done-1",
            title: "Research task alpha",
            icon: "Robot01",
          },
          {
            id: "child-done-2",
            title: "Research task beta",
            icon: "Robot01",
          },
        ],
      },
    ],
  },
];

mount(() => {
  const savedFolds = signal("{}");
  const lastAction = signal("no-action");
  let siblingIconRenders = 0;
  const siblingRendersText = signal("0");
  return (
    <FoldProvider
      onValueChange={({ value }) => {
        savedFolds.set(JSON.stringify(value));
      }}
    >
      <AgentApp
        idiom={platform.idiom}
        defaultSidebarWidth={320}
        minMainWidthBesideSidebar={432}
        minTouchMainWidth={368}
        sidebar={() => (
          <AgentAppSidebar
            layout="tree"
            defaultProjectsOpen
            shown={Number.POSITIVE_INFINITY}
            compactChildren
            labels={{ moreConversations: "{n} more conversations" }}
            onSelect={({ target }) => lastAction.set(target.conversation ?? "")}
            searchable
            addable
            newConversations
            projects={projects}
            renderIcon={({ id }) => {
              if (id === "long-zh") {
                siblingIconRenders++;
                siblingRendersText.set(String(siblingIconRenders));
              }
              return <View testID={`opt-icon:${id}`} class="size-4" />;
            }}
            projectMenu={() => (
              <DropdownMenuItem onPress={() => lastAction.set("project-menu-clicked")}>
                Open project
              </DropdownMenuItem>
            )}
            conversationMenu={() => (
              <>
                <DropdownMenuItem onPress={() => lastAction.set("rename-clicked")}>
                  Rename
                </DropdownMenuItem>
                <DropdownMenuItem onPress={() => lastAction.set("archive-clicked")}>
                  Archive
                </DropdownMenuItem>
              </>
            )}
          />
        )}
      >
        <AgentAppHeader title="Acme Workspace" />
        <View class="flex-1 bg-background p-4 gap-2">
          <Text testID="saved-folds">{savedFolds()}</Text>
          <Text testID="last-action">{lastAction()}</Text>
          <Text testID="sibling-renders">{`renders:${siblingRendersText()}`}</Text>
        </View>
      </AgentApp>
    </FoldProvider>
  );
});
