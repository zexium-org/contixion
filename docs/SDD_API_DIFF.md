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
| ButtonGroup | button-group | 0 | 0 | 0 | 0 | 1 |
| Button | button | 0 | 0 | 0 | 0 | 0 |
| Card | card | 0 | 0 | 0 | 0 | 2 |
| Checkbox | checkbox | 0 | 0 | 0 | 0 | 0 |
| ClearButton | clear-button | 解析不可: widgets にソースファイルがない | | | | |
| CloseButton | close-button | 0 | 0 | 0 | 0 | 0 |
| Coachmark | coach-mark | 0 | 1 | 0 | 1 | 2 |
| ColorArea | color-area | 0 | 0 | 0 | 0 | 0 |
| ColorHandle | color-handle | 0 | 0 | 0 | 0 | 0 |
| ColorLoupe | color-loupe | 0 | 0 | 0 | 1 | 0 |
| ColorSlider | color-slider | 0 | 0 | 0 | 0 | 0 |
| ColorWheel | color-wheel | 0 | 0 | 0 | 0 | 0 |
| Combobox | combo-box | 0 | 0 | 0 | 2 | 0 |
| ContextualHelp | contextual-help | 0 | 0 | 0 | 0 | 2 |
| Dialog | standard-dialog | 0 | 0 | 0 | 1 | 1 |
| Divider | divider | 0 | 0 | 0 | 0 | 0 |
| Dropzone | drop-zone | 0 | 1 | 0 | 1 | 0 |
| FieldLabel | field-label | 0 | 0 | 0 | 0 | 0 |
| HelpText | help-text | 0 | 0 | 0 | 0 | 0 |
| IllustratedMessage | illustrated-message | 0 | 0 | 0 | 0 | 0 |
| InfieldButton | in-field-button | 0 | 0 | 0 | 2 | 1 |
| Link | link | 0 | 0 | 0 | 0 | 1 |
| Menu | menu | 0 | 1 | 0 | 3 | 3 |
| Meter | meter | 0 | 0 | 0 | 0 | 1 |
| NumberField | number-field | 0 | 0 | 0 | 1 | 2 |
| PickerButton | in-field-button | 解析不可: widgets にソースファイルがない | | | | |
| Picker | picker | 1 | 0 | 0 | 1 | 0 |
| Popover | popover | 0 | 0 | 0 | 1 | 0 |
| ProgressBar | progress-bar | 0 | 0 | 1 | 0 | 0 |
| ProgressCircle | progress-circle | 0 | 0 | 1 | 0 | 1 |
| Radio | radio-button | 0 | 0 | 0 | 0 | 0 |
| Search | search-field | 0 | 0 | 0 | 1 | 0 |
| Sidenav | side-navigation | 0 | 1 | 0 | 1 | 0 |
| Slider | slider | 0 | 0 | 0 | 0 | 0 |
| StatusLight | status-light | 0 | 0 | 0 | 0 | 0 |
| Swatch | swatch | 0 | 0 | 0 | 0 | 1 |
| Switch | switch | 0 | 0 | 0 | 0 | 0 |
| Table | table | 0 | 3 | 0 | 3 | 0 |
| Tabs | tabs | 0 | 1 | 0 | 1 | 1 |
| Tags | tag | 0 | 0 | 0 | 0 | 1 |
| TextField | text-field | 0 | 0 | 0 | 1 | 3 |
| Thumbnail | thumbnail | 0 | 0 | 0 | 0 | 2 |
| Toast | toast | 0 | 0 | 0 | 1 | 1 |
| Tooltip | tooltip | 0 | 0 | 0 | 1 | 0 |
| Tray | tray | 0 | 0 | 0 | 1 | 0 |
| SwatchGroup | swatch-group | 0 | 0 | 0 | 0 | 1 |
| ToggleButtonGroup | action-group | 解析不可: widgets にソースファイルがない | | | | |
| ActionButtonGroup | action-group | 解析不可: widgets にソースファイルがない | | | | |
| ListView | list-view | 0 | 1 | 0 | 3 | 0 |
| TreeView | tree-view | 0 | 0 | 0 | 2 | 0 |
| RangeSlider | slider | 0 | 0 | 0 | 0 | 3 |

解析できた部品 56 件、要対応の合計 2 件、要対応なし 54 件。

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

## Card

### 拡張

- フィールド `subtitle`: SDD の option または state に対応しない
- フィールド `horizontal`: SDD の option または state に対応しない

## Coachmark

### 対象外 (D-S3)

- option `actions` (object): SDD の型は生成対象外

### 内部状態

- フィールド `open`: SDD の option または state に対応しない

### 拡張

- フィールド `step`: SDD の option または state に対応しない
- フィールド `total`: SDD の option または state に対応しない

## ColorLoupe

### 内部状態

- フィールド `open`: SDD の option または state に対応しない

## Combobox

### 内部状態

- フィールド `input`: SDD の option または state に対応しない
- フィールド `open`: SDD の option または state に対応しない

## ContextualHelp

### 拡張

- フィールド `body`: SDD の option または state に対応しない
- フィールド `variant`: SDD の option または state に対応しない

## Dialog

### 内部状態

- フィールド `open`: SDD の option または state に対応しない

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

- フィールド `step`: SDD の option または state に対応しない
- フィールド `readonly`: SDD の option または state に対応しない

## Picker

### 要対応

- state `down` (interaction): 対応するフィールドがない

### 内部状態

- フィールド `open`: SDD の option または state に対応しない

## Popover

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

## Search

### 内部状態

- フィールド `input`: SDD の option または state に対応しない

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

## Tags

### 拡張

- フィールド `items`: SDD の option または state に対応しない

## TextField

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

## Toast

### 内部状態

- フィールド `open`: SDD の option または state に対応しない

### 拡張

- フィールド `timeout`: SDD の option または state に対応しない

## Tooltip

### 内部状態

- フィールド `open`: SDD の option または state に対応しない

## Tray

### 内部状態

- フィールド `open`: SDD の option または state に対応しない

## SwatchGroup

### 拡張

- フィールド `items`: SDD の option または state に対応しない

## ListView

### 対象外 (D-S3)

- option `items` (array): SDD の型は生成対象外

### 内部状態

- フィールド `row_count`: SDD の option または state に対応しない
- フィールド `selection`: SDD の option または state に対応しない
- フィールド `scroll`: SDD の option または state に対応しない

## TreeView

### 内部状態

- フィールド `expanded`: SDD の option または state に対応しない
- フィールド `scroll`: SDD の option または state に対応しない

## RangeSlider

### 拡張

- フィールド `start`: SDD の option または state に対応しない
- フィールド `end`: SDD の option または state に対応しない
- フィールド `min_distance`: SDD の option または state に対応しない
