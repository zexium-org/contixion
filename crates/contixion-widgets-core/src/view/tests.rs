use accesskit::{HasPopup, NodeId as AccessNodeId, Role};

use contixion_icons::IconName;

use super::types::{Aria, View};

#[test]
fn icon_node_does_not_shrink() {
    let view = View::icon(IconName::Color, 18.0, [1.0; 4]);
    assert_eq!(view.layout.size, [18.0, 18.0]);
    assert_eq!(view.layout.shrink, 0.0);
}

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

#[test]
fn opacity_multiplies_alpha_recursively() {
    let view = View::boxed()
        .fill([1.0, 0.0, 0.0, 0.8])
        .border(1.0, [0.0, 1.0, 0.0, 0.5])
        .shadow([0.0, 0.0, 0.0, 0.4], [0.0, 2.0], 4.0, 0.0)
        .with(View::text("x", 12.0, 400.0, [0.0, 0.0, 1.0, 0.6]))
        .opacity(0.5);
    assert!((view.paint.fill[3] - 0.4).abs() < 1e-6);
    assert!((view.paint.fill_end[3] - 0.4).abs() < 1e-6);
    assert!((view.paint.border_color[3] - 0.25).abs() < 1e-6);
    assert!((view.paint.shadow_color[3] - 0.2).abs() < 1e-6);
    let text = view.children[0].text.as_ref().expect("text");
    assert!((text.color[3] - 0.3).abs() < 1e-6);
    // 1.0 は恒等、範囲外は丸める。
    let solid = View::boxed().fill([1.0, 0.0, 0.0, 0.8]).opacity(2.0);
    assert_eq!(solid.paint.fill[3], 0.8);
    let clear = View::boxed().fill([1.0, 0.0, 0.0, 0.8]).opacity(-1.0);
    assert_eq!(clear.paint.fill[3], 0.0);
}
