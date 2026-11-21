# SDD 調査記録 (SD0)

実施日: 2026-11-22。対象: `adobe/spectrum-design-data`。

## 1. 固定 ref (D-S1)

| 項目 | 値 |
|---|---|
| release tag | `@adobe/spectrum-design-data@3.30.0` (2026-11-21) |
| commit | `c2e368132159b963bd302aae3e8ba903d7fe8aed` |
| codeload tarball sha256 | `1896fc42591e4dfd21955fb960beb8ba57e70da99426b5027178d4ca7f908fd0` |
| `dataset.json` | `specVersion` 1.0.0-draft, `layoutRevision` 4, `requires.cli` 0.60.0 |
| `@adobe/design-data-spec` | 6.4.0 |
| CI 用 CLI | `design-data-cli@0.61.0` linux-x64, sha256 `0b9244aa6aef8a094c78f47a9970d5b8ea0176ec6986fc55f8aed3684181410a` (リリースの `SHA256SUMS` と一致) |
| `main` | 時間単位で更新。固定には tag の commit sha を使う |

規模: `tokens/` 8 ファイル 2,738 行、`components/` 96、`relationships/` 91 ファイル 6,371 件、`visuals/` 21、`icons/` 2、`mode-sets/` 3。

## 2. 取得した仕様と確定事項

取得: `manifest.md`, `state-model.md`, `relationship-format.md`, `option-constraints.md`, `cascade.md`, `mode-sets.md`, `token-format.md`, `dataset-layout.md`。

- **モードセット (3 軸)**: `colorScheme` (light, dark, wireframe), `scale` (desktop, mobile), `contrast` (regular, high)。
- **`$ref`**: uuid または conceptId。cascade 解決後に参照を解決する。
- **部品寸法**: 部品別トークンは `tokens/` に無い (name.component を持つ行は 8)。部品への結び付きは `relationships/` の CTR が持つ。CTR は `$ref` (トークンまたは別 CTR) または `value` (値所有) を持ち、値所有 CTR は `legacyKey` と `scope.options` (`scale`, `size`) を持つ。
- **状態の解決 (D-S3)**: プロパティ単位に 7 段階で解決する。優先度は hover 50, keyboard-focus 60, down 70。`disabled` は interaction 状態をすべて除外する。
- **option 制約**: `constraints` の `when` / `require` / `severity`。検査規則は SPEC-064, SPEC-065。宣言を持つ部品は 3 件。
- **platform manifest (D-S7)**: 必須 `specVersion`, `foundationVersion`。トークン操作は `exclude`, `include`, `overrides[].value`, `overrides[].$ref`。追加は `extensions/` 配下の `tokens`, `components`, `fields`, `guidelines`, `mode-sets`, `relationships`, `visuals`, `platform-extensions`, `implementations`。トークン以外の上書き (削除, 別名) は不可。
- **宣言量 (96 部品)**: options 80, accessibility 80 (`role` を持つのは 33), anatomy 91, states 41, slots 23, recipe 21, constraints 3。

## 3. 名称対応表 (79 行 + §20.14 の 5 件)

宣言量の列: o=options, s=slots, a=anatomy, st=states, rcp=recipe, rel=relationships。

| contixion | SDD | 宣言量 | 備考 |
|---|---|---|---|
| Accordion | accordion | o10 s3 a12 st3 rcp rel195 |  |
| ActionBar | action-bar | o1 s0 a4 st0 - rel78 |  |
| ActionButton | action-button | o11 s0 a6 st3 rcp rel255 |  |
| ActionGroup | action-group | o11 s1 a1 st0 - rel3 |  |
| ActionMenu | — | — | action-button + menu の合成 |
| AlertBanner | alert-banner | o4 s0 a5 st0 - rel45 |  |
| AlertDialog | alert-dialog | o6 s0 a6 st0 - rel44 |  |
| Asset | — | — | SDD に宣言なし |
| Avatar | avatar | o4 s0 a4 st1 rcp rel106 |  |
| Badge | badge | o5 s0 a3 st0 rcp rel258 |  |
| Breadcrumbs | breadcrumbs | o6 s1 a6 st4 - rel100 |  |
| ButtonGroup | button-group | o4 s1 a1 st0 - rel2 |  |
| Button | button | o8 s2 a5 st4 rcp rel305 |  |
| Card | card | o3 s0 a6 st7 - rel163 |  |
| Checkbox | checkbox | o7 s0 a6 st3 rcp rel111 |  |
| ClearButton | clear-button | o3 s0 a3 st3 rcp rel27 |  |
| CloseButton | close-button | o3 s0 a3 st3 rcp rel44 |  |
| Coachmark | coach-mark + coach-indicator | o4 s0 a9 st0 - rel57 / o2 s0 a2 st2 - rel17 | 2 宣言 |
| ColorArea | color-area | o10 s0 a2 st3 - rel25 |  |
| ColorField | — | — | text-field 系は色入力を宣言しない |
| ColorHandle | color-handle | o4 s0 a4 st1 - rel30 |  |
| ColorLoupe | color-loupe | o2 s0 a3 st0 - rel19 |  |
| ColorSlider | color-slider | o9 s0 a7 st3 - rel21 |  |
| ColorWheel | color-wheel | o6 s0 a3 st3 - rel18 |  |
| Combobox | combo-box | o14 s0 a13 st5 - rel156 |  |
| ContextualHelp | contextual-help | o6 s0 a6 st1 - rel22 |  |
| Dialog | standard-dialog | o9 s3 a10 st0 - rel38 | standard-dialog。takeover-dialog は Modal 側の候補 |
| Divider | divider | o3 s0 a1 st0 rcp rel21 |  |
| Dropzone | drop-zone | o7 s0 a7 st1 - rel57 |  |
| FieldGroup | — | — | form-item, field は別責務 |
| FieldLabel | field-label | o7 s0 a3 st0 rcp rel69 |  |
| HelpText | help-text | o5 s0 a3 st0 rcp rel26 |  |
| Icon | — | — | SDD に icon 部品なし |
| IconsUi | — | — | データセット icons/ui.json (部品ではない) |
| IconsWorkflow | — | — | データセット icons/workflow.json (部品ではない) |
| Icons | — | — | 同上 |
| Iconset | — | — | 同上 |
| IllustratedMessage | illustrated-message | o8 s0 a6 st0 - rel57 |  |
| InfieldButton | in-field-button | o0 s0 a2 st0 - rel25 |  |
| Link | link | o4 s0 a3 st3 rcp rel26 |  |
| Menu | menu | o7 s1 a15 st5 - rel219 |  |
| Meter | meter | o11 s0 a7 st0 rcp rel66 |  |
| Modal | — | — | takeover-dialog が近いが全画面覆いの機構を宣言しない。候補 |
| NumberField | number-field | o9 s0 a12 st4 - rel183 |  |
| Overlay | — | — | SDD に宣言なし |
| PickerButton | in-field-button | o0 s0 a2 st0 - rel25 | InfieldButton と同一宣言 |
| Picker | picker | o14 s0 a13 st4 - rel181 |  |
| Popover | popover | o7 s1 a2 st0 - rel28 |  |
| ProgressBar | progress-bar | o11 s0 a6 st0 rcp rel52 |  |
| ProgressCircle | progress-circle | o6 s0 a2 st0 rcp rel31 |  |
| Radio | radio-button + radio-group | o5 s0 a5 st3 rcp rel102 / o11 s1 a4 st0 - rel0 | radio-button と radio-group の 2 宣言 |
| Search | search-field | o9 s0 a9 st5 - rel111 |  |
| Sidenav | side-navigation | o2 s1 a10 st3 - rel116 |  |
| Slider | slider | o17 s0 a9 st3 - rel189 |  |
| SplitView | — | — | SDD に宣言なし |
| StatusLight | status-light | o3 s0 a3 st0 - rel124 |  |
| Swatch | swatch | o7 s0 a7 st4 rcp rel67 |  |
| Switch | switch | o7 s0 a5 st3 rcp rel152 |  |
| Table | table | o8 s3 a9 st0 - rel273 |  |
| Tabs | tabs | o2 s1 a6 st1 - rel137 |  |
| Tags | tag + tag-group | o9 s0 a6 st3 - rel154 / o4 s1 a5 st0 - rel4 | TagGroup と同一宣言に重複 |
| TextField | text-field + text-area | o14 s0 a12 st4 - rel171 / o17 s0 a13 st4 - rel165 | 複数行は text-area |
| Thumbnail | thumbnail | o3 s0 a3 st1 rcp rel58 |  |
| Toast | toast | o4 s0 a5 st0 - rel46 |  |
| Tooltip | tooltip | o7 s0 a3 st0 - rel39 |  |
| TopNav | — | — | SDD に宣言なし |
| Tray | tray | o1 s0 a5 st0 - rel2 |  |
| Underlay | — | — | SDD に宣言なし |
| SwatchGroup | swatch-group | o6 s1 a1 st0 - rel7 |  |
| ScrollView | — | — | SDD に宣言なし |
| ScrollBar | — | — | scroll-zoom-bar とは別責務 (§7) |
| ToggleButtonGroup | action-group | o11 s1 a1 st0 - rel3 | action-group の enableSelection, selectionMode |
| ActionButtonGroup | action-group | o11 s1 a1 st0 - rel3 | action-group |
| ContextMenu | — | — | menu は内容。起動機構は宣言なし |
| MenuBar | — | — | SDD に宣言なし |
| ListView | list-view | o3 s2 a12 st1 - rel80 |  |
| TreeView | tree-view | o7 s1 a11 st7 - rel127 |  |
| RangeSlider | slider | o17 s0 a9 st3 - rel189 | slider の isRange |
| LevelMeter | — | — | meter とは別 (段階表示) |

§20.14 の 5 件:

| contixion | SDD | 備考 |
|---|---|---|
| Disclosure | — | accordion (isOpen, isMultiple) が近いが 1 項目の宣言ではない。platform |
| InlineAlert | in-line-alert |  |
| NotificationBadge | — | badge は通知数の宣言を持たない。platform |
| SelectBoxGroup | select-box |  |
| TagGroup | tag-group + tag-field | Tags と重複 (SD2 で統合を判断) |

`—` は 19 行 (platform 宣言の候補。IconsUi, IconsWorkflow, Icons, Iconset はデータセット)。複数対応は Coachmark, Radio, Tags, TextField。同一 SDD 部品への複数対応は action-group (ToggleButtonGroup, ActionButtonGroup, ActionGroup)、in-field-button (InfieldButton, PickerButton)、slider (Slider, RangeSlider)。

## 4. トークン解決率

参照 249 件 (`spec/*.toml` の `token`, `TokenName::*`, `token_by_name("…")`)。`calc:` 式 8 件を除く 241 件が対象。

| 解決経路 | 件数 |
|---|---|
| トークンの `legacyKey` | 41 |
| CTR の `legacyKey` | 133 |
| 旧 uuid | 67 |
| 未解決 | 0 |

値の照合 (SDD の alias を解決して比較):

- 寸法: 数値 220 行中 214 行が一致。不一致 6 行:
  - `breadcrumbs-start-edge-to-text` mobile: 旧 11, SDD 9
  - `meter-default-width` mobile: 旧 240, SDD 192
  - `tooltip-tip-height` desktop / mobile: 旧 5 / 6, SDD 4 / 5
  - `tooltip-tip-width` desktop / mobile: 旧 10 / 12, SDD 8 / 10
- 色: 51 名 × 3 スキーム = 153 行が全件一致。
- SDD 側で deprecated の行を持つ名前: 93 件。

<details><summary>deprecated の名前</summary>

`action-bar-height`, `action-bar-minimum-width`, `action-bar-top-to-item-counter`, `alert-banner-bottom-to-text`, `alert-banner-minimum-height`, `alert-banner-top-to-text`, `alert-banner-width`, `alert-dialog-maximum-width`, `avatar-size-100`, `avatar-size-200`, `avatar-size-300`, `avatar-size-400`, `avatar-size-50`, `avatar-size-500`, `avatar-size-600`, `avatar-size-700`, `breadcrumbs-height`, `breadcrumbs-height-compact`, `breadcrumbs-start-edge-to-text`, `button-minimum-width-multiplier`, `card-minimum-width`, `checkbox-control-size-extra-large`, `checkbox-control-size-large`, `checkbox-control-size-medium`, `checkbox-control-size-small`, `contextual-help-minimum-width`, `divider-horizontal-minimum-width`, `divider-thickness-large`, `divider-thickness-medium`, `divider-thickness-small`, `divider-vertical-minimum-height`, `drop-zone-border-dash-gap`, `drop-zone-border-dash-length`, `drop-zone-width`, `in-field-button-edge-to-fill-extra-large`, `in-field-button-edge-to-fill-large`, `in-field-button-edge-to-fill-medium`, `in-field-button-edge-to-fill-small`, `list-view-end-edge-to-content`, `list-view-minimum-height`, `list-view-minimum-width`, `meter-default-width`, `meter-minimum-width`, `meter-thickness-extra-large`, `meter-thickness-large`, `meter-thickness-medium`, `meter-thickness-small`, `meter-width`, `progress-bar-minimum-width`, `progress-bar-thickness-extra-large`, `progress-bar-thickness-large`, `progress-bar-thickness-medium`, `progress-bar-thickness-small`, `progress-circle-size-large`, `progress-circle-size-medium`, `progress-circle-size-small`, `radio-button-control-size-extra-large`, `radio-button-control-size-large`, `radio-button-control-size-medium`, `radio-button-control-size-small`, `slider-control-height-extra-large`, `slider-control-height-large`, `slider-control-height-medium`, `slider-control-height-small`, `slider-handle-size-extra-large`, `slider-handle-size-large`, `slider-handle-size-medium`, `slider-handle-size-small`, `slider-track-thickness`, `status-light-dot-size-extra-large`, `status-light-dot-size-large`, `status-light-dot-size-medium`, `status-light-dot-size-small`, `swatch-size-large`, `swatch-size-medium`, `swatch-size-small`, `switch-control-height-extra-large`, `switch-control-height-large`, `switch-control-height-medium`, `switch-control-height-small`, `tab-item-height-medium`, `tab-selection-indicator-thickness`, `table-row-height-extra-large`, `table-row-height-large`, `table-row-height-medium`, `table-row-height-small`, `toast-height`, `toast-maximum-width`, `tooltip-maximum-width`, `tray-top-to-content-area`, `tree-view-level-increment`, `tree-view-minimum-height`, `tree-view-minimum-width`

</details>

`relationships/` の `$ref` のうち uuid, conceptId のどちらにも一致しないもの: 29 件 (component と `$ref` の一意な組は 27) (SDD データの欠陥。SD1 の取り込みで除外または報告):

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

## 5. アイコン充足率

- SDD `icons/ui` 11 件: add, arrow, asterisk, checkmark, chevron, corner-triangle, cross, dash, drag-handle, gripper, link-out。T-I8 の件数は 49 から 11 に変わる。
- SDD `icons/workflow` 9 件: add, alert-triangle, cancel, delete, edit, search, settings, slash, user。`IconName` 393 件と名前が一致するのは 8 件。`slash` は SDD のみ。
- `add` は ui と workflow の両方にあるため、`IconName` はセットで修飾する。
- 使用中の `IconName` 20 件: 名前一致 6 (Add, AlertTriangle, Checkmark, Edit, Search, Settings), 候補 4 (Close↔cross, ChevronDown / ChevronRight / ChevronUp↔chevron。形状未照合), 対応なし 10 (InfoCircle, Copy, AlertDiamond, Paste, More, HelpCircle, Folder, File, Cut, CheckmarkCircle)。
- 例外 E1 の対象 (workflow で SDD に無い): 385 件。

<details><summary>E1 対象の一覧</summary>

`ABC`, `Accessibility`, `AddCircle`, `AddContent`, `AlertDiamond`, `AlignBottom`, `AlignCenter`, `AlignLeft`, `AlignMiddle`, `AlignRight`, `AlignTop`, `Animation`, `AnimationNo`, `App`, `Apps`, `AppsAll`, `Archive`, `ArrowHeadTool`, `Artboard`, `AspectRatio`, `Asset`, `Attach`, `AudioWave`, `AutoSelectSubject`, `Background`, `BadgeVerified`, `Bell`, `BellRotated`, `BetaApp`, `Binoculars`, `Blur`, `Bookmark`, `Brand`, `Briefcase`, `BrightnessContrast`, `Brush`, `Bug`, `Building`, `Buildings`, `CCLibrary`, `Calendar`, `CalendarAdd`, `CalendarDay`, `CalendarEdit`, `CalendarWeek`, `CallCenter`, `Camera`, `CameraProperties`, `Channel`, `ChartBarVert`, `ChartPie`, `ChartTrend`, `Chat`, `CheckBox`, `Checkmark`, `CheckmarkCircle`, `ChevronDoubleLeft`, `ChevronDoubleRight`, `ChevronDown`, `ChevronLeft`, `ChevronRight`, `ChevronUp`, `Circle`, `Clock`, `ClockPending`, `Close`, `CloseCaptions`, `CloseCircle`, `Cloud`, `CloudStateDisconnected`, `CloudStateError`, `CloudStateInProgress`, `CloudStateOnline`, `CloudStatePaused`, `CloudStatePending`, `CloudStateSlowConnection`, `Code`, `Collection`, `Color`, `ColorFill`, `ColorHarmony`, `Comment`, `CommentCheckmark`, `CommentHide`, `CommentRemove`, `CommentShow`, `CommentText`, `Community`, `Compare`, `ContextualTaskBar`, `Contrast`, `Copy`, `CornerRadius`, `CornerRadiusBottomLeft`, `CornerRadiusBottomRight`, `CornerRadiusEach`, `CornerRadiusTopLeft`, `CornerRadiusTopRight`, `Crop`, `CropRotate`, `CursorClick`, `Cut`, `Data`, `DataAdd`, `DataRefresh`, `DataSettings`, `DataUpload`, `DeviceAll`, `DeviceDesktop`, `DeviceDesktopMobile`, `DeviceLaptop`, `DeviceMobile`, `DeviceMultiscreen`, `DevicePhone`, `DeviceTablet`, `DirectSelect`, `Discover`, `DistributeBottomEdge`, `DistributeHorizontalCenter`, `DistributeLeftEdge`, `DistributeRightEdge`, `DistributeSpaceHorizontally`, `DistributeSpaceVertically`, `DistributeTopEdge`, `DistributeVerticalCenter`, `Download`, `Draw`, `Duplicate`, `EditNo`, `Education`, `EffectBorder`, `Effects`, `Email`, `Emoji`, `Enterprise`, `Erase`, `Export`, `ExportTo`, `Exposure`, `Eyedropper`, `Feedback`, `File`, `FileAdd`, `FileConvert`, `FileText`, `FileUser`, `Files`, `Filmstrip`, `Filter`, `Filters`, `FindAndReplace`, `Flag`, `FlipHorizontal`, `FlipVertical`, `Folder`, `FolderAdd`, `FolderBreadcrumb`, `FolderClock`, `FolderMoveTo`, `FolderOpen`, `FolderSearch`, `FontPicker`, `FullScreen`, `FullScreenExit`, `Gift`, `GlobeGrid`, `Gradient`, `GradientHorizontal`, `GradientRadial`, `GridTypeDots`, `GridTypeLines`, `GridsAndRulers`, `Group`, `GroupNo`, `Hand`, `Heart`, `HeartFilled`, `HelpCircle`, `History`, `Home`, `Image`, `ImageAdd`, `ImageBackgroundRemove`, `Images`, `Import`, `InfoCircle`, `Interaction`, `Invert`, `Invite`, `Key`, `Keyboard`, `LassoSelect`, `Layers`, `Layout`, `Leave`, `Lightbulb`, `Lighten`, `Line`, `LineHeight`, `Link`, `LinkVertical`, `ListBulleted`, `ListMultiSelect`, `ListNumbered`, `Location`, `Lock`, `LockOpen`, `Logo`, `MagicWand`, `Market`, `Mask`, `MaskDisable`, `Maximize`, `Mention`, `MenuHamburger`, `Microphone`, `MicrophoneOff`, `Minimize`, `More`, `Move`, `MovieCamera`, `MusicNote`, `NamingOrder`, `New`, `Nudge`, `OpenIn`, `Order`, `OrderBottom`, `OrderOneDown`, `OrderOneUp`, `OrderTop`, `OrientationLandscape`, `OrientationPortrait`, `Paste`, `Path`, `Pattern`, `Pause`, `PauseCircle`, `PenBrush`, `People`, `PeopleGroup`, `Percentage`, `PinOff`, `PinOn`, `Play`, `Plugin`, `PluginGear`, `Polygon3`, `Polygon4`, `Polygon5`, `Polygon6`, `Preview`, `Print`, `Project`, `ProjectAddInto`, `ProjectCreate`, `Promote`, `Prompt`, `Properties`, `Prototyping`, `Publish`, `PublishNo`, `RadioButton`, `RectangleHoriz`, `Redo`, `Refresh`, `RemoveCircle`, `Rename`, `Replace`, `ReportAbuse`, `Resize`, `Revert`, `ReviewLink`, `Ribbon`, `RocketQuickActions`, `RotateCCW`, `RotateCW`, `RotateOrientation`, `Ruler`, `Saturation`, `SaveFloppy`, `Select`, `SelectAllItems`, `SelectAndMove`, `SelectMulti`, `SelectNo`, `SelectNone`, `SelectRectangle`, `Send`, `Shapes`, `Share`, `ShareAndroid`, `ShoppingCart`, `Shuffle`, `Similar`, `Slideshow`, `SlowConnectionCircle`, `SocialNetwork`, `Sort`, `SortDown`, `SortUp`, `SpeedFast`, `StampClone`, `Star`, `StarFilled`, `StepBackward`, `StepForward`, `StickyNote`, `StrokeDotted`, `StrokeSolid`, `StrokeWidth`, `Switch`, `SwitchVertical`, `Table`, `Tag`, `Target`, `Temperature`, `Template`, `Text`, `TextAdd`, `TextAlignCenter`, `TextAlignJustify`, `TextAlignJustifyLastCenter`, `TextAlignJustifyLastLeft`, `TextAlignJustifyLastRight`, `TextAlignLeft`, `TextAlignRight`, `TextBold`, `TextCapsAll`, `TextCapsSmall`, `TextHighlight`, `TextIncrease`, `TextItalic`, `TextNumbers`, `TextParagraph`, `TextReplaceComment`, `TextSize`, `TextStrikethrough`, `TextSubscript`, `TextSuperscript`, `TextUnderline`, `TextVariableFontSettings`, `ThumbDown`, `ThumbUp`, `Toggle`, `Tools`, `TouchOneFingerSwipeLeftRight`, `Transcript`, `TransformDistort`, `TransformGeneric`, `TransformPerspective`, `TransformSkew`, `TransformWarp`, `Translate`, `Tutorials`, `Undo`, `Unlink`, `UnlinkHoriz`, `UnlinkVertical`, `Upload`, `UploadToCloud`, `UserAdd`, `UserAvatar`, `UserAvatarCursor`, `UserEdit`, `UserFollowing`, `UserGroup`, `UserLock`, `UserSettings`, `UsersLock`, `VectorDraw`, `Video`, `ViewGrid`, `ViewGridFluid`, `ViewList`, `ViewTransparency`, `Visibility`, `VisibilityOff`, `VolumeOff`, `VolumeOne`, `VolumeTwo`, `WebNavBar`, `WebPage`, `ZoomIn`, `ZoomOut`

</details>

## 6. SDK/CLI の判定 (D-S6)

| 条件 | 結果 |
|---|---|
| (1) crates.io または git sha で取得可 | crates.io に `design-data-cli`, `-core`, `-tui`, `-wasm` なし (404)。git sha は可 |
| (2) `cargo deny` と依存グラフ | 未実行 (ツールチェイン導入を省略)。core の既定 feature は `redb`, `rmp-serde`, `jsonschema/resolve-http` を引き、`fetch` は `reqwest`, `tokio` を引く |
| (3) Apache-2.0 | 可 |
| (4) 0.x の変動耐性 | 不成立。core 0.1.0 固定、CLI 0.61.0。core の API 変更を示す版数の信号なし |

判定: **D-S6 の代替案**。SDK を依存にしない。CLI を CI 専用に使い、版と sha256 を固定する。リリース本文の `cargo install design-data-cli` は実態と一致しない。

CLI の確認結果 (0.61.0): `validate-dataset` (`--spec-schemas` 指定) は `valid: true`、エラー 0、警告 1,100 件 (SPEC-050 456, SPEC-058 317, SPEC-009 227, SPEC-091 61, SPEC-043 25, SPEC-046 8, SPEC-042 5, SPEC-092 1)。`dump-legacy-keys`, `resolve`, `export`, `render`, `diff`, `query` が利用できる。

帰結: D-S2 の Layer 1 検証は、`build.rs` の serde 型付き逆直列化 (`deny_unknown_fields`) と CI の `validate-dataset` に分ける案を SD1 で確定する。

## 7. `scroll-zoom-bar` の責務分担 (S10)

- SDD 宣言: options `size` (s, m, l), `orientation`, `hideTrack`, `hideHandles`, `scaleDown`, `isDetached`。states は hover, keyboard-focus。anatomy 0, relationships 0, `scroll` を含むトークン 0。
- 判定: ScrollView, ScrollBar は platform 宣言を維持する (SDD に対応宣言なし)。`scroll-zoom-bar` は別部品とし、P6 (§23.4) で実装する。寸法は platform 拡張トークン (D-S9) で補う。ScrollBar を置換しない。

## 8. PLAN の訂正

| 項目 | 訂正 |
|---|---|
| D-S1 | 取り込み対象に `relationships/` と `design-data-spec/schemas/` を追加 |
| D-S2 | mode-set は 3 軸 (`contrast` を追加) |
| S6 | ui 11 件、workflow 9 件 |
| S8 | design-data-spec は 6.4.0。公開クレートなし |
| S11 | RangeSlider は `slider`、ToggleButtonGroup と ActionButtonGroup は `action-group` に対応 |
| §22.4 | states 宣言は 41/96 部品、recipe は 21/96 部品 |
| T-I8 | 件数 49 → 11 |

## 9. 再現手順

1. tarball を取得: `https://codeload.github.com/adobe/spectrum-design-data/tar.gz/c2e368132159b963bd302aae3e8ba903d7fe8aed`
2. CLI を取得: `https://github.com/adobe/spectrum-design-data/releases/download/design-data-cli%400.61.0/design-data-linux-x64` (sha256 を `SHA256SUMS` と照合)
3. `design-data validate-dataset packages/design-data --spec-schemas packages/design-data-spec/schemas --format json`
4. `design-data export packages/design-data/tokens --mode-sets-path packages/design-data/mode-sets --color-scheme <s> --scale <s> --format json`
