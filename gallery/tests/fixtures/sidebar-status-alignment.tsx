import {
  AgentApp,
  AgentAppHeader,
  AgentAppSidebar,
  type AppConversation,
  type AppSidebarProject,
  Button,
  DropdownMenuItem,
  FoldProvider,
} from "agentui/native";
import { mount, platform, signal, View } from "nsh";

function makeProjects(toggleStatus: "running" | undefined, longTime: boolean): AppSidebarProject[] {
  // Covers all sidebar row combinations:
  // - folded parent (idle) with a waiting subconversation -> rollup in the status column
  // - folded parent with own running status + deep waiting subconversation -> own status wins
  // - folded parent with viewed child error (localStatus) -> no rollup on parent, error stays on child when expanded
  // - running long title, selected idle row, plain idle row, unread row, 3-level nested rows, toggleable row
  const hiddenChildren: AppConversation[] = Array.from({ length: 10 }, (_, i) => ({
    id: `hidden-${i}`,
    title: `Archive task ${i + 1}`,
    icon: "Robot01",
    stoppedMs: 1,
    ...(i === 0
      ? {
          children: [
            {
              id: "hidden-deep-wait",
              title: "Deep approval check",
              icon: "Robot01",
              status: "waiting" as const,
            },
          ],
        }
      : {}),
  }));
  const bothChildren: AppConversation[] = [
    {
      id: "both-a",
      title: "Older worker alpha",
      icon: "Robot01",
      stoppedMs: 1,
      children: [
        {
          id: "both-deep-wait",
          title: "Pending approval",
          icon: "Robot01",
          status: "waiting",
        },
      ],
    },
    {
      id: "both-b",
      title: "Older worker beta",
      icon: "Robot01",
      stoppedMs: 1,
    },
  ];
  const quietErrorChildren: AppConversation[] = [
    {
      id: "seen-error-child",
      title: "Viewed failed task",
      icon: "Robot01",
      status: "error",
      localStatus: true,
      stoppedMs: 1,
    },
    {
      id: "quiet-idle-child",
      title: "Archived sibling task",
      icon: "Robot01",
      stoppedMs: 1,
    },
  ];
  return [
    {
      id: "acme-app",
      path: "~/code/acme-app",
      name: "acme-app",
      conversations: [
        {
          id: "folded-parent",
          title: "Release checklist and autumn rollout",
          icon: "Robot01",
          children: hiddenChildren,
        },
        {
          id: "folded-own-status",
          title: "Coordinator running with waiting child",
          icon: "Robot01",
          status: "running",
          children: bothChildren,
        },
        {
          id: "folded-quiet-error",
          title: "Parent with viewed child failure",
          icon: "Robot01",
          children: quietErrorChildren,
        },
        {
          id: "running-long",
          title: "Merge pipeline artifacts, asset manifest, and deploy verification",
          icon: "Robot01",
          status: "running",
        },
        {
          id: "selected-idle",
          title: "Service configuration officer",
          icon: "Robot01",
        },
        {
          id: "plain-idle",
          title: "Standby host check",
          icon: "Robot01",
        },
        {
          id: "unread-row",
          title: "Staging preview",
          icon: "Robot01",
          status: "unread",
        },
        {
          id: "nested-parent",
          title: "Nested rollout branch",
          icon: "Robot01",
          status: "error",
          children: [
            {
              id: "nested-child",
              title: "Verify worker health across regions",
              icon: "Robot01",
              status: "running",
              children: [
                {
                  id: "nested-grandchild",
                  title: "Inspect cache warmup latency",
                  icon: "Robot01",
                  status: "waiting",
                },
                {
                  id: "nested-grandchild-idle",
                  title: "Review startup log output",
                  icon: "Robot01",
                },
              ],
            },
          ],
        },
        {
          id: "folded-timed",
          title: "Folded parent with wide timestamp",
          icon: "Robot01",
          time: longTime ? "Wednesday, September 30 at 18:30" : "12/28 18:30",
          status: "waiting",
          children: [
            { id: "timed-child-1", title: "Older step one", icon: "Robot01", stoppedMs: 1 },
            { id: "timed-child-2", title: "Older step two", icon: "Robot01", stoppedMs: 1 },
          ],
        },
        {
          id: "marked-row",
          title: "Row with location mark",
          icon: "Robot01",
          mark: { icon: "Laptop", label: "Runs on this computer" },
          status: "running",
        },
        {
          id: "toggle-row",
          title: "Long conversation title that must not jump when status changes",
          icon: "Robot01",
          status: toggleStatus,
        },
      ],
    },
  ];
}

mount(() => {
  const currentId = signal("selected-idle");
  const toggleStatus = signal<"running" | undefined>(undefined);
  const longTime = signal(false);
  return (
    <FoldProvider>
      <AgentApp
        idiom={platform.idiom}
        defaultSidebarWidth={320}
        minMainWidthBesideSidebar={432}
        minTouchMainWidth={368}
        sidebar={() => (
          <AgentAppSidebar
            layout="tree"
            compactChildren
            defaultProjectsOpen
            shown={Number.POSITIVE_INFINITY}
            searchable
            addable
            newConversations
            current={{ conversation: currentId() }}
            projects={makeProjects(toggleStatus(), longTime())}
            labels={{ moreConversations: "{n} more conversations" }}
            onSelect={({ target }) => {
              if (target.conversation) currentId.set(target.conversation);
            }}
            conversationMenu={() => (
              <>
                <DropdownMenuItem onPress={() => {}}>Rename</DropdownMenuItem>
                <DropdownMenuItem onPress={() => {}}>Archive</DropdownMenuItem>
              </>
            )}
          />
        )}
      >
        <AgentAppHeader title="Status alignment" />
        <View class="flex-1 bg-background p-4 gap-3">
          <Button
            testID="toggle-status"
            onPress={() => toggleStatus.set(toggleStatus() ? undefined : "running")}
          >
            Toggle status
          </Button>
          <Button testID="select-folded" onPress={() => currentId.set("folded-parent")}>
            Select folded parent
          </Button>
          <Button testID="outside-target" onPress={() => {}}>
            Outside
          </Button>
          <Button testID="toggle-time" onPress={() => longTime.set(!longTime())}>
            Toggle timestamp format
          </Button>
        </View>
      </AgentApp>
    </FoldProvider>
  );
});
