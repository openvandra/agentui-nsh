# Changelog

## 0.1.44

- Share native controls with shadcn-nsh 0.1.44 and preserve the default AgentUI exports.
- Keep the reader’s place when messages arrive and restore the scroll-to-end button when the list mounts late.
- Add navigation rail labels, improve code block performance and show a dash for mixed checkboxes.
- Add Gallery search and correct the shared border in vertical button groups.
- Support Option+Enter for newlines, Command+Shift+Enter for follow-up mode and Tab for queueing.

## 0.1.43

- Added `A2uiSurface` (`agentui::components::a2ui_surface`) to render bounded,
  untrusted A2UI v1.0 form streams (`Text`, `Row`, `Column`, `Card`, `Divider`,
  `Button`, `CheckBox`, `ChoicePicker`, `TextField`) and read-only
  `urn:agentui:data:1` tables and charts, with local edit state, validation,
  batch recovery, action origin badges, and gallery coverage (see
  [docs/a2ui.md](docs/a2ui.md)).
- Added `ActivityDivider` (`agentui::activity_divider::ActivityDivider`) to
  display an inline running or paused activity divider with a shimmer band and
  elapsed timer.
- Made `AgentRequest` cards scroll internally (falling back to whole-card
  scrolling on short viewports) with a pinned `footer` slot, allowed
  `AgentAppDock` and `ComposerTakeover` to shrink within the viewport, and
  paused nested `Questionnaire` keyboard shortcuts while the card is folded or
  hidden.
- Pinned `AgentAppSidebar` and `AgentAppConversationRow` status marks to a
  fixed trailing 16pt column that crossfades in place with the desktop More
  button and shows the status text as the More button tooltip without shifting
  titles or timestamps.
- Added `compactChildren` (`compact_children`), `stoppedMs`, `keepVisible`,
  `localStatus`, `moreConversations`, and `subconversationStatus` to
  `AgentAppSidebar` to show active, current, and recent child conversations
  inline, roll up collapsed subconversation statuses separately from a row's
  own status, and defer row reordering during pointer, touch, or scroll
  interaction while keeping `collapse_completed_children` and `completed`.
- Added `parse_tagged_markdown` (`MarkdownTag`) and `MarkdownLinkNode.literal`
  so callers can attach exact plain-text inline tags and link labels over raw
  Markdown while preserving code blocks, escapes, and image alt text.
- Improved `MessageScroller` reading-position stability and part tracking by
  adding `followOnDisjoint`, `MessageScrollerNear.initiallyNear`,
  `AgentTurn.scroller`, `MessageScrollerMethods::follow_end` and
  `restore_item`, and `intent`, `item`, and `following` on
  `MessageScrollerState`.
- Updated `ComposerQueue` to show image thumbnails first on desktop and phone
  shelves, render image thumbnails in the queue manager, filter by sender as
  well as body text, and include sender context in move/remove announcements.
- Added global text-input focus tracking so `ComposerTakeover` and
  `Questionnaire` no longer steal focus while another text field is active.
- Allowed `ComposerTools` to combine `keep` with `measure` so pinned toolbar
  tools fit the remaining width while nested tools fold, and truncated long
  option values in desktop composer menus.
- Kept the model name whole in a pinned toolbar until everything else has
  folded, and let a select opened from the folded `Options` panel stay open,
  anchored to the visible button.
- Applied consistent pointer, default, and not-allowed cursors across
  interactive buttons, menu items, choices, pickers, links, and actionable
  labels.
- Fixed `RadioGroup` indicator centering, `Label` line-box height for
  descenders, and desktop `MessageMention` hit testing inside selectable prose.
- Extended edge-to-edge safe-area handling, bottom menu sheet padding,
  single-line composer tap targets, and custom model placeholder contrast to
  Android phones, tablets, and foldables.
- **Breaking for Rust apps** that match every `MessageScrollerEvent` or
  construct exhaustive struct literals without `..Default::default()`:
  - `MessageScrollerEvent` adds `ReaderInput(f64, bool)`.
  - `MessageScrollerState` adds `intent`, `item`, and `following`, and
    `MessageScrollerPosition` adds `intent`.
  - `AppConversation` adds `stopped_ms`, `keep_visible`, and `local_status`,
    and `AgentAppSidebarLabels` adds `more_conversations` and
    `subconversation_status`.
  - `MarkdownLinkNode` adds `literal`, `sidebar_rows::Input` adds `compact`,
    and `sidebar_rows::Line` adds `folded_status`, `more`, and `stem`.
  Add a `_` arm or populate the new fields (or use `..Default::default()`).
  TSX apps and Rust apps that use builders need no change.

## 0.1.42

- AgentApp lays itself out for a foldable iPhone. Open, the sidebar and the
  main area are each on a half of the inner screen, with nothing on the fold,
  and both keep clear of what the system has at the sides. Folded, it is a
  phone's layout. Nothing is mounted again as the phone opens,
  bends, turns or closes, so drafts, scroll positions and open menus stay.
  Other iPhones, Android phones, iPads and desktops are not affected.
- On an iPhone the app, its drawers, sheets, dialogs, pages, menus and toasts
  keep clear of what the system has at the left and right: the column of a
  foldable's screens, folded too, and the camera and round corners of an
  iPhone on its side. Drawers, menus and pages that cover the screen still
  colour it to the edge. An upright iPhone, Android phones, iPads and desktops
  are as before.
- AgentApp lays itself out beside a bar the host has at the screen's end, as
  agentui's does (`shellBar`, `minMainWidthBesideSidebar`; port-only,
  `shellBottom`): the iPhone Duo's column of buttons. Folded, the sidebar fills
  the page and comes from the end, the header has no button for it, and a page
  with no title has no row for one. Open, the phone has the titlebar, the
  sidebar at a width of its own and the main area as a card, not a half each.
  The page goes on to the screen's foot, where the composer ends with the bar.
  `sheetOpen`, `onSheetOpenChange` and `onSidebarSheetChange` (port-only) let
  the bar's button open and close the sidebar, a sheet or beside the main area
  as `onSidebarSheetChange` says, and AgentAppHeader's `sidebarButton`
  (port-only) keeps a button in the header on a page whose sidebar the bar's
  does not open. Without `shellBar` nothing changes.
- On touch screens, holding a sidebar row, its button, or its title opens one
  menu with the row's full title at the top, and the per-row More button is
  hidden so long titles have room. Desktop rows retain both the More button and
  secondary-click menu entry points; tapping a row and toggling a group remain
  separate actions.
- Conversation search brings matches inside long folded Markdown code blocks
  (including open fences at the end of a streaming reply) into view and
  highlights them even when the enclosing virtualized `MessageScroller` row has
  not yet been mounted.
- **Breaking for Rust apps** that match every `AgentAppEvent` or construct
  complete struct literals for `Layout`, `LayoutInput`, `AppConversation`,
  `AgentAppSidebarLabels`, or `MessageScrollerState`:
  - `AgentAppEvent` adds `SheetOpenChange` and `SidebarSheetChange`.
  - `Layout` adds `sides`, `shell_bar`, and `shell_bottom`, and `LayoutInput`
    adds `min_main_beside`.
  - `AppConversation` adds `completed`, `AgentAppSidebarLabels` adds
    `completed_children`, and `MessageScrollerState` adds `viewport_height` and
    `underfilled`.
  Add a `_` arm or populate the new fields (or use `..Default::default()`). TSX
  apps and Rust apps that use `agent_app()` need no change.
- A press beside a dialog that fills the screen, on what shows at its sides,
  no longer closes it: that is the dialog's own ground, kept clear for the
  system. It closes by its buttons, as before; a dialog with the page showing
  round it still closes by a press there.
- VoiceOver on iOS reaches the buttons in a Composer's toolbar, Send among
  them, and in an InputGroupAddon. Each row took presses of its own, so the
  system had it as one element and its buttons were hidden. What a finger can
  press is unchanged.
- AgentAppPage's footer is at the page's foot from the first frame on a page of
  many views. It was left at the page's end, cut by the viewport, until the
  next layout or scroll: a composer there showed only its top.
- AgentAppDock goes under a horizontal fold as soon as the phone bends. It
  stayed where it was until something else laid it out again.
- Input and Textarea show their placeholder in `muted-foreground`, as
  agentui's do. It was the platform's own color, which on Android in dark
  could hardly be seen.
- Phone Popover sheets pad their bottom by the bottom safe area plus 12pt, as
  agentui's `phoneSheetPopup` (`pb-safe`) and nsh-base's `Sheet` keyboard lift
  expect. Without it, the sheet's bottom row sat over the home indicator and
  under the top of the software keyboard on iOS.
- On phones, opening a Composer's tools or options sheet dismisses the software
  keyboard before presenting the sheet so closing the sheet (or a picker opened
  from it) does not pop the keyboard back up on iOS, matching web behavior.

## 0.1.41

First public release of `agentui-nsh`, licensed under the MIT License (see
[LICENSE](LICENSE) and [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md)).

### Library and packaging

- Ships the Rust `nshm` library from the root `agentui-nsh` package targeting
  `nsh` `=0.8.1` (Rust edition 2024):
  - Rust apps depend on `agentui-nsh` directly (`agentui::ui`,
    `agentui::components`, `agentui::theme`, `agentui::scroll`) with no
    JavaScript runtime.
  - TSX apps import the registered native module from `agentui/native`.
- Implements all 142 `agentui` components (tracked in [parity.json](parity.json)
  against `agentui` `v0.1.59`):
  - **UI primitives:** buttons, badges, inputs, textareas, selects, comboboxes,
    dialogs, alert dialogs, sheets, drawers, popovers, hover cards, menus,
    command palette, tabs, accordion, calendar, carousel, charts, tables,
    tooltips, toasts, sliders, progress, skeletons, and questionnaires.
  - **Conversation and reading:** virtualized `MessageScroller`, `AgentTurn`,
    `AgentEvent`, `AgentRequest`, `AgentLaunch`, `PlanCard`, `TodoList`,
    `UserMessage`, `Markdown` (with headings, math, search, and caller diagram
    hooks), `CodeBlock` / `CodeChunks` (with incremental `syntect` syntax
    highlighting), `DiffBlock`, `ConversationFind`, `ConversationMinimap`,
    `MessageOutline`, `MessageReader`, and `SelectionActions`.
  - **Composer and pickers:** rich `Composer` (attachments, native drop and
    Finder-paste file access, mixed text+file paste preservation, expanded
    writing and Markdown preview, suggestions, queue, voice controls, takeover),
    `ComposerSelect`, `ModelPicker`, `ProjectPicker`, `FolderPicker`,
    `FieldDialog`, `UsageMeter`, and `VoiceMode`.
  - **Viewers and app shell:** `Viewer`, `ViewerOverlay`, `Browser` (web and
    remote panes), `FilesViewer`, `CodeViewer`, `TerminalViewer`,
    `TableViewer`, `TablePreview`, `PdfViewer`, `MediaViewer`, `MediaGallery`,
    `ImageEditor`, `ImageComparison`, `PictureInPicture`, `QrCode`, and the
    `AgentApp` desktop/mobile shell (`AgentAppSidebar`, `AgentAppRail`,
    `AgentAppProject`, `AuthPage`, `CoverPage`, `Connection`).
- Includes evaluated theme tokens (`theme.json` and `agentui::theme`) and 164
  bundled Hugeicons Free Icons (`agentui::ui::IconName`).
- Scroll views and lists default to `KeyboardTaps::Handled` (also exposed via
  `agentui::scroll::scroll()` and `agentui::scroll::virtual_list()`), and phone
  bottom dialogs stay above the software keyboard. Apps wrapping components in
  their own `Scroll` should also set `keyboardShouldPersistTaps="handled"`
  (TSX) or `.keyboard_taps(KeyboardTaps::Handled)` (Rust).
- Includes the interactive component gallery (`gallery/`), a pure-Rust chat
  example (`examples/chat-rs`), a TSX consumer example (`examples/consumer-app`),
  and benchmark/scroll suites (`bench/`, `spike/scroll/`).

### Platform support and known limitations

- macOS is the verified native platform; headless tests run anywhere `nsh`
  runs. Full iOS, Android, physical-device, and VoiceOver verification are not
  yet complete.
- Component-level differences and native `nsh` constraints are recorded per
  component in [parity.json](parity.json).
