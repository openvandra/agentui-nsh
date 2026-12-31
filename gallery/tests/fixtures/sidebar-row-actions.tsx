// Native window for row focus and pointer action layout.
import { mount, signal, View } from "nsh";
import { Window } from "nsh/desktop";
import { AgentAppConversationRow } from "agentui-nsh";
import { Button, DropdownMenuItem, SidebarProvider } from "agentui-nsh/ui";
import { SidebarRowActionsStory } from "../../pages/sidebar-row-actions";

mount(() => {
  const timed = signal(true);
  return (
    <Window id="main" defaultSize={{ width: 1000, height: 800 }}>
      <SidebarRowActionsStory />
      <SidebarProvider>
        <View class="w-80 p-4 gap-4">
          <AgentAppConversationRow
            conversation={{
              id: "review",
              title: "Review changes",
              status: "waiting",
              mark: { icon: "Laptop", label: "Local" },
              time: timed() ? "刚刚" : undefined,
            }}
            menu={() => <DropdownMenuItem>Rename</DropdownMenuItem>}
          />
          <Button testID="toggle-time" onPress={() => timed.set(!timed())}>
            Toggle time
          </Button>
        </View>
      </SidebarProvider>
    </Window>
  );
});
