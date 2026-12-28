use super::*;
use contixion::item::POPUP;
use contixion::widget::{SlotKey, WidgetId};

#[test]
fn id_round_trips_every_slot() {
    for (ordinal, &slot) in Slot::ALL.iter().enumerate() {
        assert_eq!(slot as usize, ordinal);
        for item in [None, Some(0), Some(POPUP + 205)] {
            let id = WidgetId::from_tag(WidgetId::new(slot, item).tag()).unwrap();
            assert_eq!((id.slot(), id.item()), (Some(slot), item));
        }
    }
}

#[test]
fn widget_internal_parts_are_not_host_tags() {
    assert_eq!(WidgetId::from_tag(5), None);
}
