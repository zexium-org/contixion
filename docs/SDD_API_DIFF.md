# SDD API 差分 (SD2)

`tools/sdd-api-diff.py` が生成する。SDD の option と state を、`contixion-widgets` の `<Name>State` のフィールドと名称で突き合わせた静的解析。同義の別名は `ALIASES` と `STATE_FIELDS` で対応づける。型の変換は行わず、スコープは option と state に限る。

| コンポーネント | SDD | 差分 |
|---|---|---|
| Accordion | accordion | 13 |
| ActionBar | action-bar | 4 |
| ActionButton | action-button | 0 |
| ActionGroup | action-group | 6 |
| AlertBanner | alert-banner | 1 |
| AlertDialog | alert-dialog | 4 |
| Avatar | avatar | 6 |
| Badge | badge | 0 |
| Breadcrumbs | breadcrumbs | 14 |
| ButtonGroup | button-group | 2 |
| Button | button | 2 |
| Card | card | 12 |
| Checkbox | checkbox | 1 |
| ClearButton | clear-button | 解析不可: widgets にソースファイルがない |
| CloseButton | close-button | 0 |
| Coachmark | coach-mark + coach-indicator | 6 |
| ColorArea | color-area | 4 |
| ColorHandle | color-handle | 4 |
| ColorLoupe | color-loupe | 1 |
| ColorSlider | color-slider | 3 |
| ColorWheel | color-wheel | 3 |
| Combobox | combo-box | 20 |
| ContextualHelp | contextual-help | 4 |
| Dialog | standard-dialog | 12 |
| Divider | divider | 0 |
| Dropzone | drop-zone | 6 |
| FieldLabel | field-label | 4 |
| HelpText | help-text | 2 |
| IllustratedMessage | illustrated-message | 8 |
| InfieldButton | in-field-button | 5 |
| Link | link | 2 |
| Menu | menu | 16 |
| Meter | meter | 1 |
| NumberField | number-field | 15 |
| PickerButton | in-field-button | 解析不可: widgets にソースファイルがない |
| Picker | picker | 15 |
| Popover | popover | 9 |
| ProgressBar | progress-bar | 1 |
| ProgressCircle | progress-circle | 1 |
| Radio | radio-button + radio-group | 7 |
| Search | search-field | 10 |
| Sidenav | side-navigation | 8 |
| Slider | slider | 16 |
| StatusLight | status-light | 0 |
| Swatch | swatch | 6 |
| Switch | switch | 3 |
| Table | table | 9 |
| Tabs | tabs | 8 |
| Tags | tag + tag-group | 16 |
| TextField | text-field + text-area | 22 |
| Thumbnail | thumbnail | 7 |
| Toast | toast | 7 |
| Tooltip | tooltip | 6 |
| Tray | tray | 2 |
| SwatchGroup | swatch-group | 3 |
| ToggleButtonGroup | action-group | 解析不可: widgets にソースファイルがない |
| ActionButtonGroup | action-group | 解析不可: widgets にソースファイルがない |
| ListView | list-view | 6 |
| TreeView | tree-view | 17 |
| RangeSlider | slider | 15 |

解析できた部品 56 件、差分の合計 375 件、差分なし 5 件。

## Accordion

- option `isQuiet`: 対応するフィールドがない
- option `isOpen`: 対応するフィールドがない
- option `content`: 対応するフィールドがない
- option `hasActionButton`: 対応するフィールドがない
- option `hasSwitch`: 対応するフィールドがない
- option `density`: 対応するフィールドがない
- option `items` (array): SDD の型は生成対象外
- option `isMultiple`: 対応するフィールドがない
- state `hover`: 対応するフィールドがない
- state `down`: 対応するフィールドがない
- state `keyboard-focus`: 対応するフィールドがない
- フィールド `items`: SDD の option または state に対応しない
- フィールド `open_indexes`: SDD の option または state に対応しない

## ActionBar

- フィールド `open`: SDD の option または state に対応しない
- フィールド `count`: SDD の option または state に対応しない
- フィールド `flexible`: SDD の option または state に対応しない
- フィールド `close_button`: SDD の option または state に対応しない

## ActionGroup

- フィールド `items`: SDD の option または state に対応しない
- フィールド `selection`: SDD の option または state に対応しない
- フィールド `focused_index`: SDD の option または state に対応しない
- フィールド `compact`: SDD の option または state に対応しない
- フィールド `justified`: SDD の option または state に対応しない
- フィールド `vertical`: SDD の option または state に対応しない

## AlertBanner

- フィールド `dismissible`: SDD の option または state に対応しない

## AlertDialog

- フィールド `headline`: SDD の option または state に対応しない
- フィールド `confirm_label`: SDD の option または state に対応しない
- フィールド `secondary_label`: SDD の option または state に対応しない
- フィールド `cancel_label`: SDD の option または state に対応しない

## Avatar

- option `size`: 実装 `AvatarSize` にない値 ['100', '1000', '1100', '1200', '1300', '1400', '1500', '200', '300', '400', '50', '500', '600', '700', '75', '800', '900']
- option `size`: SDD にない実装の値 ['n100', 'n1000', 'n1100', 'n1200', 'n1300', 'n1400', 'n1500', 'n200', 'n300', 'n400', 'n50', 'n500', 'n600', 'n700', 'n75', 'n800', 'n900']
- option `image`: 対応するフィールドがない
- option `showStroke`: 対応するフィールドがない
- フィールド `image_url`: SDD の option または state に対応しない
- フィールド `alt_text`: SDD の option または state に対応しない

## Breadcrumbs

- option `isMultiline`: 対応するフィールドがない
- option `size`: 対応するフィールドがない
- option `items` (array): SDD の型は生成対象外
- option `separator`: 対応するフィールドがない
- option `isTruncated`: 対応するフィールドがない
- option `sizeOverride`: 対応するフィールドがない
- state `hover`: 対応するフィールドがない
- state `down`: 対応するフィールドがない
- state `keyboard-focus`: 対応するフィールドがない
- state `drag-and-drop`: 対応するフィールドがない
- フィールド `items`: SDD の option または state に対応しない
- フィールド `selected_index`: SDD の option または state に対応しない
- フィールド `compact`: SDD の option または state に対応しない
- フィールド `disabled`: SDD の option または state に対応しない

## ButtonGroup

- フィールド `items`: SDD の option または state に対応しない
- フィールド `vertical`: SDD の option または state に対応しない

## Button

- option `variant`: 既定値が異なる (SDD `primary`、実装 `ButtonVariant::Accent`)
- フィールド `label`: SDD の option または state に対応しない

## Card

- option `variant`: 対応するフィールドがない
- option `size`: 対応するフィールドがない
- option `density`: 対応するフィールドがない
- state `default`: 対応するフィールドがない
- state `hover`: 対応するフィールドがない
- state `down`: 対応するフィールドがない
- state `keyboard-focus`: 対応するフィールドがない
- state `loading`: 対応するフィールドがない
- フィールド `title`: SDD の option または state に対応しない
- フィールド `subtitle`: SDD の option または state に対応しない
- フィールド `quiet`: SDD の option または state に対応しない
- フィールド `horizontal`: SDD の option または state に対応しない

## Checkbox

- state `down`: 対応するフィールドがない

## Coachmark

- option `hideImage`: 対応するフィールドがない
- option `actions` (object): SDD の型は生成対象外
- option `cornerRounding`: 対応するフィールドがない
- option `staticColor`: 対応するフィールドがない
- state `collapsed`: 対応するフィールドがない
- state `expanded`: 対応するフィールドがない

## ColorArea

- state `hover`: 対応するフィールドがない
- state `down`: 対応するフィールドがない
- フィールド `x`: SDD の option または state に対応しない
- フィールド `y`: SDD の option または state に対応しない

## ColorHandle

- option `hasFill`: 対応するフィールドがない
- option `isOpen`: 対応するフィールドがない
- option `isDisabled`: 対応するフィールドがない
- state `keyboard-focus`: 対応するフィールドがない

## ColorLoupe

- option `hasFill`: 対応するフィールドがない

## ColorSlider

- state `hover`: 対応するフィールドがない
- state `down`: 対応するフィールドがない
- フィールド `vertical`: SDD の option または state に対応しない

## ColorWheel

- state `hover`: 対応するフィールドがない
- state `down`: 対応するフィールドがない
- フィールド `hue`: SDD の option または state に対応しない

## Combobox

- option `label`: 対応するフィールドがない
- option `labelPosition`: 対応するフィールドがない
- option `value`: 対応するフィールドがない
- option `width`: 対応するフィールドがない
- option `isRequired`: 対応するフィールドがない
- option `necessityIndicator`: 対応するフィールドがない
- option `hasAutocomplete`: 対応するフィールドがない
- option `menuTrigger`: 対応するフィールドがない
- option `isError`: 対応するフィールドがない
- option `isReadOnly`: 対応するフィールドがない
- option `description`: 対応するフィールドがない
- option `errorMessage`: 対応するフィールドがない
- state `hover-text-area`: 対応するフィールドがない
- state `hover-button-area`: 対応するフィールドがない
- state `focus-hover`: 対応するフィールドがない
- state `focus-not-hover`: 対応するフィールドがない
- フィールド `input`: SDD の option または state に対応しない
- フィールド `open`: SDD の option または state に対応しない
- フィールド `quiet`: SDD の option または state に対応しない
- フィールド `hovered`: SDD の option または state に対応しない

## ContextualHelp

- state `open`: 対応するフィールドがない
- フィールド `title`: SDD の option または state に対応しない
- フィールド `body`: SDD の option または state に対応しない
- フィールド `variant`: SDD の option または state に対応しない

## Dialog

- option `title`: 対応するフィールドがない
- option `description`: 対応するフィールドがない
- option `hideImage`: 対応するフィールドがない
- option `size`: 対応するフィールドがない
- option `hideCloseButton`: 対応するフィールドがない
- option `footerContent`: 対応するフィールドがない
- option `primaryActionLabel`: 対応するフィールドがない
- option `secondaryActionLabel`: 対応するフィールドがない
- option `cancelActionLabel`: 対応するフィールドがない
- フィールド `headline`: SDD の option または state に対応しない
- フィールド `open`: SDD の option または state に対応しない
- フィールド `dismissable`: SDD の option または state に対応しない

## Dropzone

- option `accept` (array): SDD の型は生成対象外
- state `drag-and-drop`: 対応するフィールドがない
- フィールド `title`: SDD の option または state に対応しない
- フィールド `body`: SDD の option または state に対応しない
- フィールド `accepts`: SDD の option または state に対応しない
- フィールド `focused`: SDD の option または state に対応しない

## FieldLabel

- option `labelPosition`: 対応するフィールドがない
- option `necessityIndicator`: 対応するフィールドがない
- option `staticColor`: 対応するフィールドがない
- フィールド `side_aligned`: SDD の option または state に対応しない

## HelpText

- option `hideIcon`: 対応するフィールドがない
- フィールド `icon`: SDD の option または state に対応しない

## IllustratedMessage

- option `script`: 対応するフィールドがない
- option `illustration`: 対応するフィールドがない
- option `size`: SDD にない実装の値 ['xl']
- option `orientation`: 対応するフィールドがない
- option `title`: 対応するフィールドがない
- option `primaryActionLabel`: 対応するフィールドがない
- option `secondaryActionLabel`: 対応するフィールドがない
- フィールド `heading`: SDD の option または state に対応しない

## InfieldButton

- フィールド `kind`: SDD の option または state に対応しない
- フィールド `size`: SDD の option または state に対応しない
- フィールド `hovered`: SDD の option または state に対応しない
- フィールド `focused`: SDD の option または state に対応しない
- フィールド `active`: SDD の option または state に対応しない

## Link

- フィールド `text`: SDD の option または state に対応しない
- フィールド `href`: SDD の option または state に対応しない

## Menu

- option `container`: 対応するフィールドがない
- option `size`: 対応するフィールドがない
- option `selectionMode`: 対応するフィールドがない
- option `selectionStyle`: 対応するフィールドがない
- option `sectionHeader`: 対応するフィールドがない
- option `isCollapsible`: 対応するフィールドがない
- option `items` (array): SDD の型は生成対象外
- state `hover`: 対応するフィールドがない
- state `down`: 対応するフィールドがない
- state `default`: 対応するフィールドがない
- state `disabled`: 対応するフィールドがない
- フィールド `items`: SDD の option または state に対応しない
- フィールド `selected_index`: SDD の option または state に対応しない
- フィールド `open_submenu`: SDD の option または state に対応しない
- フィールド `max_height`: SDD の option または state に対応しない
- フィールド `scroll`: SDD の option または state に対応しない

## Meter

- フィールド `side_label`: SDD の option または state に対応しない

## NumberField

- option `label`: 対応するフィールドがない
- option `labelPosition`: 対応するフィールドがない
- option `hideLabel`: 対応するフィールドがない
- option `isError`: 対応するフィールドがない
- option `isRequired`: 対応するフィールドがない
- option `necessityIndicator`: 対応するフィールドがない
- option `hideStepper`: 対応するフィールドがない
- state `focus-+-hover`: 対応するフィールドがない
- state `focus-+-not-hover`: 対応するフィールドがない
- フィールド `value`: SDD の option または state に対応しない
- フィールド `input`: SDD の option または state に対応しない
- フィールド `min`: SDD の option または state に対応しない
- フィールド `max`: SDD の option または state に対応しない
- フィールド `step`: SDD の option または state に対応しない
- フィールド `readonly`: SDD の option または state に対応しない

## Picker

- option `label`: 対応するフィールドがない
- option `labelPosition`: 対応するフィールドがない
- option `placeholder`: 対応するフィールドがない
- option `value`: 対応するフィールドがない
- option `width`: 対応するフィールドがない
- option `necessityIndicator`: 対応するフィールドがない
- option `isRequired`: 対応するフィールドがない
- option `menuContainer`: 対応するフィールドがない
- option `isError`: 対応するフィールドがない
- option `description`: 対応するフィールドがない
- option `errorMessage`: 対応するフィールドがない
- state `focus-+-hover`: 対応するフィールドがない
- state `focus-+-not-hover`: 対応するフィールドがない
- フィールド `selected_value`: SDD の option または state に対応しない
- フィールド `open`: SDD の option または state に対応しない

## Popover

- option `width`: 対応するフィールドがない
- option `height`: 対応するフィールドがない
- option `hideTip`: 対応するフィールドがない
- option `placement`: 既定値が異なる (SDD `top`、実装 `PopoverPlacement::Bottom`)
- option `offset`: 対応するフィールドがない
- option `crossOffset`: 対応するフィールドがない
- option `containerPadding`: 対応するフィールドがない
- フィールド `open`: SDD の option または state に対応しない
- フィールド `tip`: SDD の option または state に対応しない

## ProgressBar

- option `maxValue`: 既定値が異なる (SDD `100`、実装 `1.0`)

## ProgressCircle

- フィールド `over_background`: SDD の option または state に対応しない

## Radio

- option `labelPosition`: 対応するフィールドがない
- option `orientation`: 対応するフィールドがない
- option `necessityIndicator`: 対応するフィールドがない
- option `isRequired`: 対応するフィールドがない
- option `errorMessage`: 対応するフィールドがない
- option `description`: 対応するフィールドがない
- state `down`: 対応するフィールドがない

## Search

- option `label`: 対応するフィールドがない
- option `hideLabel`: 対応するフィールドがない
- option `icon`: 対応するフィールドがない
- option `value`: 対応するフィールドがない
- option `width`: 対応するフィールドがない
- option `helpText`: 対応するフィールドがない
- state `down`: 対応するフィールドがない
- state `focus-+-hover`: 対応するフィールドがない
- state `focus-+-not-hover`: 対応するフィールドがない
- フィールド `input`: SDD の option または state に対応しない

## Sidenav

- option `items` (array): SDD の型は生成対象外
- option `selectionMode`: 対応するフィールドがない
- state `hover`: 対応するフィールドがない
- state `down`: 対応するフィールドがない
- state `keyboard-focus`: 対応するフィールドがない
- フィールド `items`: SDD の option または state に対応しない
- フィールド `selected_index`: SDD の option または state に対応しない
- フィールド `disabled`: SDD の option または state に対応しない

## Slider

- option `labelPosition`: 対応するフィールドがない
- option `minValue`: 対応するフィールドがない
- option `maxValue`: 対応するフィールドがない
- option `isRange`: 対応するフィールドがない
- option `valueFormat`: 対応するフィールドがない
- option `width`: 対応するフィールドがない
- option `hasFill`: 対応するフィールドがない
- option `fillStart`: 対応するフィールドがない
- option `isEditable`: 対応するフィールドがない
- option `size`: 実装 `Size` にない値 ['extralarge', 'large', 'medium', 'small']
- option `isEmphasized`: 対応するフィールドがない
- option `trackStyle`: 対応するフィールドがない
- option `handleStyle`: 対応するフィールドがない
- state `down`: 対応するフィールドがない
- フィールド `min`: SDD の option または state に対応しない
- フィールド `max`: SDD の option または state に対応しない

## Swatch

- option `size`: 実装 `Size` にない値 ['xs']
- option `size`: SDD にない実装の値 ['xl']
- state `hover`: 対応するフィールドがない
- state `down`: 対応するフィールドがない
- state `keyboard-focus`: 対応するフィールドがない
- フィールド `color`: SDD の option または state に対応しない

## Switch

- option `isReadOnly`: 対応するフィールドがない
- option `hideLabel`: 対応するフィールドがない
- state `down`: 対応するフィールドがない

## Table

- option `hideHeader`: 対応するフィールドがない
- option `header` (object): SDD の型は生成対象外
- option `isQuiet`: 対応するフィールドがない
- option `isSortable`: 対応するフィールドがない
- option `columns` (array): SDD の型は生成対象外
- option `rows` (array): SDD の型は生成対象外
- フィールド `selection`: SDD の option または state に対応しない
- フィールド `row_count`: SDD の option または state に対応しない
- フィールド `scroll`: SDD の option または state に対応しない

## Tabs

- option `orientation`: 対応するフィールドがない
- option `items` (array): SDD の型は生成対象外
- state `keyboard-focus`: 対応するフィールドがない
- フィールド `items`: SDD の option または state に対応しない
- フィールド `selected_index`: SDD の option または state に対応しない
- フィールド `compact`: SDD の option または state に対応しない
- フィールド `vertical`: SDD の option または state に対応しない
- フィールド `quiet`: SDD の option または state に対応しない

## Tags

- option `label`: 対応するフィールドがない
- option `size`: SDD にない実装の値 ['xl']
- option `icon`: 対応するフィールドがない
- option `hasAvatar`: 対応するフィールドがない
- option `isRemovable`: 対応するフィールドがない
- option `isSelected`: 対応するフィールドがない
- option `isEmphasized`: 対応するフィールドがない
- option `isError`: 対応するフィールドがない
- option `isDisabled`: 対応するフィールドがない
- option `labelPosition`: 対応するフィールドがない
- option `hideLabel`: 対応するフィールドがない
- option `actionLabel`: 対応するフィールドがない
- state `hover`: 対応するフィールドがない
- state `down`: 対応するフィールドがない
- state `keyboard-focus`: 対応するフィールドがない
- フィールド `items`: SDD の option または state に対応しない

## TextField

- option `label`: 対応するフィールドがない
- option `labelPosition`: 対応するフィールドがない
- option `hideLabel`: 対応するフィールドがない
- option `value`: 対応するフィールドがない
- option `width`: 対応するフィールドがない
- option `necessityIndicator`: 対応するフィールドがない
- option `isRequired`: 対応するフィールドがない
- option `hasCharacterCount`: 対応するフィールドがない
- option `showValidIcon`: 対応するフィールドがない
- option `helpText`: 対応するフィールドがない
- option `errorMessage`: 対応するフィールドがない
- option `hideDragIcon`: 対応するフィールドがない
- option `height`: 対応するフィールドがない
- option `inputType`: 対応するフィールドがない
- state `focus-+-hover`: 対応するフィールドがない
- state `focus-+-not-hover`: 対応するフィールドがない
- フィールド `input`: SDD の option または state に対応しない
- フィールド `placeholder`: SDD の option または state に対応しない
- フィールド `multiline`: SDD の option または state に対応しない
- フィールド `grows`: SDD の option または state に対応しない
- フィールド `readonly`: SDD の option または state に対応しない
- フィールド `quiet`: SDD の option または state に対応しない

## Thumbnail

- option `size`: 実装 `Size` にない値 ['100', '1000', '200', '300', '400', '50', '500', '600', '700', '75', '800', '900']
- option `size`: SDD にない実装の値 ['l', 'm', 's', 'xl']
- option `hideImage`: 対応するフィールドがない
- option `isDisabled`: 対応するフィールドがない
- state `disabled`: 対応するフィールドがない
- フィールド `label`: SDD の option または state に対応しない
- フィールド `fill`: SDD の option または state に対応しない

## Toast

- option `text`: 対応するフィールドがない
- option `variant`: 対応するフィールドがない
- option `actionLabel`: 対応するフィールドがない
- option `isAutoDismissible`: 対応するフィールドがない
- フィールド `message`: SDD の option または state に対応しない
- フィールド `open`: SDD の option または state に対応しない
- フィールド `timeout`: SDD の option または state に対応しない

## Tooltip

- option `variant`: 対応するフィールドがない
- option `maxWidth`: 対応するフィールドがない
- option `shouldFlip`: 対応するフィールドがない
- option `offset`: 対応するフィールドがない
- option `containerPadding`: 対応するフィールドがない
- フィールド `open`: SDD の option または state に対応しない

## Tray

- option `height`: 対応するフィールドがない
- フィールド `open`: SDD の option または state に対応しない

## SwatchGroup

- option `size`: 実装 `Size` にない値 ['xs']
- option `size`: SDD にない実装の値 ['xl']
- フィールド `items`: SDD の option または state に対応しない

## ListView

- option `selectionMode`: 対応するフィールドがない
- option `isQuiet`: 対応するフィールドがない
- option `items` (array): SDD の型は生成対象外
- フィールド `row_count`: SDD の option または state に対応しない
- フィールド `selection`: SDD の option または state に対応しない
- フィールド `scroll`: SDD の option または state に対応しない

## TreeView

- option `size`: 対応するフィールドがない
- option `isDetached`: 対応するフィールドがない
- option `isEmphasized`: 対応するフィールドがない
- option `showDragIcon`: 対応するフィールドがない
- option `selectionMode`: 対応するフィールドがない
- option `selectionStyle`: 対応するフィールドがない
- option `selectionBehavior`: 対応するフィールドがない
- state `default`: 対応するフィールドがない
- state `hover`: 対応するフィールドがない
- state `down`: 対応するフィールドがない
- state `selected`: 対応するフィールドがない
- state `selected-default`: 対応するフィールドがない
- state `selected-hover`: 対応するフィールドがない
- フィールド `expanded`: SDD の option または state に対応しない
- フィールド `selection`: SDD の option または state に対応しない
- フィールド `rows`: SDD の option または state に対応しない
- フィールド `scroll`: SDD の option または state に対応しない

## RangeSlider

- option `labelPosition`: 対応するフィールドがない
- option `value`: 対応するフィールドがない
- option `minValue`: 対応するフィールドがない
- option `maxValue`: 対応するフィールドがない
- option `isRange`: 対応するフィールドがない
- option `step`: 対応するフィールドがない
- option `valueFormat`: 対応するフィールドがない
- option `width`: 対応するフィールドがない
- option `hasFill`: 対応するフィールドがない
- option `fillStart`: 対応するフィールドがない
- option `isEditable`: 対応するフィールドがない
- option `size`: 実装 `Size` にない値 ['extralarge', 'large', 'medium', 'small']
- option `isEmphasized`: 対応するフィールドがない
- option `trackStyle`: 対応するフィールドがない
- option `handleStyle`: 対応するフィールドがない
