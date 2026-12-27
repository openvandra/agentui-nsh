// Verifies AgentAppSidebar optional renderIcon + drawnIcon propagation and fallback when omitted.
import { AgentApp, AgentAppSidebar, type AppConversation, type AppSidebarProject } from "agentui/native";
import { mount, Storage, signal, View } from "nsh";
import { Window } from "nsh/desktop";

const projectsWithDrawn: AppSidebarProject[] = [
  {
    id: "p1",
    path: "~/code/acme-web",
    name: "acme-web",
    conversations: [
      {
        id: "c1",
        title: "Checkout flow",
        drawnIcon: true,
        children: [{ id: "c1-child", title: "Subtask check", drawnIcon: true }],
      },
      { id: "c2", title: "SMS alerts", drawnIcon: true },
      { id: "c3", title: "Legacy named", icon: "Folder01" },
    ],
  },
];

const looseWithDrawn: AppConversation[] = [{ id: "c4", title: "Quick scratch", drawnIcon: true }];

const projectsNoRenderer: AppSidebarProject[] = [
  {
    id: "p1",
    path: "~/code/acme-web",
    name: "acme-web",
    conversations: [
      { id: "c1", title: "Named robot", icon: "Robot01" },
      { id: "c2", title: "Drawn without renderer", drawnIcon: true },
    ],
  },
];

mount(() => {
  const mode = signal<string | null>(null);
  void Storage.getItem("mode").then((v) => mode.set(v || "with-renderer"));
  return (
    <Window id="sidebar-drawn-icons" title="Sidebar drawn icons">
      <View class="flex-1 min-h-0 bg-background">
        <If when={mode() === "with-renderer"}>
          <AgentApp
            sidebar={() => (
              <AgentAppSidebar
                layout="tree"
                defaultProjectsOpen
                projects={projectsWithDrawn}
                conversations={looseWithDrawn}
                renderIcon={(c) => (
                  <View testID={`drawn-icon:${c.id}`} class="size-4 rounded-sm bg-foreground" />
                )}
              />
            )}
          >
            <View class="flex-1" />
          </AgentApp>
        </If>
        <If when={mode() === "without-renderer"}>
          <AgentApp
            sidebar={() => (
              <AgentAppSidebar
                layout="tree"
                defaultProjectsOpen
                projects={projectsNoRenderer}
              />
            )}
          >
            <View class="flex-1" />
          </AgentApp>
        </If>
      </View>
    </Window>
  );
});
