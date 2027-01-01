# SDD survey record (SD0)

Date: 2026-11-22. Target: `adobe/spectrum-design-data`.

## 1. Pinned ref (D-S1)

| Item | Value |
|---|---|
| release tag | `@adobe/spectrum-design-data@3.30.0` (2026-11-21) |
| commit | `c2e368132159b963bd302aae3e8ba903d7fe8aed` |
| codeload tarball sha256 | `1896fc42591e4dfd21955fb960beb8ba57e70da99426b5027178d4ca7f908fd0` |
| `dataset.json` | `specVersion` 1.0.0-draft, `layoutRevision` 4, `requires.cli` 0.60.0 |
| `@adobe/design-data-spec` | 6.4.0 |
| CLI for CI | `design-data-cli@0.61.0` linux-x64, sha256 `0b9244aa6aef8a094c78f47a9970d5b8ea0176ec6986fc55f8aed3684181410a` (matches the release `SHA256SUMS`) |
| `main` | Updated hourly. Pin by the tag's commit sha |

Size: `tokens/` 8 files, 2,738 rows; `components/` 96; `relationships/` 91 files, 6,371 entries; `visuals/` 21; `icons/` 2; `mode-sets/` 3.

## 2. Specifications fetched and findings

Fetched: `manifest.md`, `state-model.md`, `relationship-format.md`, `option-constraints.md`, `cascade.md`, `mode-sets.md`, `token-format.md`, `dataset-layout.md`.

- **Mode sets (3 axes)**: `colorScheme` (light, dark, wireframe), `scale` (desktop, mobile), `contrast` (regular, high).
- **`$ref`**: uuid or conceptId. References are resolved after cascade resolution.
- **Component dimensions**: `tokens/` has no per-component tokens (8 rows have name.component). The binding to components is held by CTRs in `relationships/`. A CTR has `$ref` (a token or another CTR) or `value` (value-owning); value-owning CTRs have `legacyKey` and `scope.options` (`scale`, `size`).
- **State resolution (D-S3)**: resolved per property in 7 steps. Precedence is hover 50, keyboard-focus 60, down 70. `disabled` excludes all interaction states.
- **Option constraints**: `when` / `require` / `severity` in `constraints`. Check rules are SPEC-064 and SPEC-065. 3 components declare them.
- **platform manifest (D-S7)**: required `specVersion`, `foundationVersion`. Token operations are `exclude`, `include`, `overrides[].value`, `overrides[].$ref`. Additions are `tokens`, `components`, `fields`, `guidelines`, `mode-sets`, `relationships`, `visuals`, `platform-extensions`, `implementations` under `extensions/`. Overriding anything but tokens (delete, alias) is not possible.
- **Declaration counts (96 components)**: options 80, accessibility 80 (33 have `role`), anatomy 91, states 41, slots 23, recipe 21, constraints 3.

## 3. Name mapping (79 rows + 5 from §20.14)

Declaration count columns: o=options, s=slots, a=anatomy, st=states, rcp=recipe, rel=relationships.

| contixion | SDD | Declarations | Notes |
|---|---|---|---|
| Accordion | accordion | o10 s3 a12 st3 rcp rel195 |  |
| ActionBar | action-bar | o1 s0 a4 st0 - rel78 |  |
| ActionButton | action-button | o11 s0 a6 st3 rcp rel255 |  |
| ActionGroup | action-group | o11 s1 a1 st0 - rel3 |  |
| ActionMenu | — | — | composition of action-button and menu |
| AlertBanner | alert-banner | o4 s0 a5 st0 - rel45 |  |
| AlertDialog | alert-dialog | o6 s0 a6 st0 - rel44 |  |
| Asset | — | — | Not declared in SDD |
| Avatar | avatar | o4 s0 a4 st1 rcp rel106 |  |
| Badge | badge | o5 s0 a3 st0 rcp rel258 |  |
| Breadcrumbs | breadcrumbs | o6 s1 a6 st4 - rel100 |  |
| ButtonGroup | button-group | o4 s1 a1 st0 - rel2 |  |
| Button | button | o8 s2 a5 st4 rcp rel305 |  |
| Card | card | o3 s0 a6 st7 - rel163 |  |
| Checkbox | checkbox | o7 s0 a6 st3 rcp rel111 |  |
| ClearButton | clear-button | o3 s0 a3 st3 rcp rel27 |  |
| CloseButton | close-button | o3 s0 a3 st3 rcp rel44 |  |
| Coachmark | coach-mark + coach-indicator | o4 s0 a9 st0 - rel57 / o2 s0 a2 st2 - rel17 | 2 declarations |
| ColorArea | color-area | o10 s0 a2 st3 - rel25 |  |
| ColorField | — | — | The text-field family declares no color input |
| ColorHandle | color-handle | o4 s0 a4 st1 - rel30 |  |
| ColorLoupe | color-loupe | o2 s0 a3 st0 - rel19 |  |
| ColorSlider | color-slider | o9 s0 a7 st3 - rel21 |  |
| ColorWheel | color-wheel | o6 s0 a3 st3 - rel18 |  |
| Combobox | combo-box | o14 s0 a13 st5 - rel156 |  |
| ContextualHelp | contextual-help | o6 s0 a6 st1 - rel22 |  |
| Dialog | standard-dialog | o9 s3 a10 st0 - rel38 | standard-dialog. takeover-dialog is a candidate for Modal |
| Divider | divider | o3 s0 a1 st0 rcp rel21 |  |
| Dropzone | drop-zone | o7 s0 a7 st1 - rel57 |  |
| FieldGroup | — | — | form-item and field have other responsibilities |
| FieldLabel | field-label | o7 s0 a3 st0 rcp rel69 |  |
| HelpText | help-text | o5 s0 a3 st0 rcp rel26 |  |
| Icon | — | — | SDD has no icon component |
| IconsUi | — | — | Dataset icons/ui.json (not a component) |
| IconsWorkflow | — | — | Dataset icons/workflow.json (not a component) |
| Icons | — | — | Same as above |
| Iconset | — | — | Same as above |
| IllustratedMessage | illustrated-message | o8 s0 a6 st0 - rel57 |  |
| InfieldButton | in-field-button | o0 s0 a2 st0 - rel25 |  |
| Link | link | o4 s0 a3 st3 rcp rel26 |  |
| Menu | menu | o7 s1 a15 st5 - rel219 |  |
| Meter | meter | o11 s0 a7 st0 rcp rel66 |  |
| Modal | — | — | takeover-dialog is close but declares no full-screen overlay mechanism. Candidate |
| NumberField | number-field | o9 s0 a12 st4 - rel183 |  |
| Overlay | — | — | Not declared in SDD |
| PickerButton | in-field-button | o0 s0 a2 st0 - rel25 | Same declaration as InfieldButton |
| Picker | picker | o14 s0 a13 st4 - rel181 |  |
| Popover | popover | o7 s1 a2 st0 - rel28 |  |
| ProgressBar | progress-bar | o11 s0 a6 st0 rcp rel52 |  |
| ProgressCircle | progress-circle | o6 s0 a2 st0 rcp rel31 |  |
| Radio | radio-button + radio-group | o5 s0 a5 st3 rcp rel102 / o11 s1 a4 st0 - rel0 | Two declarations: radio-button and radio-group |
| Search | search-field | o9 s0 a9 st5 - rel111 |  |
| Sidenav | side-navigation | o2 s1 a10 st3 - rel116 |  |
| Slider | slider | o17 s0 a9 st3 - rel189 |  |
| SplitView | — | — | Not declared in SDD |
| StatusLight | status-light | o3 s0 a3 st0 - rel124 |  |
| Swatch | swatch | o7 s0 a7 st4 rcp rel67 |  |
| Switch | switch | o7 s0 a5 st3 rcp rel152 |  |
| Table | table | o8 s3 a9 st0 - rel273 |  |
| Tabs | tabs | o2 s1 a6 st1 - rel137 |  |
| Tags | tag + tag-group | o9 s0 a6 st3 - rel154 / o4 s1 a5 st0 - rel4 | Overlaps TagGroup on the same declaration |
| TextField | text-field + text-area | o14 s0 a12 st4 - rel171 / o17 s0 a13 st4 - rel165 | Multiline is text-area |
| Thumbnail | thumbnail | o3 s0 a3 st1 rcp rel58 |  |
| Toast | toast | o4 s0 a5 st0 - rel46 |  |
| Tooltip | tooltip | o7 s0 a3 st0 - rel39 |  |
| TopNav | — | — | Not declared in SDD |
| Tray | tray | o1 s0 a5 st0 - rel2 |  |
| Underlay | — | — | Not declared in SDD |
| SwatchGroup | swatch-group | o6 s1 a1 st0 - rel7 |  |
| ScrollView | — | — | Not declared in SDD |
| ScrollBar | — | — | Separate responsibility from scroll-zoom-bar (§7) |
| ToggleButtonGroup | action-group | o11 s1 a1 st0 - rel3 | enableSelection and selectionMode of action-group |
| ActionButtonGroup | action-group | o11 s1 a1 st0 - rel3 | action-group |
| ContextMenu | — | — | menu is content; no invocation mechanism is declared |
| MenuBar | — | — | Not declared in SDD |
| ListView | list-view | o3 s2 a12 st1 - rel80 |  |
| TreeView | tree-view | o7 s1 a11 st7 - rel127 |  |
| RangeSlider | slider | o17 s0 a9 st3 - rel189 | isRange of slider |
| LevelMeter | — | — | Separate from meter (level display) |

The 5 from §20.14:

| contixion | SDD | Notes |
|---|---|---|
| Disclosure | — | accordion (isOpen, isMultiple) is close but does not declare a single item. platform |
| InlineAlert | in-line-alert |  |
| NotificationBadge | — | badge declares no notification count. platform |
| SelectBoxGroup | select-box |  |
| TagGroup | tag-group + tag-field | Overlaps Tags (merge to be decided in SD2) |

19 rows are `—` (candidates for platform declarations; IconsUi, IconsWorkflow, Icons and Iconset are datasets). Coachmark, Radio, Tags and TextField map to several. Several map to one SDD component for action-group (ToggleButtonGroup, ActionButtonGroup, ActionGroup), in-field-button (InfieldButton, PickerButton), slider (Slider, RangeSlider).

## 4. Token resolution rate

249 references (`token` in `spec/*.toml`, `TokenName::*`, `token_by_name("…")`). 241 are in scope, excluding 8 `calc:` expressions.

| Resolution path | Count |
|---|---|
| Token `legacyKey` | 41 |
| CTR `legacyKey` | 133 |
| Old uuid | 67 |
| Unresolved | 0 |

Value comparison (after resolving SDD aliases):

- Dimensions: 214 of 220 numeric rows match. The 6 mismatches:
  - `breadcrumbs-start-edge-to-text` mobile: old 11, SDD 9
  - `meter-default-width` mobile: old 240, SDD 192
  - `tooltip-tip-height` desktop / mobile: old 5 / 6, SDD 4 / 5
  - `tooltip-tip-width` desktop / mobile: old 10 / 12, SDD 8 / 10
- Colors: 51 names × 3 schemes = 153 rows all match.
- Names with deprecated rows in SDD: 93.

<details><summary>Deprecated names</summary>

`action-bar-height`, `action-bar-minimum-width`, `action-bar-top-to-item-counter`, `alert-banner-bottom-to-text`, `alert-banner-minimum-height`, `alert-banner-top-to-text`, `alert-banner-width`, `alert-dialog-maximum-width`, `avatar-size-100`, `avatar-size-200`, `avatar-size-300`, `avatar-size-400`, `avatar-size-50`, `avatar-size-500`, `avatar-size-600`, `avatar-size-700`, `breadcrumbs-height`, `breadcrumbs-height-compact`, `breadcrumbs-start-edge-to-text`, `button-minimum-width-multiplier`, `card-minimum-width`, `checkbox-control-size-extra-large`, `checkbox-control-size-large`, `checkbox-control-size-medium`, `checkbox-control-size-small`, `contextual-help-minimum-width`, `divider-horizontal-minimum-width`, `divider-thickness-large`, `divider-thickness-medium`, `divider-thickness-small`, `divider-vertical-minimum-height`, `drop-zone-border-dash-gap`, `drop-zone-border-dash-length`, `drop-zone-width`, `in-field-button-edge-to-fill-extra-large`, `in-field-button-edge-to-fill-large`, `in-field-button-edge-to-fill-medium`, `in-field-button-edge-to-fill-small`, `list-view-end-edge-to-content`, `list-view-minimum-height`, `list-view-minimum-width`, `meter-default-width`, `meter-minimum-width`, `meter-thickness-extra-large`, `meter-thickness-large`, `meter-thickness-medium`, `meter-thickness-small`, `meter-width`, `progress-bar-minimum-width`, `progress-bar-thickness-extra-large`, `progress-bar-thickness-large`, `progress-bar-thickness-medium`, `progress-bar-thickness-small`, `progress-circle-size-large`, `progress-circle-size-medium`, `progress-circle-size-small`, `radio-button-control-size-extra-large`, `radio-button-control-size-large`, `radio-button-control-size-medium`, `radio-button-control-size-small`, `slider-control-height-extra-large`, `slider-control-height-large`, `slider-control-height-medium`, `slider-control-height-small`, `slider-handle-size-extra-large`, `slider-handle-size-large`, `slider-handle-size-medium`, `slider-handle-size-small`, `slider-track-thickness`, `status-light-dot-size-extra-large`, `status-light-dot-size-large`, `status-light-dot-size-medium`, `status-light-dot-size-small`, `swatch-size-large`, `swatch-size-medium`, `swatch-size-small`, `switch-control-height-extra-large`, `switch-control-height-large`, `switch-control-height-medium`, `switch-control-height-small`, `tab-item-height-medium`, `tab-selection-indicator-thickness`, `table-row-height-extra-large`, `table-row-height-large`, `table-row-height-medium`, `table-row-height-small`, `toast-height`, `toast-maximum-width`, `tooltip-maximum-width`, `tray-top-to-content-area`, `tree-view-level-increment`, `tree-view-minimum-height`, `tree-view-minimum-width`

</details>

`$ref`s in `relationships/` that match neither a uuid nor a conceptId: 29 (27 unique component and `$ref` pairs). These are SDD data defects, to be excluded or reported in SD1:

| component | $ref |
|---|---|
| accordion | `036e6eac-cf81-4563-b4ea-f9610de674a8` |
| accordion | `071af591-5387-4a04-b00a-3451bb1f102d` |
| accordion | `13a9d984-2e46-4319-a466-d59fce44fef3` |
| accordion | `346cdddd-d063-42bf-960a-c38e5cdcf862` |
| accordion | `3f045028-2598-426a-91bd-443549a4c5f1` |
| accordion | `9a60996d-f55e-47b5-a966-a10e297e4bd7` |
| accordion | `bbaac303-b17e-48d5-8cad-9342c51d5c80` |
| accordion | `dd578daf-93a2-48f0-9df2-e67095cf5d7a` |
| avatar-group | `3c458169-051a-473d-9b68-af84803a74e6` |
| avatar-group | `6f799e9e-1e37-4d9d-b88d-3969ca707213` |
| avatar-group | `88990423-8f5c-486b-9c7d-969db3d82cbb` |
| avatar-group | `ad82e875-4243-4665-93b9-91aef258b164` |
| avatar-group | `b05bc8a7-3937-4e31-97eb-4514bdb31f9f` |
| avatar-group | `bf2b8540-8b70-4c36-8e02-7deeb66d532e` |
| avatar-group | `f1ebef6a-9cf7-4aa6-9dcf-2bfd6387a97e` |
| breadcrumbs | `5b042e52-ddce-4e17-84c0-faf86049a945` |
| breadcrumbs | `c5749cb5-6950-4aef-80f0-8445451370a7` |
| contextual-help | `0e01bc71-96bf-47d2-969a-2cd7f64b4cf6` |
| contextual-help | `94426161-4c49-4a84-b362-bc7fe0ec05d7` |
| drop-zone | `22f5b08c-2b86-447d-be0b-ed03841dbcfb` |
| drop-zone | `5a575423-6129-4fcf-93f0-d3eb44096dd5` |
| drop-zone | `d873db87-9e50-4aef-a9ee-b3b7da6bb44f` |
| illustrated-message | `44509721-b85a-4c57-8850-d52322e0afef` |
| illustrated-message | `83e747ed-01c0-484c-9c89-53bd77e4d2c8` |
| illustrated-message | `ba5544ad-9362-4b55-ba0a-fa4944ca31ca` |
| side-navigation | `50359a00-5714-4f4f-accc-b9debc6de08f` |
| side-navigation | `e09f8f4b-9384-49ad-88e9-f8b3fc966b1e` |

## 5. Icon coverage

- 11 SDD `icons/ui` icons: add, arrow, asterisk, checkmark, chevron, corner-triangle, cross, dash, drag-handle, gripper, link-out. The T-I8 count changes from 49 to 11.
- 9 SDD `icons/workflow` icons: add, alert-triangle, cancel, delete, edit, search, settings, slash, user. 8 names match the 393 `IconName`s. `slash` is only in SDD.
- `add` is in both ui and workflow, so `IconName` is qualified by set.
- 20 `IconName`s in use: 6 names match (Add, AlertTriangle, Checkmark, Edit, Search, Settings), 4 candidates (Close↔cross, ChevronDown / ChevronRight / ChevronUp↔chevron; shapes not compared), 10 without a counterpart (InfoCircle, Copy, AlertDiamond, Paste, More, HelpCircle, Folder, File, Cut, CheckmarkCircle).
- Covered by exception E1 (workflow icons not in SDD): 385.

<details><summary>Icons covered by E1</summary>

`ABC`, `Accessibility`, `AddCircle`, `AddContent`, `AlertDiamond`, `AlignBottom`, `AlignCenter`, `AlignLeft`, `AlignMiddle`, `AlignRight`, `AlignTop`, `Animation`, `AnimationNo`, `App`, `Apps`, `AppsAll`, `Archive`, `ArrowHeadTool`, `Artboard`, `AspectRatio`, `Asset`, `Attach`, `AudioWave`, `AutoSelectSubject`, `Background`, `BadgeVerified`, `Bell`, `BellRotated`, `BetaApp`, `Binoculars`, `Blur`, `Bookmark`, `Brand`, `Briefcase`, `BrightnessContrast`, `Brush`, `Bug`, `Building`, `Buildings`, `CCLibrary`, `Calendar`, `CalendarAdd`, `CalendarDay`, `CalendarEdit`, `CalendarWeek`, `CallCenter`, `Camera`, `CameraProperties`, `Channel`, `ChartBarVert`, `ChartPie`, `ChartTrend`, `Chat`, `CheckBox`, `Checkmark`, `CheckmarkCircle`, `ChevronDoubleLeft`, `ChevronDoubleRight`, `ChevronDown`, `ChevronLeft`, `ChevronRight`, `ChevronUp`, `Circle`, `Clock`, `ClockPending`, `Close`, `CloseCaptions`, `CloseCircle`, `Cloud`, `CloudStateDisconnected`, `CloudStateError`, `CloudStateInProgress`, `CloudStateOnline`, `CloudStatePaused`, `CloudStatePending`, `CloudStateSlowConnection`, `Code`, `Collection`, `Color`, `ColorFill`, `ColorHarmony`, `Comment`, `CommentCheckmark`, `CommentHide`, `CommentRemove`, `CommentShow`, `CommentText`, `Community`, `Compare`, `ContextualTaskBar`, `Contrast`, `Copy`, `CornerRadius`, `CornerRadiusBottomLeft`, `CornerRadiusBottomRight`, `CornerRadiusEach`, `CornerRadiusTopLeft`, `CornerRadiusTopRight`, `Crop`, `CropRotate`, `CursorClick`, `Cut`, `Data`, `DataAdd`, `DataRefresh`, `DataSettings`, `DataUpload`, `DeviceAll`, `DeviceDesktop`, `DeviceDesktopMobile`, `DeviceLaptop`, `DeviceMobile`, `DeviceMultiscreen`, `DevicePhone`, `DeviceTablet`, `DirectSelect`, `Discover`, `DistributeBottomEdge`, `DistributeHorizontalCenter`, `DistributeLeftEdge`, `DistributeRightEdge`, `DistributeSpaceHorizontally`, `DistributeSpaceVertically`, `DistributeTopEdge`, `DistributeVerticalCenter`, `Download`, `Draw`, `Duplicate`, `EditNo`, `Education`, `EffectBorder`, `Effects`, `Email`, `Emoji`, `Enterprise`, `Erase`, `Export`, `ExportTo`, `Exposure`, `Eyedropper`, `Feedback`, `File`, `FileAdd`, `FileConvert`, `FileText`, `FileUser`, `Files`, `Filmstrip`, `Filter`, `Filters`, `FindAndReplace`, `Flag`, `FlipHorizontal`, `FlipVertical`, `Folder`, `FolderAdd`, `FolderBreadcrumb`, `FolderClock`, `FolderMoveTo`, `FolderOpen`, `FolderSearch`, `FontPicker`, `FullScreen`, `FullScreenExit`, `Gift`, `GlobeGrid`, `Gradient`, `GradientHorizontal`, `GradientRadial`, `GridTypeDots`, `GridTypeLines`, `GridsAndRulers`, `Group`, `GroupNo`, `Hand`, `Heart`, `HeartFilled`, `HelpCircle`, `History`, `Home`, `Image`, `ImageAdd`, `ImageBackgroundRemove`, `Images`, `Import`, `InfoCircle`, `Interaction`, `Invert`, `Invite`, `Key`, `Keyboard`, `LassoSelect`, `Layers`, `Layout`, `Leave`, `Lightbulb`, `Lighten`, `Line`, `LineHeight`, `Link`, `LinkVertical`, `ListBulleted`, `ListMultiSelect`, `ListNumbered`, `Location`, `Lock`, `LockOpen`, `Logo`, `MagicWand`, `Market`, `Mask`, `MaskDisable`, `Maximize`, `Mention`, `MenuHamburger`, `Microphone`, `MicrophoneOff`, `Minimize`, `More`, `Move`, `MovieCamera`, `MusicNote`, `NamingOrder`, `New`, `Nudge`, `OpenIn`, `Order`, `OrderBottom`, `OrderOneDown`, `OrderOneUp`, `OrderTop`, `OrientationLandscape`, `OrientationPortrait`, `Paste`, `Path`, `Pattern`, `Pause`, `PauseCircle`, `PenBrush`, `People`, `PeopleGroup`, `Percentage`, `PinOff`, `PinOn`, `Play`, `Plugin`, `PluginGear`, `Polygon3`, `Polygon4`, `Polygon5`, `Polygon6`, `Preview`, `Print`, `Project`, `ProjectAddInto`, `ProjectCreate`, `Promote`, `Prompt`, `Properties`, `Prototyping`, `Publish`, `PublishNo`, `RadioButton`, `RectangleHoriz`, `Redo`, `Refresh`, `RemoveCircle`, `Rename`, `Replace`, `ReportAbuse`, `Resize`, `Revert`, `ReviewLink`, `Ribbon`, `RocketQuickActions`, `RotateCCW`, `RotateCW`, `RotateOrientation`, `Ruler`, `Saturation`, `SaveFloppy`, `Select`, `SelectAllItems`, `SelectAndMove`, `SelectMulti`, `SelectNo`, `SelectNone`, `SelectRectangle`, `Send`, `Shapes`, `Share`, `ShareAndroid`, `ShoppingCart`, `Shuffle`, `Similar`, `Slideshow`, `SlowConnectionCircle`, `SocialNetwork`, `Sort`, `SortDown`, `SortUp`, `SpeedFast`, `StampClone`, `Star`, `StarFilled`, `StepBackward`, `StepForward`, `StickyNote`, `StrokeDotted`, `StrokeSolid`, `StrokeWidth`, `Switch`, `SwitchVertical`, `Table`, `Tag`, `Target`, `Temperature`, `Template`, `Text`, `TextAdd`, `TextAlignCenter`, `TextAlignJustify`, `TextAlignJustifyLastCenter`, `TextAlignJustifyLastLeft`, `TextAlignJustifyLastRight`, `TextAlignLeft`, `TextAlignRight`, `TextBold`, `TextCapsAll`, `TextCapsSmall`, `TextHighlight`, `TextIncrease`, `TextItalic`, `TextNumbers`, `TextParagraph`, `TextReplaceComment`, `TextSize`, `TextStrikethrough`, `TextSubscript`, `TextSuperscript`, `TextUnderline`, `TextVariableFontSettings`, `ThumbDown`, `ThumbUp`, `Toggle`, `Tools`, `TouchOneFingerSwipeLeftRight`, `Transcript`, `TransformDistort`, `TransformGeneric`, `TransformPerspective`, `TransformSkew`, `TransformWarp`, `Translate`, `Tutorials`, `Undo`, `Unlink`, `UnlinkHoriz`, `UnlinkVertical`, `Upload`, `UploadToCloud`, `UserAdd`, `UserAvatar`, `UserAvatarCursor`, `UserEdit`, `UserFollowing`, `UserGroup`, `UserLock`, `UserSettings`, `UsersLock`, `VectorDraw`, `Video`, `ViewGrid`, `ViewGridFluid`, `ViewList`, `ViewTransparency`, `Visibility`, `VisibilityOff`, `VolumeOff`, `VolumeOne`, `VolumeTwo`, `WebNavBar`, `WebPage`, `ZoomIn`, `ZoomOut`

</details>

## 6. SDK/CLI decision (D-S6)

| Condition | Result |
|---|---|
| (1) Available from crates.io or by git sha | crates.io has no `design-data-cli`, `-core`, `-tui`, `-wasm` (404). A git sha works |
| (2) `cargo deny` and dependency graph | Not run (toolchain setup skipped). The default features of core pull in `redb`, `rmp-serde`, `jsonschema/resolve-http` , and `fetch` pulls in `reqwest`, `tokio` |
| (3) Apache-2.0 | Yes |
| (4) Resilience to 0.x churn | Not met. core stays at 0.1.0, CLI at 0.61.0; versions give no signal of core API changes |

Decision: **the D-S6 alternative**. Do not depend on the SDK. Use the CLI in CI only, pinning version and sha256. The `cargo install design-data-cli` in the release notes does not match reality.

CLI check (0.61.0): `validate-dataset` (with `--spec-schemas`) gives `valid: true`, 0 errors, 1,100 warnings (SPEC-050 456, SPEC-058 317, SPEC-009 227, SPEC-091 61, SPEC-043 25, SPEC-046 8, SPEC-042 5, SPEC-092 1). `dump-legacy-keys`, `resolve`, `export`, `render`, `diff`, `query` are available.

Consequence: SD1 will finalize splitting D-S2 Layer 1 validation between typed serde deserialization in `build.rs` (`deny_unknown_fields`) and `validate-dataset` in CI.

## 7. Responsibility of `scroll-zoom-bar` (S10)

- SDD declaration: options `size` (s, m, l), `orientation`, `hideTrack`, `hideHandles`, `scaleDown`, `isDetached`. states are hover, keyboard-focus. anatomy 0, relationships 0, tokens containing `scroll` 0.
- Decision: ScrollView and ScrollBar keep their platform declarations (SDD declares no counterpart). `scroll-zoom-bar` is a separate component implemented in P6 (§23.4), with dimensions from platform extension tokens (D-S9). It does not replace ScrollBar.

## 8. Corrections to PLAN

| Item | Correction |
|---|---|
| D-S1 | Add `relationships/` and `design-data-spec/schemas/` to the imported files |
| D-S2 | Mode sets have 3 axes (add `contrast`) |
| S6 | 11 ui, 9 workflow |
| S8 | design-data-spec is 6.4.0. No published crate |
| S11 | RangeSlider maps to `slider`; ToggleButtonGroup and ActionButtonGroup to `action-group` |
| §22.4 | 41 of 96 components declare states, 21 of 96 a recipe |
| T-I8 | Count 49 → 11 |

## 9. Reproduction

1. Fetch the tarball: `https://codeload.github.com/adobe/spectrum-design-data/tar.gz/c2e368132159b963bd302aae3e8ba903d7fe8aed`
2. Fetch the CLI: `https://github.com/adobe/spectrum-design-data/releases/download/design-data-cli%400.61.0/design-data-linux-x64` (check the sha256 against `SHA256SUMS`)
3. `design-data validate-dataset packages/design-data --spec-schemas packages/design-data-spec/schemas --format json`
4. `design-data export packages/design-data/tokens --mode-sets-path packages/design-data/mode-sets --color-scheme <s> --scale <s> --format json`
