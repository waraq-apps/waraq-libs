# Glossary

One row per name in the author table (Overview) and per `pub` item a component author touches (`contract`, `style`, `primitives`, the `Cx` traits and their re-exports). "Lives in" is the defining module by its path under the `waraq_ui` facade, which re-exports each library crate's modules under the same name ([waraq-framework.md 3.2](waraq-framework.md#32-the-ui-library-crates)); a re-exported item has one row, under its defining module. "Defined in" names the section of the framework specification that defines the term; the specification is not part of this repository.

| Term | What it is | Lives in | Defined in |
|---|---|---|---|
| `Access` | The builder a component's `access` hook fills | `waraq_ui::runtime::access` | 12.1 |
| `Accessible` | The `Cx` trait for `announce` and `field_label` | `waraq_ui::contract` | 1.5, 12 |
| `AccessRequest` | An AccessKit action that arrives as `Intent::Access` | waraq-behavior | 9.2 |
| Active part | The part of a focused component that has focus, held by the runtime focus service | `waraq_ui::runtime::focus` | 1.7 |
| `Animate` | The motion trait on every context | `waraq_ui::runtime::motion` | 13.1 |
| App layer | Layer 8, in app repos only | each app repo | Overview |
| App-modal | The rule for `Rank::Modal` layers | `waraq_ui::runtime` (layer stack) | 15.5 |
| `AppSizes`, `sizes.json` | An app's overrides of library base sizes | waraq-theme | 4.6 |
| `AppValues` | The private set of app values a root, a scope or a component's `content_env` sets with `set::<T>(v)` | `waraq_ui::runtime::env` | 2.2 |
| Arena | The set of shapes one press is resolved among | `waraq_ui::primitives` (the registration store and the sensing core; the resolve rule is a waraq-behavior pure function; `ArenaId` in `waraq_ui::runtime::env`) | 8.3 |
| Arena member | A component that joins the innermost `Env.arena` because it is neither an arena root nor a text or editor leaf | `waraq_ui::contract` | 8.3 |
| Arena root | A container with `ContainerProps.arena`, or any collection | `waraq_ui::contract` | 8.3 |
| `ArenaId` | The id of an arena, carried in `Env.arena` | `waraq_ui::runtime::env` | 8.3 |
| `Backdrop` | A modal's scrim (`None`, `Scrim`), carried by `Rank::Modal` | `waraq_ui::runtime` (layer stack) | 15.2 |
| `Bind<T>` | The one value binding | `waraq_ui::contract` | 10.2 |
| `BindMut<T>` | A reborrowed `Bind<T>` that `bind()`, `open()`, `scroll()` and `selection()` return | `waraq_ui::contract` | 10.2 |
| Body | The caller's closure that a container shows, its one caller region | — | 16.3 |
| `BarItems`, `BarItem` | A leaf inside a `Bar`'s body that shows command items in a strip and overflows them by `fit` into a menu of command rows | the bar family | 20.3 |
| `BodyCx` | The non-generic context a body closure, header, footer or empty hook and popup content receive, as `&mut` | `waraq_ui::contract` | 1.5 |
| `BodyLayout`, `RowAlign` | How the body step lays out a body (`ContainerProps.layout`) | `waraq_ui::layout` | 6.3, 16.2 |
| `CancelReason` | Why a gesture or press was cancelled (`Refused`, `Dismissed`, `HostChanged`, `UndoDuringGesture`, ...) | waraq-behavior | 10.2 |
| `cancel_all` | `runtime::edit::cancel_all(ctx, reason)`: cancels every running gesture; the app's undo and redo call it first | `waraq_ui::runtime::edit` | 10.3 |
| `propose_with`, `gesture_note` | `cx.propose_with(value, note)` proposes like `propose` and, when the component takes the proposal, sets a typed note on the running gesture; `runtime::edit::gesture_note::<V, N>(ctx, id)` reads that note from outside the component's pass (`None` while no gesture runs) and the note goes when the gesture ends | `waraq_ui::contract`, `waraq_ui::runtime::edit` | 10.3 |
| Canvas control | A leaf a `Canvas` body shows, declared with `#[component(canvas_control)]` | the component's family | 8.3, 20.6 |
| Command form | A canvas tool's keyboard path | the tool's crate | 8.3 |
| `CanvasTransform` | The transform a canvas body is shown through, from `ContainerProps.transform` | waraq-behavior | 8.3 |
| `CellSelection` | The sheet's selection model | waraq-behavior | 17.7 |
| `Chord` | A key with modifiers, the one shortcut type, shown with `ChordText` | waraq-keymap | 11.1 |
| `ClipboardHandle`, `ClipItem` | The handle `cx.clipboard()` returns over `waraq_platform::clipboard` | `waraq_ui::runtime::commands` | 11.3 |
| `Codec` library codecs | `PlainText` and `NumberCodec` beside `Codec` and `quantity::Reader` (waraq-behavior); `HexCodec`, `DateCodec` and the text fields' other codecs in waraq-ui | waraq-behavior, waraq-ui | 18.3 |
| Collection | A component that also implements `Collection` | `waraq_ui::contract` | 1.3, 17 |
| `CollectionEvent`, `ColumnEvent` | The events a collection reports, and its column events | `waraq_ui::contract` | 17.1, 17.6 |
| `CollectionProps` | A collection's plain data | `waraq_ui::contract` | 17.1 |
| `CollectionResponse` | A collection's output | `waraq_ui::contract` | 17.6 |
| Column, `ColumnSpec` | A `ColumnSpec` in `CollectionProps.columns` | `waraq_ui::contract` | 17.1 |
| `ColumnGroup` | Rows that are not one `Grid` (`Field` rows) sharing the widest label per column key, by the same function as a `Grid` `Content` column. A field's control keeps its own labels and shares the group's other columns: content-sized number fields line up their values and units across the group | `waraq_ui::layout` | 6.3 |
| `ColumnWidth`, `ColumnKey` | A column's width rule | waraq-behavior | 17.1, 6.3 |
| Command scope | A `CommandScope`, live while a container declaring it is live | waraq-keymap | 11.3 |
| `CommandRef`, `CommandKind`, `ModalRule` | A command's id, its kind (`Command`, `Toggle`, `Radio`, `Tool`, `Momentary`) and whether it fires while a dialog is open | waraq-keymap | 11.2 |
| `Board::bound_around` | The command of a set that a chord runs on a canvas inside a command chain, through the keymap and the scopes the window's keys match in; the tool host uses it so a key that automation holds starts the momentary tool the real key starts | `waraq_ui::runtime::commands` | 11.2 |
| `ToolInput::hold`, `ToolInput::let_go` | Injected tool inputs for a key going down and coming up again with no key event: the window host holds the key from the pass of the hold to the pass of the release, so a held Space pans a press the way the real key does | `waraq_ui_canvas::canvas::tool_host` | 8.3 |
| `Frames::over` | A frame driver over a given `egui::Context` (`Frames::new` makes its own), for tests that run the app's own context | `waraq_ui::testing` | 22.4 |
| `CommandGate` | The one gate that can disable commands (dialog open, workspace, recorder, pending operation) | `waraq_ui::runtime::commands` | 11.3 |
| `Commands` | The context trait on `Cx`, `BodyCx` and `ItemCx` for commands and the clipboard | `waraq_ui::runtime::commands` | 11.3 |
| `CommandSet` | A typed set of commands with one scope, written by `#[derive(CommandSet)]` and read with `take_command::<S>()` | waraq-keymap (trait), `waraq_ui::runtime::commands` (board) | 11.2, 11.3 |
| `CommandState`, `CommandStates`, `CommandInput` | A command's state, the app-scope states an app holds in a `Tracked`, and the frame's command input in `FrameInput.commands` | `waraq_ui::runtime::commands` | 11.3 |
| `Common` | The props every component has, with no public fields | `waraq_ui::contract` | 3.1 |
| Component | Any type implementing the core trait | `waraq_ui::contract` | 1.2 |
| `ComponentStyle` | The trait every `type Style` implements, usually with `#[derive(ComponentStyle)]` | `waraq_ui::style` | 4.3 |
| `ContainerProps` | The plain-data props of containers and collections | `waraq_ui::contract` | 16.2 |
| Content painter | A `ContentPainter` type that paints document content with a raw painter | `waraq_ui::contract` (trait) | 5.4 |
| Container | A component that also implements `Container` | — | 1.3, 16 |
| `ContentPainterCx` | What `PaintUi::content_painter(cx)` returns | `waraq_ui::primitives` | 5.3, 5.4 |
| Content step | Step 14 | `waraq_ui::contract` | 1.6 |
| `content_env` | The `Component` hook, run once at step 13, that sets app values for content the component does not build, its body or items | `Component` method | 2.2 |
| `ControlMetrics` | Height, icon, horizontal padding and gap per `ControlSize`, read from a waraq-theme `BySize` table to build `Metrics` | waraq-behavior | 4.3 |
| `ControlSize` | The control size scale `BySize` tables are read by | waraq-theme | Overview, 2.1 |
| `Corners` | Which corners of a surface are rounded | `waraq_ui::style` | 4.3 |
| `runtime::cursor` | The cursor service: it picks the winning cursor request in the end hook and records it as data | `waraq_ui::runtime` | 8.5 |
| `Cursor`, `PaintedCursor`, `CursorBadge`, `CursorPriority` | A cursor request (system or painted), a painted cursor's shape, its badge, and the request's priority | waraq-behavior | 8.5 |
| `CustomVariant` | A `const` variant built for one component's `StyleKey` with a crate-prefixed id and a look function over semantic tokens | waraq-theme | 4.4 |
| `CxCore`, `Cx` | The per-show interaction context | `waraq_ui::contract` | 1.5 |
| `DataColor` | A colour from data (a swatch, a label dot), the one colour `Draw` accepts besides `StyleColor` | `waraq_ui::style` | 4.3 |
| Decision record | The record each step writes about why it decided what it did, read by `runtime::inspect` | `waraq_ui::runtime::inspect` | 1.7 |
| Decorator | A container whose body shows the decorated component (a badge, an attention dot) | component families | 16.1 |
| Dense item | An ordinary item with many parts (a sheet row, a timeline track) | — | 17.2 |
| `Dismiss` | An egui layer's dismissal rules, in `Overlay.dismiss` | `waraq_ui::contract` | 15.4 |
| `DocKey` | A stable, crate-prefixed semantic key for presence, automation, undo names and programmatic focus | waraq-behavior (re-exported by waraq-ui) | 3.1 |
| `Direction`, `Scale` | The layout direction (left-to-right or right-to-left) and the interface scale, inherited through `Env` | waraq-i18n, `waraq_ui::runtime::env` | 2.1 |
| `DocText`, `DocRun`, `FontRef` | Document text a content painter lays out with `ContentPainterCx::layout` | `waraq_ui::primitives`, `waraq_ui::fonts` | 5.4 |
| `DragPreview` | What the overlay host paints under a drag | `waraq_ui::runtime` (drag session) | 8.4 |
| `Draw` | The content-paint API `PaintUi::draw` gives | `waraq_ui::primitives` | 5.3 |
| `DropOperation` | A drop's operation | waraq-behavior | 8.4 |
| `DropTarget<P>`, `DropMark` | A drop target registered with `cx.drop_target(&target)` | `waraq_ui::runtime` (drag session) | 8.4 |
| `Edit` | The value trait on `Cx` | `waraq_ui::contract` | 10.2 |
| `EditHistory<T>` | A local undo history for dialogs, tool sessions and the keymap editor, fed by `EditEvent`s | waraq-behavior | 10.5 |
| `EditEvent`, `EditResponse` | The value events a value component emits, and the output that carries one per pass | waraq-behavior (`EditEvent`), `waraq_ui::contract` (`EditResponse`) | 10.2 |
| `EditCommand` | An edit command delivered as `Intent::Edit` or `EditorInput::Edit` | waraq-behavior | 9.2, 11.3 |
| `EditKind` | The kind of an edit event a story recorded | `waraq_ui::testing` | 22.4 |
| `EditorInput`, `EditorState` | The input stream an own-caret editor reads, and the state it reports (with `can_undo` and `can_redo`) | waraq-behavior (`EditorInput`), `waraq_ui::primitives` (`EditorState`) | 18.4 |
| `EditorLine`, `EditorPurpose` | One visible line an editor reports, and the editor part's purpose | `waraq_ui::primitives` | 18.4 |
| `EditorRun`, `LayoutRun` | One bidi run of a line | `waraq_ui::primitives` | 18.4 |
| `EditPolicy` | When a write-through source is written | waraq-behavior | 10.2 |
| egui layer | An egui `LayerId` | egui | 15.2 |
| egui options the runtime owns | The table of egui options and calls only the runtime sets | `waraq_ui::runtime::egui` | 1.8 |
| `Emphasis` | The emphasis axis of a variant | waraq-theme | 4.4 |
| `Env` | The inherited context of a `Ui` | `waraq_ui::runtime::env` | 2.1 |
| Env scope | A stretch of code with changed inherited values, from `with_env(ui, set, body)` and `Overrides` | `waraq_ui::runtime::env` | 2.3 |
| `EnvKey` | The key of everything a style depends on besides its own key | `waraq_ui::style` | 4.5 |
| `EnvValue`, `StyleValue` | An app-defined value inherited down the tree like the library's own | `waraq_ui::runtime::env` | 2.2 |
| `EnvView` | The view of `Env` that component code reads | `waraq_ui::runtime::env` | 2.1 |
| Face | An instance of a component painted by another component's `paint` as the look of one of its parts, with `PaintUi::face` | — | 5.3, 20.1 |
| Field container | `Field` | `waraq_ui` form family | 20.1, 20.3 |
| `Help`, `LabelKind`, `FieldLayout` | A field's help text, its label's kind and its layout | `waraq_ui` form family | 20.3 |
| `Fired`, `FireSource`, `FirePhase` | One fired command in the queue | `waraq_ui::runtime::commands` | 11.3 |
| `Flags` | Value-driven and interaction flags, merged at step 12 | waraq-theme | 4.1 |
| `Flow` | Start and end geometry resolved once for the layout direction | waraq-behavior | 6.2 |
| `Focus` | The `Cx` trait for `intents`, `claim`, `take_claimed`, `active_part`, `is_focused`, `focus_visible` and `reveal` | `waraq_ui::contract` | 1.5, 9 |
| Focus on press | Which presses move key focus | `waraq_ui::runtime::focus` | 8.3 |
| Commit now | The mark the focus service sets at H7 on a focused text part with a draft when a press lands elsewhere, so the draft commits in the press pass | `waraq_ui::runtime::focus` | 8.3 |
| Focus scope | A part of the UI with a `FocusPolicy` | `waraq_ui::runtime::focus` | 9.4 |
| `FocusLook`, `IconLook`, `SurfaceLook`, `TextLook` | The style parts a `*Style` struct holds for the focus ring, icons, the surface and text | `waraq_ui::style` | 4.3 |
| `FocusPolicy` | A focus scope's rules | `waraq_ui::runtime::focus` | 9.4 |
| `FocusTarget` | What `runtime::focus::request` focuses | `waraq_ui::runtime::focus` | 9.4 |
| `FrameInput`, `FrameOutput` | What an app sets before each pass and drains after it | `waraq_ui::runtime::frame` | 1.8 |
| `InstallSpec` | What `install` takes: shell info, the window system, style replacements and the ghost-layer painter (`frame_layers`) | `waraq_ui::runtime` | 1.8 |
| `install` | The install entry apps and the fixture call: fills `InstallSpec.frame_layers` and calls `runtime::install` | `waraq_ui` | 1.8 |
| `paint_frame_layers` | Paints the ghost egui layer (drag preview, drop mark, painted cursor) once per pass from the end hook | `waraq_ui::contract::overlay` | 15.1 |
| `Gap` | A body's item spacing token, `ContainerProps.body_gap` | `waraq_ui::contract` | 16.2 |
| Gate | A container's `bool` view of its shown value that enables or disables its body, edited through `BodyCx::gate()` | — | 10.4 |
| `Facts<T>` | Cross-widget facts registered in one pass and read in the next | `waraq_ui::runtime::memory` | 7.2 |
| `Gesture`, `GesturePhase`, `GestureId` | The pipeline-owned edit in progress, its phase this frame, and its id | waraq-behavior | 8.2, 10 |
| `GridView`, `GridSection` | A sheet layout's column sections (one per frozen area, rects relative to the viewport) given to each row through `ItemCx::grid()` | waraq-behavior | 17.7 |
| Group form | A container and arena root whose members, placed anywhere in its body, join its arena and register with its `GroupHandle` | `waraq_ui::contract` (handle), component families | 20.3 |
| Group's pick | The member a group form selects at step 9, from `cx.activated_member()` | — | 20.3 |
| `GroupHandle<G>` | A group form's handle, put into its body's env with `content_env` | `waraq_ui::contract` | 20.3 |
| `GroupKind` | The kind of a group form (radio, chip), naming its member value type | `waraq_ui::contract` | 20.3 |
| Header and footer regions | Areas the body step lays out from `ContainerProps.header` and `footer`, filled by `Container::header` and `footer` | `waraq_ui::contract` | 16.3 |
| `HeaderRegion`, `FooterRegion` | The header and footer regions in `ContainerProps` | `waraq_ui::contract` | 16.2 |
| `HitShape`, `HitLevel`, `HitPriority` | A part's hit and paint shape, its level, and its level with a sub-level | waraq-behavior | 8.3 |
| Hook steps H0 to H8 | The numbered input-hook and begin-hook steps of the frame loop, beside the end hook | `waraq_ui::runtime` | 1.8 |
| Host `Ui` | The `Ui` a mount gives a container (the parent's, an egui Area's, a viewport's child root) | — | 1.6 |
| `IconId` | An SVG-set or tool icon's egui-free key, its name | waraq-behavior | 5.2 |
| `IconSpec` | An icon to paint | `waraq_ui::primitives` | 5.2 |
| `IdSource` | Where an id comes from | `waraq_ui::contract` | 7.1 |
| `ImeSurface` | The public editor contract for components that draw their own caret | `waraq_ui::primitives` | 18.4 |
| Inherited and layer-local env | The two groups of `Scoped` | `waraq_ui::runtime::env` | 2.1, 2.3 |
| `Ink` | The text and icon colour that reads on a surface, resolved at step 12 | `waraq_ui::style` | 5.1 |
| `Inner` | A container's show output | `waraq_ui::contract` | 1.1 |
| `Input` | How input reaches a component | waraq-behavior | 1.1 |
| `Insets` | Start, end, top and bottom distances, mirrored by `Flow` | waraq-behavior | 6.2 |
| `Intent` | A key, AccessKit action or typed text turned into meaning | waraq-behavior | 9.2 |
| `Intent::MoveItem` | A stacking key (Cmd+] or Cmd+[, Shift to the ends) on a reorderable collection: moves its selected items | waraq-behavior | 9.2, 17.3 |
| `Intent::Open` | Opens a `Trigger::Hold` or dropdown opener | waraq-behavior | 9.2, 15.5 |
| `Intents` | The owned copy of the intents routed to one id this pass, read with `cx.intents()` and its `take_*` calls | `waraq_ui::runtime::keys` | 9.2 |
| `Internal` | A token only waraq-ui can build, taken by the derive-written accessors | `waraq_ui::contract` | 1.1 |
| `Interpolate`, `Tween`, `Presence`, `MotionSpec` | An animatable value, a running tween, an open-close presence, and a motion constant | `waraq_ui::runtime` (motion service) | 13.1 |
| Item step | The collection's content step | `waraq_ui::contract` | 17.3 |
| `item_layout` | The `Collection` hook that builds this frame's `ItemLayout` from the source, width and `StyleCx` | `Collection` method | 1.3, 17.3 |
| `ItemCx` | The context of the item closure, `ItemCx<'a, 'r, K>` | `waraq_ui::contract` | 1.5, 17.2 |
| `ItemLayout` | A collection's geometry, logical (x from the start edge), relative to the viewport and computed in f64 inside; the item step mirrors it unless `mirrors()` is false | waraq-behavior | 17.4 |
| `ItemOutput` | The trait an item's `Output` implements, converting it into `Option<ItemEvent>` | `waraq_ui::contract` | 17.1 |
| `DisplayOrder` | The source trait: keys, depth, open state and text in display order | waraq-behavior | 17.2 |
| `ItemSource` | The source a collection shows | waraq-behavior | 17.2 |
| `SizeHint` | An item's size hint from its source | waraq-behavior | 17.2 |
| `Key`, `Mods`, `KeyInput` | Waraq-keymap's key types | waraq-keymap | 9.2, 11.1 |
| `KeyUse` | A component's declared keys | `waraq_ui::runtime::focus` | 9.3 |
| Key table, `KeyRole` | The one table per OS that maps keys and modifiers to intents and `MoveMods`, as the pure function `keys::intent(os, key, mods, role)` | waraq-behavior | 9.2 |
| `waraq_keymap::layout` | The keyboard-layout rule for shortcut matching and key labels, used by the dispatcher, the key table and `ChordText` | waraq-keymap | 11.1 |
| `Label` | Given or library text | `waraq_ui::runtime::env` | 19.2 |
| Label scope | The scope a container with a side label opens for the controls inside; a control reads the label's `FieldLabel` (id, rect, press state, text) with `cx.field_label()` | `waraq_ui::runtime::access` | 12.4 |
| Label step | Body sub-step B2, run for every container with a side label and by `PaintUi::labelled` | `waraq_ui::contract` | 16.3 |
| Layer | One of the architecture layers 0 to 8 | — | Overview |
| Layer stack | The runtime's per-viewport record of shown egui layers and their order | `waraq_ui::runtime` | 15.2 |
| `Arrangement`, `arrange` | A logical custom placement for a body's keyed children, and the function that measures, mirrors (unless `mirrors()` is false) and shows them once | waraq-behavior (`Arrangement`), `waraq_ui::layout` (`arrange`) | 6.3 |
| `runtime::layout_memory` | Values measured in one pass and read in the next, with size tweens and the tolerance rule for discard passes | `waraq_ui::runtime` | 6.3 |
| Leaf | A component with neither body nor items | — | 1.1 |
| Lifetime | How long a memory slot lives | `waraq_ui::runtime::memory` | 7.2 |
| Lock rule | No app-supplied code runs while a runtime or context lock is held | `waraq_ui::runtime` | 7.2 |
| `Looks` | The app's style replacements (`Looks::style`), passed to `install` and frozen | `waraq_ui::contract` | 4.4 |
| `MAX_EXTENT` | The largest side a component may allocate, 32,768 points | `waraq_ui::contract` | 1.3 |
| `MeasureCx` | What `measure` gets | `waraq_ui::contract` | 6.2 |
| Memory stage | The pipeline-owned set of a component's memory slots, moved in at step 3 and back after `finish` | `waraq_ui::runtime::memory` | 7.2 |
| `Message` | The text of a `Validity` verdict | `waraq_ui::runtime::env` | 10.2 |
| `Meta`, `HasProps` | Traits the derive writes | `waraq_ui::contract` | 1.1 |
| `Metrics` | A style's padding, minimum size, wrap width, gap and least text width | waraq-behavior | 6.2 |
| `Mixed<T>` | A value that is the same across a multi-selection, or mixed | waraq-behavior | 10.2 |
| `MotionMode`, `MotionKind` | The motion level (`Full`, `Reduced`, `Off`) and an animation's kind (`Fade`, `Travel`, `Loop`, `Blink`), inputs of the motion table | waraq-behavior | 13 |
| `MotionPolicy` | The motion mode in effect with the motion tokens, carried in `Env.motion` | `waraq_ui::runtime::env` | 13.1 |
| `MoveMods`, `Granularity` | A move's modifiers (extend the selection, move the lead only) and its unit (`Unit`, `Word`, `Line`, `Paragraph`, `Document`) | waraq-behavior | 9.2 |
| `Mount` | Where a container lives | `waraq_ui::contract` | 16.2 |
| `Move` and `Size` commands | The `window` command set's keyboard path for moving and resizing the focused floating container (Alt+F7 and Alt+F8 on Windows and Linux, menu only on macOS) | `WindowCommand` variants | 16.3 |
| `NavMove` | A logical navigation move (`Back`, `Forward`, `Up`, ...) | waraq-behavior | 9.2 |
| `Name` | How a node is named | `waraq_ui::runtime::access` | 12.1 |
| `NavOutline`, `NavShape` | The key-free outline the navigation core steps through, and the navigation shape | waraq-behavior | 9.5 |
| `NodeGraph`, `Node`, `NodeKind` | The node-editor collection, its item component and the app trait for node kinds, each generic over the graph's edit type `E: 'static = ()` | `waraq_ui::graph` | 20.6 |
| `NodeEvent` | A node graph's event: `Wired`, `WireEnded`, `Clicked` (a primary click on a node's body or port, with its modifiers), or `Edit(E)` from a kind's inline controls | `waraq_ui::graph` | 20.6 |
| `Numeric` | A node's numeric value, range, step and value text, set with `a.numeric(..)` | `waraq_ui::runtime::access` | 12.1 |
| One press per pass | The input hook's rule (H0) | `waraq_ui::runtime::egui` (input) | 1.8, 8.3 |
| `Opener` | The component that opens a free-standing popup | `waraq_ui::contract` | 15.4 |
| `Outcome` | The trait every `Output` implements | `waraq_ui::contract` | 10.2 |
| `OpenEntry` | One shown egui layer in the layer stack | `waraq_ui::runtime` (layer stack) | 15.2 |
| `Overlay` | Data describing an egui layer | `waraq_ui::contract` | 15.4 |
| `Overrides` | The values an env scope changes | `waraq_ui::runtime::env` | 2.3 |
| `OverlayFit` | How an egui layer sizes | `waraq_ui::contract` | 15.4 |
| `Overlays` | The `Cx` trait with `popup(name)` | `waraq_ui::contract` | 1.5, 15 |
| `OverlayUi` | What the `overlay` hook gets | `waraq_ui::contract` | 15.4 |
| Owner (memory) | The component id registered at step 3 whose pipeline opened the stage a runtime entry was written through | `waraq_ui::runtime::memory` | 7.2 |
| `OwnerClass` | A key class, the input of key ownership | waraq-behavior | 9.3 |
| Paint record | The one interior-mutable cell in `Cx`, written during `paint` | `waraq_ui::primitives` | 1.5 |
| Painters | `Surface`, `StateLayer`, `FocusRing`, `Rule`, `TextRun`, `ChordText`, `IconSpec`, `Handle`, `ScrollBar` and `ResetMark` | `waraq_ui::primitives` | 5.2 |
| `PaintShape` | The shape `Draw::fill` and `Draw::stroke` paint: a rect with corners, a circle, a polygon or a path | `waraq_ui::primitives` | 5.3 |
| `PaintUi` | What `paint` receives | `waraq_ui::contract` | 5.3 |
| Pane | An F6 stop | `waraq_ui::runtime::focus` | 9.4 |
| Part | A named sub-rect of a component's own surface with its own hit shape, state, tooltip and sub-node, keyed by a `PartKey` | — | 8.3 |
| `PartBuilder` | What `PartsCx::part` returns | `waraq_ui::contract` | 1.5, 9.4 |
| `PartKey`, `PartKey::CELL` | The one key type of parts, declared as consts | waraq-behavior | 1.5, 17.2 |
| `PartRef` | A part's name | waraq-behavior | 1.5 |
| `PartResult` | A part's results this pass | `waraq_ui::primitives` | 1.5, 8.3 |
| `PartsCx` | What `parts` gets, with last pass's `hovered` and `focus_visible` | `waraq_ui::contract` | 1.5 |
| Pattern | A type that only assembles components | `waraq_ui::contract` | 24.4 |
| `Place`, `Resize` | Where an egui layer sits (`Anchored { anchor, side, align }` or `Float`) and how the user may resize it, in `Overlay` | `waraq_ui::contract` | 15.4 |
| `Pending<T, E>` | A memory slot holding a background result | `waraq_ui::runtime::pending` | 14 |
| `Placed` | A keyed child given to `arrange` for a custom `Arrangement` | `waraq_ui::layout` | 6.3 |
| Placement rule | A type lives in the lowest layer that names it | — | Overview |
| `Pointer` | The `Cx` trait for part results, presses, activation, wheel, cursors and drag and drop | `waraq_ui::contract` | 1.5, 8 |
| `PointerFrame` | The pass's pointer snapshot, per viewport | `waraq_ui::runtime::pointer` | 8.1 |
| `PointerSample` | A pen or touch sample | waraq-behavior | 8.1 |
| `MultiTouch` | A two-finger gesture summary | waraq-behavior | 8.1 |
| `PointerButton`, `Buttons` | Pointer buttons, egui-free | waraq-behavior | 8.1 |
| `Politeness` | An announcement's or live region's urgency | `waraq_ui::runtime::access` | 12.1 |
| `PopupHandle` | A `Copy` id and name for one of a component's own popups, from `cx.popup(name)`, with `trigger`, `open`, `close` and `is_open` | `waraq_ui::contract` | 15.5 |
| Prelude | The stable surface of a crate | each crate | 1.11 |
| Press-target rule | Exactly one root starts each press: on the topmost layer under it, the root whose press-taking shape is painted on top there; none when egui's hit test names a raw egui widget | `waraq_ui::primitives` (sensing core) | 8.3 |
| `PressPhase`, `PressState` | A press lifecycle's phase, and its state with mods, sample and capture | waraq-behavior | 8.2 |
| `PressStart` | A press's start: origin, button, time and click count | waraq-behavior | 8.1 |
| Probe | The derive-written test entry for a registered type, with its required states | `waraq_ui::testing` | 22.4 |
| `Proposal` | The question a measure call answers | waraq-behavior | 6.2 |
| `Props` | The blanket setter trait over `Common` | `waraq_ui::contract` | 3.2 |
| `Rank` | An overlay's place in the order (window, toast, popup, modal with its backdrop, modal chrome, tooltip) | `waraq_ui::runtime` (layer stack) | 15.2 |
| Read-only | A component or scope whose values cannot change | — | 3.1, 12.4 |
| Region | A sub-rect a container lays out | — | 16.3 |
| Registration macro | The one waraq-ui macro the `Component` and `CommandSet` derives call to register | `waraq_ui` (macros) | 1.11 |
| Read-only output | A struct waraq-ui builds and apps only read (`CxCore`, `MeasureCx`, `PartsCx`, `TextLayout`) | — | 1.11 |
| `Remember` | The memory trait on every context, over four lifetimes | `waraq_ui::runtime::memory` | 7.2 |
| `ReorderMove<K>` | The value of a reorder edit in a collection | `waraq_ui::contract` | 17.6 |
| `Resolved` | `Common` merged with the env and the command, assembled at step 3 | `waraq_ui::contract` | 3.3 |
| `ResolvedCommand` | A command resolved for this frame and instance | `waraq_ui::runtime::commands` | 11.3 |
| `Role` | A component's or sub-node's AccessKit role | `waraq_ui::runtime::access` | 12.1 |
| `RootEnv` | The app's root values each frame | `waraq_ui::runtime::env` | 2.3 |
| `Roving` | A roving group | waraq-behavior | 9.5 |
| `RowState` | An item's row facts from the collection; the row's id scope is its key | `waraq_ui::contract` | 17.2, 17.5 |
| `ListRowStyle` | `ListRow`'s style struct | `waraq_ui::list` | 17.7 |
| `runtime::toast::post` | Posts a toast to a window's queue from any code with a `Context`; the window's shell shows it at its body's end-bottom corner | `waraq_ui::runtime::toast` | 15.5 |
| `SaveKey` | A crate-prefixed key for the saved lifetime, never derived from an id | `waraq_ui::runtime::memory` | 7.2 |
| `ScopeKind`, `CancelRule`, `Initial`, `EnterRule` | A focus scope's kind, Escape rule, initial focus and Enter rule | waraq-behavior (`ScopeKind`, `CancelRule`), `waraq_ui::runtime::focus` (`Initial`, `EnterRule`) | 9.4 |
| `Scroll`, `ScrollAnchor`, `Notch` | `ContainerProps.scroll`, its anchor and its wheel notch distance | `waraq_ui::contract` | 16.2 |
| Scroll part | The track and thumb of one axis, registered with `PartsCx::scroll(key, rect, axis, span)`, run by the pipeline and painted by `ScrollBar` | `waraq_ui::contract` | 8.6 |
| Shape record | The per-viewport, egui-free record of last pass's registered shapes that H7 classifies presses from | `waraq_ui::runtime::pointer` | 8.3 |
| `ScrollSpan` | What a scroll part shows on one axis | waraq-behavior | 8.6 |
| `ScrollPos` | A scroll offset or extent in content units, as `f64` | waraq-behavior | 8.6 |
| `SelectionModel` | A collection's selection type | waraq-behavior | 17.4 |
| `SelectMode` | A collection's selection mode | `waraq_ui::contract` | 17.1 |
| `Sense` | The library's sense set for a root or part | waraq-behavior | 1.1 |
| `Sense::TAKE_FOCUS` | A sense bit: a press this shape wins moves key focus to its component | waraq-behavior | 1.1, 8.3 |
| `Sense::WHEEL_X` | A sense bit: takes the horizontal wheel share without focus or arming | waraq-behavior | 1.1, 8.6 |
| `Sense::WHEEL_Y_FOCUSED` | A sense bit: takes the vertical wheel share only while focused or armed, in any wheel scope | waraq-behavior | 1.1, 8.6 |
| `SetPosition` | An item's index, set size and level for AccessKit | `waraq_ui::runtime::access` | 12.1 |
| Settle | Step 15 | `waraq_ui::contract` | 1.6 |
| `ShellInfo` | OS, runtime, backend, capabilities, menu placement and window info | waraq-host (`target`) | 21.1 |
| `ShellPane` | One of `AppShell`'s panes, named by `Mount::Pane` | `waraq_ui::contract` | 16.2 |
| `Show`, `ShowContainer`, `ShowCollection` | The sealed show traits the library writes for each shape | `waraq_ui::contract` | 1.3 |
| `ShowAt` | Where the pipeline places a component | `waraq_ui::contract` | 1.6 |
| `ShowShape` | The shape a type has (`Leaf`, `Body`, `Items`), which picks its show trait and default sense | `waraq_ui::contract` | 1.1 |
| `SideLabel` | `ContainerProps.label` | `waraq_ui::contract` | 16.2 |
| `FieldLabelRole` | Whether a field label names or describes its control, in `SideLabel` | `waraq_ui::runtime::access` | 16.2 |
| `Sizing` | `ContainerProps.sizing` | `waraq_ui::contract` | 16.2 |
| `Slot`, `Savable` | The bounds of a memory slot type, and of one the saved lifetime can store | `waraq_ui::runtime::memory` | 7.2 |
| Stack position | An arena's first ordering key | — | 8.3 |
| `Stateful<T>` | The only per-state type a style field holds, resolved by one rule | waraq-theme | 4.2 |
| `StateSet` | A component's or part's state, flags and animated mix for one frame | `waraq_ui::style` | 4.1 |
| `Story`, `StoryOutput` | A named way to show one registered type, and its type-erased output | `waraq_ui::testing` | 22.4 |
| `StoryData` | A story's own values, `value<T: Value>(name, init)`, snapshotted by the runner before and after a drive | `waraq_ui::testing` | 22.4 |
| `*Style` structs | A component's `type Style` | the component's family | 1.11 |
| `StyleColor` | A colour a style builder picked from tokens | `waraq_ui::style` | 4.3 |
| `StyleCx` | What `style` and the app colour hooks get | `waraq_ui::style` | 1.5, 4 |
| `Styled` | The `Cx` trait with `resolve`, `resolve_part`, `state()` and `ink()`, all reading step 12's output | `waraq_ui::contract` | 1.5, 4.2 |
| `StyleKey` | The derive-written `'static` key of the instance inputs a style depends on, generic over a generic component's type parameters (one per instantiation) | `waraq_ui::style` | 1.1 |
| `StyleReplacements` | The type-erased, frozen form of `Looks` that `InstallSpec.looks` holds | `waraq_ui::style` | 1.8, 4.4 |
| Sub-node, `SubNode` | An AccessKit node below a component's node, built with `Access::node(part, role)` for parts, cells and content, keyed by `PartRef` | `waraq_ui::runtime::access` | 12.1 |
| Runtime sub-id | An id the runtime derives from a component id through `sub(base, tag)` | `waraq_ui::runtime::memory` | 7.1 |
| `SurfaceKind` | The surface a container or part sits on (`Panel`, `Raised`, `Well`, `Popup`, ...), which picks fill, edge, shadow and ink | `waraq_ui::style` | 5.2 |
| `TextKey`, `Codec` | The key of a text part and the conversion between its text and value | `waraq_ui::primitives` (`TextKey`), waraq-behavior (`Codec`) | 18.2 |
| `TextPos` | A position in an editor's visible lines | waraq-behavior | 18.4 |
| `TextOptions`, `Completer`, `Completion` | A text part's options, and the trait and candidate type of its completion list | `waraq_ui::primitives` (text adapter) | 18.2 |
| `TextOutcome` | A text part's result this pass, with its `TextLayout`, from `cx.text(&key)` | `waraq_ui::primitives` | 18.2 |
| Text parts | `layout`, text outcomes and the editor stream and state, methods of `MeasureCx` and `PartsCx` | `waraq_ui::contract` | 1.5, 18 |
| `TextRun`, `TextLayout` | The one description of UI text, and its laid-out form | `waraq_ui::primitives` | 5.2 |
| `TextureCache` | The one texture path | `waraq_ui::primitives::textures` | 5.5 |
| `ThemeScope` | Another theme definition, mode, contrast or density for a container, everything it shows and the layers opened from it | `waraq_ui::runtime::env` | 2.3 |
| `TitleRow`, `FooterBar` | The layer-5 components library containers show in their header and footer regions | `waraq_ui` title-row and bar families | 16.4 |
| `Tokens` | waraq-theme's resolved semantic token set | waraq-theme | 4.4, 4.5 |
| Token group | A crate-prefixed group of semantic colour and shape tokens for a crate's own concepts | waraq-theme (trait), `waraq_ui::style` (cache) | 4.5 |
| `TokenGroup` | The trait a token group implements | waraq-theme | 4.5 |
| `Tone` | The tone axis of a variant | waraq-theme | 4.4 |
| `Tooltip`, `TooltipSpec` | The one tooltip type, for components (`Common.tooltip`) and parts (`PartBuilder::tooltip`), and its boxed data | `waraq_ui::contract` | 3.4 |
| Trial | One test in an integration binary, registered through the one registration macro | `waraq_ui::testing` | 22.2 |
| `Trigger` | How a popup opens (`Manual`: only through `PopupHandle::open` and the binding) | `waraq_ui::contract` | 15.5 |
| `UiTokens` | The runtime's egui-ready view of one resolved token set | `waraq_ui::style` | 4.5 |
| `Validity<T>` | A binding check's verdict | waraq-behavior | 10.2 |
| `Value` | The bound every value type meets | waraq-behavior | 10.2 |
| `ValueOf<C>` | The value type of component `C`, `<C::Output as Outcome>::Value` | `waraq_ui::contract` | 10.2 |
| Variant | A component's look within its style | waraq-theme | 4.4 |
| Viewport mount | `Mount::Viewport` | `waraq_ui::contract` | 16.2 |
| `ViewportShare` | A fraction of the viewport per axis, the cap of `OverlayFit::ContentCapped` | `waraq_ui::contract` | 15.4 |
| `Wheel` | A component's share of wheel and pinch input after the split rule | waraq-behavior | 8.6 |
| `WheelUnit`, `WheelPhase` | A wheel event's unit and phase, waraq-behavior copies of egui's | waraq-behavior | 8.6 |
| `WindowChrome` | How a window's frame is drawn (OS, custom, none), part of `WindowInfo` | waraq-host (`target`) | 21.1 |
| `WindowInfo` | A window's kind, chrome, state, insets and `active` (OS focus), refreshed in `set_input` | waraq-host (`target`) | 21.1 |
| `WordSet` | The trait a `words!` block writes | the word core (open question 13) | 19.2 |
| `WordSetCx` | The trait on every context with `label()` and `words::<L>()` | `waraq_ui::contract` | 19.2 |
| `words::<L>()` | The `WordSetCx` method that returns the word set `L` | `WordSetCx` method | 19.2 |

