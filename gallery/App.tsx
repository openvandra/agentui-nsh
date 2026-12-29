// The gallery: every component in every state, light and dark.
// Pages are listed in pages/index.ts (scripts/index.ts writes it).
// Phones show the list and page one at a time; other devices show them side by side.
import {
  colorScheme,
  computed,
  effect,
  keymap,
  mount,
  platform,
  safeArea,
  Scroll,
  type ScrollRef,
  setColorScheme,
  signal,
  View,
} from "nsh";
import { Window } from "nsh/desktop";
import type { InputGroupInputRef } from "agentui/native";
import {
  Button,
  Icon,
  IconButton,
  InputGroup,
  InputGroupAddon,
  InputGroupButton,
  InputGroupInput,
  Kbd,
  Text,
} from "agentui-nsh/ui";
import { pages } from "./pages";

const phone = platform.idiom === "phone";
const current = signal(pages[0]?.id ?? "");
const query = signal("");
/** On a phone: the list is showing (true) or a page (false). */
const listing = signal(true);

function searchKey(value: string) {
  return value.toLowerCase().replace(/[\s_-]+/g, "");
}

function openPage(id: string) {
  current.set(id);
  listing.set(false);
}

function Nav() {
  let input: InputGroupInputRef;
  let list: ScrollRef;
  const focused = signal(false);
  const term = computed(() => searchKey(query()));
  const groups = (["ui", "components"] as const).map((name) => {
    const items = pages.filter((page) => page.group === name);
    const matches = computed(() => {
      const key = term();
      if (!key) return items;
      return items.filter((page) => searchKey(page.title).includes(key) || searchKey(page.id).includes(key));
    });
    return { name, matches };
  });
  function search(value: string) {
    query.set(value);
    list.scrollTo({ y: 0, animated: false });
  }
  function clearSearch() {
    search("");
    input.focus();
  }
  function submit() {
    const key = term();
    if (!key) return;
    const results = groups.flatMap((group) => group.matches());
    const page = results.find((p) => searchKey(p.title) === key || searchKey(p.id) === key) ?? results[0];
    if (page) openPage(page.id);
  }
  if (!phone) keymap.bind("mod+p", clearSearch);
  effect(() => {
    if (focused() && query()) return keymap.bind("escape", clearSearch, { when: "always", forFocus: true });
  });
  return (
    <View class={phone ? "flex-1 bg-background" : "w-56 border-r border-border bg-sidebar"}>
      <View class="p-3">
        <InputGroup size={phone ? "lg" : "default"}>
          <InputGroupAddon>
            <Icon name="Search01" />
          </InputGroupAddon>
          <InputGroupInput
            ref={(ref) => (input = ref)}
            testID="gallery:search"
            accessibilityLabel="Search components"
            placeholder="Find component"
            autoCapitalize="none"
            autoCorrect="off"
            enterKeyHint="search"
            value={query()}
            onFocus={() => focused.set(true)}
            onBlur={() => focused.set(false)}
            onValueChange={(event) => search(event.value)}
            onSubmit={submit}
          />
          <InputGroupAddon align="inline-end">
            <If when={query()} else={!phone && <Kbd>{keymap.label("mod+p")}</Kbd>}>
              <InputGroupButton
                size={phone ? "icon-sm" : "icon-xs"}
                hitSlop={phone ? 6 : 0}
                accessibilityLabel="Clear search"
                onPress={clearSearch}
              >
                <Icon name="Cancel01" />
              </InputGroupButton>
            </If>
          </InputGroupAddon>
        </InputGroup>
      </View>
      <Scroll ref={(ref) => (list = ref)} testID="gallery:pages" class="flex-1">
        <View class="gap-1 px-3 pb-3">
          {groups.map(({ name, matches }) => (
            <If when={matches().length > 0}>
              <View class="gap-1 pb-3">
                <Text size="xs" tone="subtle" weight="medium" class="px-2 py-1">
                  {name}
                </Text>
                <Each of={matches()} key={(page) => page.id}>
                  {(page) => (
                    <Button
                      testID={`page:${page().id}`}
                      variant={!phone && current() === page().id ? "secondary" : "ghost"}
                      size={phone ? "lg" : "sm"}
                      class="justify-start"
                      onPress={() => openPage(page().id)}
                    >
                      {page().title}
                    </Button>
                  )}
                </Each>
              </View>
            </If>
          ))}
          <If when={groups.every((group) => !group.matches().length)}>
            <Text size="sm" tone="muted" class="px-2 py-1" accessibilityLiveRegion="polite">
              No components found
            </Text>
          </If>
        </View>
      </Scroll>
    </View>
  );
}

function Appearance() {
  return (
    <Button
      testID="appearance"
      variant="outline"
      size="sm"
      accessibilityHint="Switches between light and dark"
      onPress={() => setColorScheme(colorScheme() === "dark" ? "light" : "dark")}
    >
      <Icon name={colorScheme() === "dark" ? "Moon02" : "Sun03"} />
      {colorScheme() === "dark" ? "Dark" : "Light"}
    </Button>
  );
}

function Header(props: { title: string; back?: boolean }) {
  return (
    <View class={`h-12 flex-row items-center justify-between gap-2 border-b border-border ${phone ? "px-3" : "px-6"}`}>
      <View class="flex-1 min-w-0 flex-row items-center gap-1">
        <If when={props.back}>
          <IconButton testID="gallery:back" icon="ArrowLeft01" label="All pages" onPress={() => listing.set(true)} />
        </If>
        <Text size="md" weight="semibold" class="line-clamp-1">
          {props.title}
        </Text>
      </View>
      <Appearance />
    </View>
  );
}

function Content() {
  const pad = phone ? "p-4" : "p-6";
  return (
    <View class="flex-1 min-w-0">
      <Header title={pages.find((p) => p.id === current())?.title ?? ""} back={phone} />
      <Each of={[current()]}>
        {(id) => (
          <If
            when={pages.find((p) => p.id === id())?.fill}
            else={
              <Scroll class="flex-1">
                <View class={`gap-6 ${pad}`}>{pages.find((p) => p.id === id())?.render()}</View>
              </Scroll>
            }
          >
            <View class={`flex-1 min-h-0 ${pad}`}>{pages.find((p) => p.id === id())?.render()}</View>
          </If>
        )}
      </Each>
    </View>
  );
}

function Phone() {
  return (
    <View class="flex-1 bg-background" style={{ paddingTop: safeArea().top, paddingBottom: safeArea().bottom }}>
      <If when={listing()} else={<Content />}>
        <Header title="agentui-nsh" />
        <Nav />
      </If>
    </View>
  );
}

mount(() => (
  <Window id="main" title="agentui-nsh gallery" defaultSize={{ width: 1100, height: 800 }}>
    <If
      when={phone}
      else={
        <View class="flex-1 flex-row bg-background">
          <Nav />
          <Content />
        </View>
      }
    >
      <Phone />
    </If>
  </Window>
));
