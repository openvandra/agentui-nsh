import { platform, signal, View } from "nsh";
import {
  AgentApp,
  AgentAppHeader,
  AgentAppRail,
  AgentAppRailBrand,
  AgentAppRailFooter,
  AgentAppRailItem,
  AgentAppSidebar,
} from "agentui-nsh";
import { Button, Text } from "agentui-nsh/ui";
import type { Page } from "../page";

/** Switch the column in place, including while the sidebar is folded. */
export function RailLabels() {
  const labels = signal(true);
  const long = signal(false);
  const area = signal("Chat");
  const created = signal(0);
  return (
    <AgentApp
      railLabels={labels()}
      rail={
        <AgentAppRail label="Areas" header={<AgentAppRailBrand label="Acme">A</AgentAppRailBrand>}>
          <AgentAppRailItem
            icon="BubbleChat"
            label="Chat"
            href="/chat"
            current={area() === "Chat"}
            onClick={() => area.set("Chat")}
          />
          <AgentAppRailItem
            icon="Folder01"
            label={long() ? "Files in the shared project folders" : "Files"}
            href="/files"
            current={area() === "Files"}
            onClick={() => area.set("Files")}
          />
          <AgentAppRailItem icon="Search01" label="Search" onClick={() => area.set("Search")} />
          <AgentAppRailFooter>
            <If when={platform.idiom !== "phone"}>
              <AgentAppRailItem
                icon="Text"
                label="Show labels"
                pressed={labels()}
                onClick={() => labels.set(!labels())}
              />
            </If>
            <AgentAppRailItem
              icon="Settings01"
              label="Settings"
              current={area() === "Settings"}
              onClick={() => area.set("Settings")}
            />
          </AgentAppRailFooter>
        </AgentAppRail>
      }
      sidebar={
        <AgentAppSidebar
          header={<Text>Workspace</Text>}
          projects={[]}
          labels={{ newConversation: long() ? "New conversation in this workspace" : "New conversation" }}
          onNewConversation={() => created.set(created() + 1)}
        />
      }
    >
      <AgentAppHeader title={area()} />
      <View class="items-start gap-3 p-4">
        <Button variant="outline" onPress={() => long.set(!long())}>
          {long() ? "Use short names" : "Use long names"}
        </Button>
        <Text>{`Conversations created: ${created()}`}</Text>
      </View>
    </AgentApp>
  );
}

export const page: Page = {
  id: "rail-labels",
  title: "Agent App Rail Labels",
  group: "components",
  fill: true,
  render: RailLabels,
};
