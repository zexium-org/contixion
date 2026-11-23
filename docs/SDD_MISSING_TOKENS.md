# SDD トークン不足・Platform 拡張トークン一覧 (D-S9 / SD3)

SDD (Spectrum Design Data) に対応するトークンが存在しない寸法値 (旧 D7 対象) を、`platform/extensions/tokens/platform.tokens.json` で宣言した一覧。
これらは upstream (`adobe/spectrum-design-data`) への提案候補として保持する。

| トークン名 (legacyKey) | 対象部品 | プロパティ | 値 | 用途・理由 |
|---|---|---|---|---|
| `scrollbar-thickness` | ScrollBar | thickness | `8px` | 通常時のスクロールバー軌道の太さ |
| `scrollbar-thickness-hover` | ScrollBar | thickness | `12px` | ホバー時のスクロールバー軌道の太さ |
| `scrollbar-thumb-min-length` | ScrollBar | thumb-min-length | `24px` | スクロールバーつまみの最小長さ |
| `drop-zone-height` | Dropzone | height | `160px` | ドロップゾーン領域の固定高さ |
| `drop-zone-border-dash-thickness` | Dropzone | border-width | `2px` | ドロップゾーン破線枠の線幅 |
| `modal-fullscreen-margin` | Modal | margin | `20px` | フルスクリーンモーダルの画面端余白 |
| `field-group-spacing-horizontal` | FieldGroup | spacing | `16px` | 横並びフィールドグループの項目間隔 |
| `field-group-spacing-vertical` | FieldGroup | spacing | `4px` | 縦並びフィールドグループの項目間隔 |
| `close-button-size` | CloseButton | size | `32px` | 閉じるボタンの正方形外寸 |
