# Missing SDD tokens and platform extension tokens (D-S9 / SD3)

Dimension values with no matching SDD (Spectrum Design Data) token (formerly D7), declared in `platform/extensions/tokens/platform.tokens.json`.
They are kept as candidates to propose upstream (`adobe/spectrum-design-data`).

| Token name (legacyKey) | Component | Property | Value | Use / reason |
|---|---|---|---|---|
| `scrollbar-thickness` | ScrollBar | thickness | `8px` | Scrollbar track thickness at rest |
| `scrollbar-thickness-hover` | ScrollBar | thickness | `12px` | Scrollbar track thickness on hover |
| `scrollbar-thumb-min-length` | ScrollBar | thumb-min-length | `24px` | Minimum scrollbar thumb length |
| `drop-zone-height` | Dropzone | height | `160px` | Fixed drop zone height |
| `drop-zone-border-dash-thickness` | Dropzone | border-width | `2px` | Drop zone dashed border width |
| `modal-fullscreen-margin` | Modal | margin | `20px` | Screen edge margin of a fullscreen modal |
| `field-group-spacing-horizontal` | FieldGroup | spacing | `16px` | Item spacing of a horizontal field group |
| `field-group-spacing-vertical` | FieldGroup | spacing | `4px` | Item spacing of a vertical field group |
| `close-button-size` | CloseButton | size | `32px` | Outer square size of the close button |
| `steplist-visual-size-small` | Steplist | size | `8px` | Referenced by relationships but absent from the dataset `tokens/` (S15) |
| `steplist-step-default-width-small` | Steplist | width | `46px` | Same as above (deprecated upstream) |
| `steplist-step-to-track-size-small` | Steplist | space-between | `6px` | Same as above (deprecated upstream) |
| `steplist-visual-size-medium` | Steplist | size | `16px` | Referenced by relationships but absent from the dataset `tokens/` (S15) |
| `steplist-step-default-width-medium` | Steplist | width | `54px` | Same as above (deprecated upstream) |
| `steplist-step-to-track-size-medium` | Steplist | space-between | `7px` | Same as above (deprecated upstream) |
| `steplist-visual-size-large` | Steplist | size | `24px` | Referenced by relationships but absent from the dataset `tokens/` (S15) |
| `steplist-step-default-width-large` | Steplist | width | `70px` | Same as above (deprecated upstream) |
| `steplist-step-to-track-size-large` | Steplist | space-between | `8px` | Same as above (deprecated upstream) |
| `steplist-visual-size-extra-large` | Steplist | size | `32px` | Referenced by relationships but absent from the dataset `tokens/` (S15) |
| `steplist-step-default-width-extra-large` | Steplist | width | `78px` | Same as above (deprecated upstream) |
| `steplist-step-to-track-size-extra-large` | Steplist | space-between | `9px` | Same as above (deprecated upstream) |
