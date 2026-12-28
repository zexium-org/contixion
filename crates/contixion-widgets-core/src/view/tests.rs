use accesskit::{HasPopup, NodeId as AccessNodeId, Role};

use super::types::{Aria, View};

#[test]
fn aria_is_collected_in_preorder_and_converts_to_accesskit() {
    let trigger = Aria::new(Role::Button)
        .expanded(true)
        .has_popup(HasPopup::Menu);
    let view = View::column()
        .with(View::boxed().aria(trigger))
        .with(View::boxed().aria(Aria::new(Role::Menu)));
    let built = view.build(&|_| [0.0, 0.0]).expect("build");
    let roles: Vec<Role> = built.aria.iter().map(|placed| placed.aria.role).collect();
    assert_eq!(roles, [Role::Button, Role::Menu]);
    assert_eq!(built.aria[0].aria, trigger);

    let popup = AccessNodeId(42);
    let node = trigger.accesskit_node(Some(popup));
    assert_eq!(node.role(), Role::Button);
    assert_eq!(node.is_expanded(), Some(true));
    assert_eq!(node.has_popup(), Some(HasPopup::Menu));
    assert_eq!(node.controls(), [popup]);
    assert!(trigger.accesskit_node(None).controls().is_empty());
}
