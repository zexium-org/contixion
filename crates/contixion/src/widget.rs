//! Table from slot (kind of widget placed by the host) to widget, and shared operations over it.

mod dispatch;
mod forms;
mod host;
mod id;
mod input;
mod ops_focus;
mod ops_layers;
mod ops_rows;
mod ops_scroll;
mod ops_target;
mod pool;
mod state;
#[cfg(test)]
mod tests;

pub use dispatch::{Dispatch, DragEnd, DropTarget, Dropdown, PointerEvent};
pub use host::Widgets;
pub use id::{Capability, Hit, ScrollHost, SlotKey, WidgetId, along, scroll_item};
pub use input::{first_consumed, scroll_key_action, space_key};
pub use pool::Pool;
pub use state::Widget;

use input::{land_drag, visit_drop_targets};

/// Each kind is `Name => state_field [capability, ...]`; both parts are optional.
/// Declaration order is `SlotKey::ALL` order. `menus` lists dropdown menus owned by separate state,
/// and `scrolls` the scroll owners.
#[macro_export]
macro_rules! widget_slots {
    (
        $app:ty, $ui:ident, $vis:vis enum $slot:ident {
            $($variant:ident $(=> $($path:ident).+)? $([$($cap:ident),* $(,)?])?),+ $(,)?
        }
        $(menus { $($menu:ident => $($menu_path:ident).+),+ $(,)? })?
        $(scrolls [$($scroll:expr),+ $(,)?])?
    ) => {
        #[derive(Debug, Clone, Copy, PartialEq, Eq)]
        $vis enum $slot {
            $($variant),+
        }

        impl $crate::widget::SlotKey for $slot {
            const ALL: &'static [Self] = &[$($slot::$variant),+];

            fn capabilities(self) -> &'static [$crate::widget::Capability] {
                match self {
                    $($slot::$variant => &[$($($crate::widget::Capability::$cap),*)?],)+
                }
            }
        }

        impl $crate::widget::Widgets for $app {
            type Slot = $slot;

            fn ui(&self) -> &$crate::host::Ui<$slot> {
                &self.$ui
            }

            fn ui_mut(&mut self) -> &mut $crate::host::Ui<$slot> {
                &mut self.$ui
            }

            fn widget(&self, slot: $slot) -> Option<&dyn $crate::widget::Widget> {
                let widget: &dyn $crate::widget::Widget = match slot {
                    $($($slot::$variant => &self.$($path).+,)?)+
                    _ => return None,
                };
                Some(widget)
            }

            fn widget_mut(&mut self, slot: $slot) -> Option<&mut dyn $crate::widget::Widget> {
                let widget: &mut dyn $crate::widget::Widget = match slot {
                    $($($slot::$variant => &mut self.$($path).+,)?)+
                    _ => return None,
                };
                Some(widget)
            }

            $(
                fn menu_mut(
                    &mut self,
                    slot: $slot,
                ) -> Option<&mut dyn $crate::pointer::MenuSurface> {
                    let menu: &mut dyn $crate::pointer::MenuSurface = match slot {
                        $($slot::$menu => &mut self.$($menu_path).+,)+
                        _ => return None,
                    };
                    Some(menu)
                }
            )?

            $(
                fn scroll_hosts(&self) -> &'static [$crate::widget::ScrollHost<$slot>] {
                    const HOSTS: &[$crate::widget::ScrollHost<$slot>] = &[$($scroll),+];
                    HOSTS
                }
            )?
        }
    };
}
