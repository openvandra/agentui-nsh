import { AgentAppPage, Field, FieldLabel, Input } from "agentui/native";
import { mount, signal, View } from "nsh";
import { Window } from "nsh/desktop";

mount(() => {
  const link = signal("");
  return (
    <Window id="main" title="Field colors">
      <View class="flex-1 min-h-0 bg-background text-foreground">
        <AgentAppPage title="Shared conversations">
          <Field>
            <FieldLabel text="Share link" />
            <Input testID="anonymous-link" value={link()} onValueChange={(event) => link.set(event.value)} />
          </Field>
        </AgentAppPage>
      </View>
    </Window>
  );
});
