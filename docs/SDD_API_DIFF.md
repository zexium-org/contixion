# SDD API 差分 (SD2)

`tools/sdd-api-diff.py` が生成する。SDD の option と state を、`contixion-widgets` の `<Name>State` のフィールドと名称で突き合わせた静的解析。同義の別名は `ALIASES` と `STATE_FIELDS` で対応づける。型の変換は行わず、スコープは option と state に限る。

区分: 要対応 (件数に数える)、対象外 (D-S3: 配列とオブジェクトの option)、意図した差 (`INTENDED` に理由を記録)、内部状態 (ウィジェットの実行時の値)、拡張 (SDD に宣言のない contixion 固有のフィールド)。

| コンポーネント | SDD | 要対応 | 対象外 | 意図 | 内部状態 | 拡張 |
|---|---|---|---|---|---|---|
| Accordion | accordion | 1 | 1 | 0 | 1 | 0 |
| ActionBar | action-bar | 0 | 0 | 0 | 2 | 1 |
| ActionButton | action-button | 0 | 0 | 0 | 0 | 0 |
| ActionGroup | action-group | 0 | 0 | 0 | 2 | 1 |
| AlertBanner | alert-banner | 0 | 0 | 0 | 1 | 0 |
| AlertDialog | alert-dialog | 0 | 0 | 0 | 1 | 1 |
| Avatar | avatar | 0 | 0 | 0 | 0 | 2 |
| Badge | badge | 0 | 0 | 0 | 0 | 0 |
| Breadcrumbs | breadcrumbs | 0 | 1 | 0 | 1 | 1 |
| ButtonGroup | button-group | 0 | 0 | 0 | 0 | 2 |
| Button | button | 0 | 0 | 0 | 0 | 0 |
| Calendar | calendar | 0 | 3 | 0 | 0 | 3 |
| Card | card | 0 | 0 | 0 | 0 | 2 |
| Checkbox | checkbox | 0 | 0 | 0 | 0 | 0 |
| CheckboxGroup | checkbox-group | 0 | 0 | 0 | 0 | 1 |
| ClearButton | clear-button | 解析不可: widgets にソースファイルがない | | | | |
| CloseButton | close-button | 0 | 0 | 0 | 0 | 0 |
| Coachmark | coach-mark | 0 | 1 | 0 | 0 | 2 |
| ColorArea | color-area | 0 | 0 | 0 | 0 | 0 |
| ColorHandle | color-handle | 0 | 0 | 0 | 0 | 0 |
| ColorLoupe | color-loupe | 0 | 0 | 0 | 1 | 0 |
| ColorSlider | color-slider | 0 | 0 | 0 | 0 | 0 |
| ColorWheel | color-wheel | 0 | 0 | 0 | 0 | 0 |
| Combobox | combo-box | 0 | 1 | 0 | 2 | 0 |
| ContextualHelp | contextual-help | 0 | 0 | 0 | 0 | 2 |
| DateField | date-field | 4 | 1 | 0 | 0 | 1 |
| DatePicker | date-picker | 6 | 2 | 0 | 0 | 2 |
| Dialog | standard-dialog | 0 | 0 | 0 | 0 | 1 |
| Divider | divider | 0 | 0 | 0 | 0 | 0 |
| DoubleCalendar | double-calendar | 解析不可: widgets にソースファイルがない | | | | |
| Dropzone | drop-zone | 0 | 1 | 0 | 1 | 0 |
| FieldLabel | field-label | 0 | 0 | 0 | 0 | 0 |
| HelpText | help-text | 0 | 0 | 0 | 0 | 0 |
| IllustratedMessage | illustrated-message | 0 | 0 | 0 | 0 | 0 |
| InfieldButton | in-field-button | 0 | 0 | 0 | 2 | 1 |
| Link | link | 0 | 0 | 0 | 0 | 1 |
| Menu | menu | 0 | 1 | 0 | 3 | 3 |
| Meter | meter | 0 | 0 | 0 | 0 | 1 |
| NumberField | number-field | 0 | 0 | 0 | 1 | 1 |
| PickerButton | in-field-button | 解析不可: widgets にソースファイルがない | | | | |
| Picker | picker | 1 | 1 | 0 | 1 | 0 |
| Popover | popover | 0 | 0 | 0 | 0 | 0 |
| ProgressBar | progress-bar | 0 | 0 | 1 | 0 | 0 |
| ProgressCircle | progress-circle | 0 | 0 | 1 | 0 | 1 |
| Radio | radio-button | 0 | 0 | 0 | 0 | 0 |
| RadioGroup | radio-group | 0 | 0 | 0 | 0 | 2 |
| Rating | rating | 1 | 0 | 0 | 0 | 1 |
| Search | search-field | 0 | 0 | 0 | 1 | 0 |
| SegmentedControl | segmented-control | 0 | 1 | 0 | 2 | 0 |
| SelectBox | select-box | 0 | 0 | 0 | 0 | 0 |
| SingleCalendar | single-calendar | 解析不可: widgets にソースファイルがない | | | | |
| Sidenav | side-navigation | 0 | 1 | 0 | 1 | 0 |
| Slider | slider | 0 | 0 | 0 | 0 | 0 |
| StatusLight | status-light | 0 | 0 | 0 | 0 | 0 |
| Swatch | swatch | 0 | 0 | 0 | 0 | 1 |
| Switch | switch | 0 | 0 | 0 | 0 | 0 |
| Table | table | 0 | 3 | 0 | 3 | 0 |
| Tabs | tabs | 0 | 1 | 0 | 1 | 1 |
| TagField | tag-field | 0 | 0 | 0 | 1 | 3 |
| Tags | tag | 0 | 0 | 0 | 0 | 1 |
| TextArea | text-area | 2 | 0 | 0 | 1 | 0 |
| TextField | text-field | 2 | 0 | 0 | 1 | 3 |
| Thumbnail | thumbnail | 0 | 0 | 0 | 0 | 2 |
| TimeField | time-field | 4 | 1 | 0 | 0 | 1 |
| Toast | toast | 0 | 0 | 0 | 0 | 0 |
| Tooltip | tooltip | 0 | 0 | 0 | 0 | 0 |
| Tray | tray | 0 | 0 | 0 | 1 | 0 |
| TripleCalendar | triple-calendar | 解析不可: widgets にソースファイルがない | | | | |
| SwatchGroup | swatch-group | 0 | 0 | 0 | 0 | 1 |
| ToggleButtonGroup | action-group | 解析不可: widgets にソースファイルがない | | | | |
| ActionButtonGroup | action-group | 解析不可: widgets にソースファイルがない | | | | |
| ListView | list-view | 2 | 1 | 0 | 3 | 0 |
| TreeView | tree-view | 0 | 2 | 0 | 2 | 0 |
| RangeSlider | slider | 0 | 0 | 0 | 0 | 3 |
| InlineAlert | in-line-alert | 0 | 0 | 0 | 0 | 2 |
| AvatarGroup | avatar-group | 0 | 0 | 0 | 1 | 0 |
| UserCard | user-card | 0 | 0 | 0 | 0 | 2 |
| CollectionCard | collection-card | 0 | 0 | 0 | 0 | 2 |
| CardHorizontal | card-horizontal | 0 | 0 | 0 | 0 | 1 |
| TagGroup | tag-group | 0 | 0 | 0 | 0 | 2 |
| Steplist | steplist | 0 | 1 | 0 | 2 | 1 |
| Heading | heading | 0 | 1 | 0 | 0 | 0 |
| Body | body | 0 | 1 | 0 | 0 | 0 |
| Title | title | 0 | 1 | 0 | 0 | 0 |
| Code | code | 0 | 1 | 0 | 0 | 0 |
| TakeoverDialog | takeover-dialog | 0 | 0 | 0 | 0 | 1 |
| StandardPanel | standard-panel | 1 | 0 | 0 | 1 | 1 |
| BarPanel | bar-panel | 0 | 0 | 0 | 0 | 0 |
| StackItem | stack-item | 6 | 0 | 0 | 0 | 1 |
| FloatingActionButton | floating-action-button | 0 | 0 | 0 | 0 | 1 |
| BottomNavigationAndroid | bottom-navigation-android | 6 | 0 | 0 | 0 | 2 |
| CoachIndicator | coach-indicator | 3 | 0 | 0 | 0 | 0 |
| ColorControl | color-control | 0 | 0 | 0 | 0 | 1 |
| Field | field | 0 | 0 | 0 | 0 | 8 |
| FormItem | form-item | 0 | 0 | 0 | 0 | 1 |
| InFieldProgressCircle | in-field-progress-circle | 1 | 0 | 0 | 0 | 1 |
| OpacityCheckerboard | opacity-checkerboard | 4 | 0 | 0 | 1 | 1 |
| ScrollZoomBar | scroll-zoom-bar | 8 | 0 | 0 | 0 | 2 |
| SelectBoxGroup | select-box | 11 | 0 | 0 | 0 | 2 |

解析できた部品 92 件、要対応の合計 63 件、要対応なし 75 件。

## Accordion

### 要対応

- option `headingLevel`: 対応するフィールドがない

### 対象外 (D-S3)

- option `items` (array): SDD の型は生成対象外

### 内部状態

- フィールド `open_indexes`: SDD の option または state に対応しない

## ActionBar

### 内部状態

- フィールド `open`: SDD の option または state に対応しない
- フィールド `count`: SDD の option または state に対応しない

### 拡張

- フィールド `flexible`: SDD の option または state に対応しない

## ActionGroup

### 内部状態

- フィールド `selection`: SDD の option または state に対応しない
- フィールド `focused_index`: SDD の option または state に対応しない

### 拡張

- フィールド `items`: SDD の option または state に対応しない

## AlertBanner

### 内部状態

- フィールド `open`: SDD の option または state に対応しない

## AlertDialog

### 内部状態

- フィールド `open`: SDD の option または state に対応しない

### 拡張

- フィールド `has_cancel`: SDD の option または state に対応しない

## Avatar

### 拡張

- フィールド `image_url`: SDD の option または state に対応しない
- フィールド `alt_text`: SDD の option または state に対応しない

## Breadcrumbs

### 対象外 (D-S3)

- option `items` (array): SDD の型は生成対象外

### 内部状態

- フィールド `selected_index`: SDD の option または state に対応しない

### 拡張

- フィールド `compact`: SDD の option または state に対応しない

## ButtonGroup

### 拡張

- フィールド `items`: SDD の option または state に対応しない
- フィールド `clicked`: SDD の option または state に対応しない

## Calendar

### 対象外 (D-S3)

- option `months` (array): SDD の型は生成対象外
- option `weekdays` (array): SDD の型は生成対象外
- option `days` (array): SDD の型は生成対象外

### 拡張

- フィールド `first`: SDD の option または state に対応しない
- フィールド `value`: SDD の option または state に対応しない
- フィールド `week_start`: SDD の option または state に対応しない

## Card

### 拡張

- フィールド `subtitle`: SDD の option または state に対応しない
- フィールド `horizontal`: SDD の option または state に対応しない

## CheckboxGroup

### 拡張

- フィールド `items`: SDD の option または state に対応しない

## Coachmark

### 対象外 (D-S3)

- option `actions` (object): SDD の型は生成対象外

### 拡張

- フィールド `step`: SDD の option または state に対応しない
- フィールド `total`: SDD の option または state に対応しない

## ColorLoupe

### 内部状態

- フィールド `open`: SDD の option または state に対応しない

## Combobox

### 対象外 (D-S3)

- option `items` (array): SDD の型は生成対象外

### 内部状態

- フィールド `input`: SDD の option または state に対応しない
- フィールド `open`: SDD の option または state に対応しない

## ContextualHelp

### 拡張

- フィールド `body`: SDD の option または state に対応しない
- フィールド `variant`: SDD の option または state に対応しない

## DateField

### 要対応

- option `hourCycle`: 実装 `DateFieldHourCycle` にない値 ['12', '24']
- option `hourCycle`: SDD にない実装の値 ['n12', 'n24']
- state `focus` (interaction): 対応するフィールドがない
- state `keyboard-focus` (interaction): 対応するフィールドがない

### 対象外 (D-S3)

- option `segments` (array): SDD の型は生成対象外

### 拡張

- フィールド `time_zone`: SDD の option または state に対応しない

## DatePicker

### 要対応

- option `hourCycle`: 実装 `DatePickerHourCycle` にない値 ['12', '24']
- option `hourCycle`: SDD にない実装の値 ['n12', 'n24']
- state `focus` (interaction): 対応するフィールドがない
- state `focus-+-hover` (prop): 対応するフィールドがない
- state `focus-+-not-hover` (prop): 対応するフィールドがない
- state `keyboard-focus` (interaction): 対応するフィールドがない

### 対象外 (D-S3)

- option `selectedRange` (object): SDD の型は生成対象外
- option `segments` (array): SDD の型は生成対象外

### 拡張

- フィールド `start`: SDD の option または state に対応しない
- フィールド `end`: SDD の option または state に対応しない

## Dialog

### 拡張

- フィールド `dismissable`: SDD の option または state に対応しない

## Dropzone

### 対象外 (D-S3)

- option `accept` (array): SDD の型は生成対象外

### 内部状態

- フィールド `focused`: SDD の option または state に対応しない

## InfieldButton

### 内部状態

- フィールド `focused`: SDD の option または state に対応しない
- フィールド `active`: SDD の option または state に対応しない

### 拡張

- フィールド `kind`: SDD の option または state に対応しない

## Link

### 拡張

- フィールド `href`: SDD の option または state に対応しない

## Menu

### 対象外 (D-S3)

- option `items` (array): SDD の型は生成対象外

### 内部状態

- フィールド `selected_index`: SDD の option または state に対応しない
- フィールド `open_submenu`: SDD の option または state に対応しない
- フィールド `scroll`: SDD の option または state に対応しない

### 拡張

- フィールド `max_height`: SDD の option または state に対応しない
- フィールド `typeahead`: SDD の option または state に対応しない
- フィールド `activated`: SDD の option または state に対応しない

## Meter

### 拡張

- フィールド `side_label`: SDD の option または state に対応しない

## NumberField

### 内部状態

- フィールド `input`: SDD の option または state に対応しない

### 拡張

- フィールド `readonly`: SDD の option または state に対応しない

## Picker

### 要対応

- state `down` (interaction): 対応するフィールドがない

### 対象外 (D-S3)

- option `items` (array): SDD の型は生成対象外

### 内部状態

- フィールド `open`: SDD の option または state に対応しない

## ProgressBar

### 意図した差

- option `maxValue`: 既定値が異なる (SDD `100`、実装 `1.0`)。値域の既定を `0..1` とする (`progress_bar.rs` の doc コメント)

## ProgressCircle

### 意図した差

- option `maxValue`: 既定値が異なる (SDD `100`、実装 `1.0`)。値域の既定を `0..1` とする (`progress_circle.rs` の doc コメント)

### 拡張

- フィールド `over_background`: SDD の option または state に対応しない

## RadioGroup

### 拡張

- フィールド `items`: SDD の option または state に対応しない
- フィールド `direction`: SDD の option または state に対応しない

## Rating

### 要対応

- state `hover` (interaction): 対応するフィールドがない

### 拡張

- フィールド `preview`: SDD の option または state に対応しない

## Search

### 内部状態

- フィールド `input`: SDD の option または state に対応しない

## SegmentedControl

### 対象外 (D-S3)

- option `items` (array): SDD の型は生成対象外

### 内部状態

- フィールド `hovered`: SDD の option または state に対応しない
- フィールド `active`: SDD の option または state に対応しない

## Sidenav

### 対象外 (D-S3)

- option `items` (array): SDD の型は生成対象外

### 内部状態

- フィールド `selected_index`: SDD の option または state に対応しない

## Swatch

### 拡張

- フィールド `color`: SDD の option または state に対応しない

## Table

### 対象外 (D-S3)

- option `header` (object): SDD の型は生成対象外
- option `columns` (array): SDD の型は生成対象外
- option `rows` (array): SDD の型は生成対象外

### 内部状態

- フィールド `selection`: SDD の option または state に対応しない
- フィールド `row_count`: SDD の option または state に対応しない
- フィールド `scroll`: SDD の option または state に対応しない

## Tabs

### 対象外 (D-S3)

- option `items` (array): SDD の型は生成対象外

### 内部状態

- フィールド `selected_index`: SDD の option または state に対応しない

### 拡張

- フィールド `compact`: SDD の option または state に対応しない

## TagField

### 内部状態

- フィールド `input`: SDD の option または state に対応しない

### 拡張

- フィールド `placeholder`: SDD の option または state に対応しない
- フィールド `label`: SDD の option または state に対応しない
- フィールド `description`: SDD の option または state に対応しない

## Tags

### 拡張

- フィールド `items`: SDD の option または state に対応しない

## TextArea

### 要対応

- option `minLength`: 対応するフィールドがない
- option `maxLength`: 対応するフィールドがない

### 内部状態

- フィールド `input`: SDD の option または state に対応しない

## TextField

### 要対応

- option `minLength`: 対応するフィールドがない
- option `maxLength`: 対応するフィールドがない

### 内部状態

- フィールド `input`: SDD の option または state に対応しない

### 拡張

- フィールド `multiline`: SDD の option または state に対応しない
- フィールド `grows`: SDD の option または state に対応しない
- フィールド `readonly`: SDD の option または state に対応しない

## Thumbnail

### 拡張

- フィールド `label`: SDD の option または state に対応しない
- フィールド `fill`: SDD の option または state に対応しない

## TimeField

### 要対応

- option `hourCycle`: 実装 `TimeFieldHourCycle` にない値 ['12', '24']
- option `hourCycle`: SDD にない実装の値 ['n12', 'n24']
- state `focus` (interaction): 対応するフィールドがない
- state `keyboard-focus` (interaction): 対応するフィールドがない

### 対象外 (D-S3)

- option `segments` (array): SDD の型は生成対象外

### 拡張

- フィールド `time_zone`: SDD の option または state に対応しない

## Tray

### 内部状態

- フィールド `open`: SDD の option または state に対応しない

## SwatchGroup

### 拡張

- フィールド `items`: SDD の option または state に対応しない

## ListView

### 要対応

- state `hover` (interaction): 対応するフィールドがない
- state `down` (interaction): 対応するフィールドがない

### 対象外 (D-S3)

- option `items` (array): SDD の型は生成対象外

### 内部状態

- フィールド `row_count`: SDD の option または state に対応しない
- フィールド `selection`: SDD の option または state に対応しない
- フィールド `scroll`: SDD の option または state に対応しない

## TreeView

### 対象外 (D-S3)

- option `items` (array): SDD の型は生成対象外
- option `children` (array): SDD の型は生成対象外

### 内部状態

- フィールド `selection`: SDD の option または state に対応しない
- フィールド `scroll`: SDD の option または state に対応しない

## RangeSlider

### 拡張

- フィールド `start`: SDD の option または state に対応しない
- フィールド `end`: SDD の option または state に対応しない
- フィールド `min_distance`: SDD の option または state に対応しない

## InlineAlert

### 拡張

- フィールド `link_label`: SDD の option または state に対応しない
- フィールド `dismissed`: SDD の option または state に対応しない

## AvatarGroup

### 内部状態

- フィールド `focused`: SDD の option または state に対応しない

## UserCard

### 拡張

- フィールド `card`: SDD の option または state に対応しない
- フィールド `avatar`: SDD の option または state に対応しない

## CollectionCard

### 拡張

- フィールド `card`: SDD の option または state に対応しない
- フィールド `items`: SDD の option または state に対応しない

## CardHorizontal

### 拡張

- フィールド `card`: SDD の option または state に対応しない

## TagGroup

### 拡張

- フィールド `label`: SDD の option または state に対応しない
- フィールド `description`: SDD の option または state に対応しない

## Steplist

### 対象外 (D-S3)

- option `items` (array): SDD の型は生成対象外

### 内部状態

- フィールド `hovered`: SDD の option または state に対応しない
- フィールド `focused`: SDD の option または state に対応しない

### 拡張

- フィールド `current`: SDD の option または state に対応しない

## Heading

### 対象外 (D-S3)

- option `emphasis` (array): SDD の型は生成対象外

## Body

### 対象外 (D-S3)

- option `emphasis` (array): SDD の型は生成対象外

## Title

### 対象外 (D-S3)

- option `emphasis` (array): SDD の型は生成対象外

## Code

### 対象外 (D-S3)

- option `emphasis` (array): SDD の型は生成対象外

## TakeoverDialog

### 拡張

- フィールド `has_cancel`: SDD の option または state に対応しない

## StandardPanel

### 要対応

- option `type`: 対応するフィールドがない

### 内部状態

- フィールド `open`: SDD の option または state に対応しない

### 拡張

- フィールド `placement`: SDD の option または state に対応しない

## StackItem

### 要対応

- state `down` (interaction): 対応するフィールドがない
- state `hover` (interaction): 対応するフィールドがない
- state `keyboard-focus` (interaction): 対応するフィールドがない
- state `selected-down` (interaction): 対応するフィールドがない
- state `selected-hover` (interaction): 対応するフィールドがない
- state `selected-keyboard-focus` (interaction): 対応するフィールドがない

### 拡張

- フィールド `interaction`: SDD の option または state に対応しない

## FloatingActionButton

### 拡張

- フィールド `label`: SDD の option または state に対応しない

## BottomNavigationAndroid

### 要対応

- option `label`: 対応するフィールドがない
- option `labelPosition`: 対応するフィールドがない
- option `icon`: 対応するフィールドがない
- option `background`: 対応するフィールドがない
- option `hasBadge`: 対応するフィールドがない
- option `isDisabled`: 対応するフィールドがない

### 拡張

- フィールド `destinations`: SDD の option または state に対応しない
- フィールド `selected`: SDD の option または state に対応しない

## CoachIndicator

### 要対応

- option `cornerRounding`: 対応するフィールドがない
- option `staticColor`: 対応するフィールドがない
- state `collapsed` (prop): 対応するフィールドがない

## ColorControl

### 拡張

- フィールド `color`: SDD の option または state に対応しない

## Field

### 拡張

- フィールド `label`: SDD の option または state に対応しない
- フィールド `description`: SDD の option または state に対応しない
- フィールド `error_message`: SDD の option または state に対応しない
- フィールド `size`: SDD の option または state に対応しない
- フィールド `required`: SDD の option または state に対応しない
- フィールド `invalid`: SDD の option または state に対応しない
- フィールド `disabled`: SDD の option または state に対応しない
- フィールド `side`: SDD の option または state に対応しない

## FormItem

### 拡張

- フィールド `field`: SDD の option または state に対応しない

## InFieldProgressCircle

### 要対応

- option `staticColor`: 対応するフィールドがない

### 拡張

- フィールド `value`: SDD の option または state に対応しない

## OpacityCheckerboard

### 要対応

- option `size`: 実装 `CheckerSize` にない値 ['m', 's']
- option `size`: SDD にない実装の値 ['large', 'small']
- option `verticalSize`: 対応するフィールドがない
- option `horizontalSize`: 対応するフィールドがない

### 内部状態

- フィールド `rows`: SDD の option または state に対応しない

### 拡張

- フィールド `columns`: SDD の option または state に対応しない

## ScrollZoomBar

### 要対応

- option `size`: 対応するフィールドがない
- option `orientation`: 対応するフィールドがない
- option `hideTrack`: 対応するフィールドがない
- option `hideHandles`: 対応するフィールドがない
- option `scaleDown`: 対応するフィールドがない
- option `isDetached`: 対応するフィールドがない
- state `hover` (interaction): 対応するフィールドがない
- state `keyboard-focus` (interaction): 対応するフィールドがない

### 拡張

- フィールド `extent`: SDD の option または state に対応しない
- フィールド `position`: SDD の option または state に対応しない

## SelectBoxGroup

### 要対応

- option `label`: 対応するフィールドがない
- option `orientation`: 対応するフィールドがない
- option `body`: 対応するフィールドがない
- option `isSelected`: SDD は bool、実装は `BTreeSet<usize>`
- option `illustration`: 対応するフィールドがない
- option `hideIllustration`: 対応するフィールドがない
- option `showCheckbox`: 対応するフィールドがない
- option `multiple`: 対応するフィールドがない
- state `down` (interaction): 対応するフィールドがない
- state `hover` (interaction): 対応するフィールドがない
- state `keyboard-focus` (interaction): 対応するフィールドがない

### 拡張

- フィールド `items`: SDD の option または state に対応しない
- フィールド `mode`: SDD の option または state に対応しない
