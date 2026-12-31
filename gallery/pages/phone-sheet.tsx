// Gallery states for the phone-sheet pattern; sample data only.
import { signal, View } from "nsh";
import { Button, DrawerHeader, PhoneSheet, Text } from "agentui-nsh/ui";
import { type Page, Row } from "../page";
function Demo() {
  const opened = signal(false);
  const edge = signal<"bottom" | "top" | "left" | "right">("bottom");
  return (
    <View class="gap-6">
      <Row>
        {(["bottom", "top", "left", "right"] as const)
          .filter((s) => s === "bottom")
          .map((side) => (
            <Button
              testID={`open:${side}`}
              variant="outline"
              onPress={() => {
                edge.set(side);
                opened.set(true);
              }}
            >
              {side}
            </Button>
          ))}
      </Row>
      <PhoneSheet
        open={opened()}
        onOpenChange={(e) => opened.set(e.open)}
        title="Details"
        detents={["medium", "large"]}
      >
        <DrawerHeader>
          <Text size="md" weight="semibold">
            Details
          </Text>
        </DrawerHeader>
        <View class="gap-2 px-4 pb-4">
          <Text tone="muted">Review the sample workspace.</Text>
          <Button testID="close" onPress={() => opened.set(false)}>
            Done
          </Button>
        </View>
      </PhoneSheet>
    </View>
  );
}
export const page: Page = { id: "phone-sheet", title: "Phone sheet", group: "ui", render: () => <Demo /> };
