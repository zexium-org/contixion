use contixion_icons::{IconData, IconName, data};
use contixion_layout::{
    AUTO, Align, Axis, FillSource, Justify, LayoutKind, LayoutNode, NodeId, Paint, TreeBuilder,
    TreeError,
};

use super::types::{
    Aria, Built, CLEAR, Collect, IconRun, Measure, Placed, PlacedAria, PlacedIcon, TextRun, View,
    scaled,
};
use crate::host::Target;

impl View {
    fn stack(axis: Axis) -> Self {
        Self::with_kind(LayoutKind::Stack, axis)
    }

    fn with_kind(kind: LayoutKind, axis: Axis) -> Self {
        Self {
            layout: LayoutNode {
                kind: kind as u32,
                axis: axis as u32,
                ..LayoutNode::default()
            },
            paint: Paint::solid(CLEAR),
            text: None,
            icon: None,
            target: None,
            aria: None,
            children: Vec::new(),
        }
    }

    #[must_use]
    pub fn row() -> Self {
        Self::stack(Axis::Row)
    }

    #[must_use]
    pub fn column() -> Self {
        Self::stack(Axis::Column)
    }

    /// With `stretch()`, only unsized children fill the parent, so lower layers do not shrink and
    /// shift.
    #[must_use]
    pub fn boxed() -> Self {
        Self::with_kind(LayoutKind::Box, Axis::Row)
    }

    #[must_use]
    pub fn clip() -> Self {
        Self::with_kind(LayoutKind::Clip, Axis::Row)
    }

    #[must_use]
    pub fn empty() -> Self {
        Self::boxed().size(0.0, 0.0)
    }

    pub fn text(text: impl Into<String>, size: f32, weight: f32, color: [f32; 4]) -> Self {
        let mut v = Self::boxed();
        v.text = Some(TextRun {
            text: text.into(),
            size,
            weight,
            color,
        });
        v
    }

    #[must_use]
    pub fn icon(name: IconName, size: f32, color: [f32; 4]) -> Self {
        Self::mask(data(name), size, color)
    }

    #[must_use]
    pub fn mask(data: &'static IconData, size: f32, color: [f32; 4]) -> Self {
        let mut v = Self::boxed().size(size, size);
        // Do not shrink icons: a non-square rect would distort them.
        v.layout.shrink = 0.0;
        v.icon = Some(IconRun { data, size, color });
        v
    }

    #[must_use]
    pub fn image(w: f32, h: f32) -> Self {
        let mut v = Self::boxed().size(w, h).fill([1.0; 4]);
        v.paint.source = FillSource::Image as u32;
        v
    }

    #[must_use]
    pub fn line(from: [f32; 2], to: [f32; 2], width: f32, color: [f32; 4]) -> Self {
        let size = [(to[0] - from[0]).abs(), (to[1] - from[1]).abs()];
        let down = (to[0] - from[0]) * (to[1] - from[1]) >= 0.0;
        let mut v = Self::boxed()
            .size(size[0], size[1])
            .at(from[0].min(to[0]), from[1].min(to[1]))
            .fill(color);
        v.paint.source = if down {
            FillSource::SegmentDown
        } else {
            FillSource::SegmentUp
        } as u32;
        v.paint.shadow_spread = width;
        v
    }

    #[must_use]
    pub const fn size(mut self, w: f32, h: f32) -> Self {
        self.layout.size = [w, h];
        self
    }

    #[must_use]
    pub const fn width(mut self, w: f32) -> Self {
        self.layout.size[0] = w;
        self
    }

    #[must_use]
    pub const fn height(mut self, h: f32) -> Self {
        self.layout.size[1] = h;
        self
    }

    #[must_use]
    pub const fn min_width(mut self, w: f32) -> Self {
        self.layout.min[0] = w;
        self
    }

    #[must_use]
    pub const fn min_height(mut self, h: f32) -> Self {
        self.layout.min[1] = h;
        self
    }

    #[must_use]
    pub const fn min_size(self, w: f32, h: f32) -> Self {
        self.min_width(w).min_height(h)
    }

    #[must_use]
    pub const fn max_width(mut self, w: f32) -> Self {
        self.layout.max[0] = w;
        self
    }

    #[must_use]
    pub const fn pad(mut self, left: f32, top: f32, right: f32, bottom: f32) -> Self {
        self.layout.padding = [left, top, right, bottom];
        self
    }

    #[must_use]
    pub const fn pad_x(self, p: f32) -> Self {
        let [_, t, _, b] = self.layout.padding;
        self.pad(p, t, p, b)
    }

    #[must_use]
    pub const fn pad_y(self, p: f32) -> Self {
        let [l, _, r, _] = self.layout.padding;
        self.pad(l, p, r, p)
    }

    #[must_use]
    pub const fn pad_all(self, p: f32) -> Self {
        self.pad(p, p, p, p)
    }

    #[must_use]
    pub const fn margin(mut self, left: f32, top: f32, right: f32, bottom: f32) -> Self {
        self.layout.margin = [left, top, right, bottom];
        self
    }

    #[must_use]
    pub const fn at(self, x: f32, y: f32) -> Self {
        self.margin(x, y, 0.0, 0.0)
    }

    #[must_use]
    pub const fn scroll(mut self, x: f32, y: f32) -> Self {
        self.layout.scroll = [x, y];
        self
    }

    #[must_use]
    pub const fn gap(mut self, g: f32) -> Self {
        self.layout.gap = g;
        self
    }

    #[must_use]
    pub const fn target(mut self, tag: u32) -> Self {
        self.target = Some(tag);
        self
    }

    #[must_use]
    pub const fn aria(mut self, aria: Aria) -> Self {
        self.aria = Some(aria);
        self
    }

    #[must_use]
    pub const fn grow(mut self, g: f32) -> Self {
        self.layout.grow = g;
        self
    }

    #[must_use]
    pub const fn border(mut self, width: f32, color: [f32; 4]) -> Self {
        self.layout.border = [width; 4];
        self.paint.border_color = color;
        self
    }

    #[must_use]
    pub const fn border_bottom(mut self, width: f32, color: [f32; 4]) -> Self {
        self.layout.border[3] = width;
        self.paint.border_color = color;
        self
    }

    #[must_use]
    pub const fn fill(mut self, color: [f32; 4]) -> Self {
        self.paint.fill = color;
        self.paint.fill_end = color;
        self
    }

    #[must_use]
    pub const fn gradient(mut self, from: [f32; 4], to: [f32; 4], angle: f32) -> Self {
        self.paint.fill = from;
        self.paint.fill_end = to;
        self.paint.gradient_angle = angle;
        self
    }

    #[must_use]
    pub const fn radius(mut self, r: f32) -> Self {
        self.paint.corner_radius = [r; 4];
        self
    }

    #[must_use]
    pub const fn radii(mut self, r: [f32; 4]) -> Self {
        self.paint.corner_radius = r;
        self
    }

    #[must_use]
    pub const fn shadow(
        mut self,
        color: [f32; 4],
        offset: [f32; 2],
        blur: f32,
        spread: f32,
    ) -> Self {
        self.paint.shadow_color = color;
        self.paint.shadow_offset = offset;
        self.paint.shadow_blur = blur;
        self.paint.shadow_spread = spread;
        self
    }

    #[must_use]
    pub const fn align_center(mut self) -> Self {
        self.layout.align = Align::Center as u32;
        self
    }

    #[must_use]
    pub const fn stretch(mut self) -> Self {
        self.layout.align = Align::Stretch as u32;
        self
    }

    #[must_use]
    pub const fn justify_center(mut self) -> Self {
        self.layout.justify = Justify::Center as u32;
        self
    }

    #[must_use]
    pub const fn justify_end(mut self) -> Self {
        self.layout.justify = Justify::End as u32;
        self
    }

    #[must_use]
    pub const fn between(mut self) -> Self {
        self.layout.justify = Justify::SpaceBetween as u32;
        self
    }

    #[must_use]
    pub fn with(mut self, child: Self) -> Self {
        self.children.push(child);
        self
    }

    #[must_use]
    pub fn with_all(mut self, children: impl IntoIterator<Item = Self>) -> Self {
        self.children.extend(children);
        self
    }

    #[must_use]
    pub fn node_count(&self) -> usize {
        1 + self.children.iter().map(Self::node_count).sum::<usize>()
    }

    pub fn node_mut(&mut self, index: usize) -> Option<&mut Self> {
        let Some(mut rest) = index.checked_sub(1) else {
            return Some(self);
        };
        for child in &mut self.children {
            let size = child.node_count();
            if rest < size {
                return child.node_mut(rest);
            }
            rest -= size;
        }
        None
    }

    /// For surface enter / exit opacity.
    #[must_use]
    pub fn opacity(mut self, alpha: f32) -> Self {
        self.opacity_in_place(alpha.clamp(0.0, 1.0));
        self
    }

    fn opacity_in_place(&mut self, alpha: f32) {
        if alpha >= 1.0 {
            return;
        }
        for color in [
            &mut self.paint.fill,
            &mut self.paint.fill_end,
            &mut self.paint.border_color,
            &mut self.paint.shadow_color,
        ] {
            color[3] *= alpha;
        }
        if let Some(text) = &mut self.text {
            text.color[3] *= alpha;
        }
        if let Some(icon) = &mut self.icon {
            icon.color[3] *= alpha;
        }
        for child in &mut self.children {
            child.opacity_in_place(alpha);
        }
    }

    #[must_use]
    pub fn scaled(mut self, k: f32) -> Self {
        self.scale_in_place(k);
        self
    }

    fn scale_in_place(&mut self, k: f32) {
        let n = &mut self.layout;
        for field in [
            &mut n.size[..],
            &mut n.min[..],
            &mut n.max[..],
            &mut n.padding[..],
            &mut n.margin[..],
            &mut n.border[..],
        ] {
            for v in field {
                *v = scaled(*v, k);
            }
        }
        n.gap = scaled(n.gap, k);
        n.basis = scaled(n.basis, k);
        for v in &mut n.scroll {
            *v *= k;
        }
        let p = &mut self.paint;
        for v in p.corner_radius.iter_mut().chain(p.shadow_offset.iter_mut()) {
            *v *= k;
        }
        p.shadow_blur *= k;
        p.shadow_spread *= k;
        if let Some(t) = &mut self.text {
            t.size *= k;
        }
        if let Some(i) = &mut self.icon {
            i.size *= k;
        }
        for c in &mut self.children {
            c.scale_in_place(k);
        }
    }

    pub(crate) fn attach(
        &self,
        tree: &mut TreeBuilder,
        parent: NodeId,
        measure: Measure<'_>,
        collect: &mut Collect,
    ) -> Result<NodeId, TreeError> {
        let mut node = self.layout;
        if let Some(run) = &self.text {
            let [w, h] = measure(run);
            if node.size[0] == AUTO {
                node.size[0] = w;
            }
            if node.size[1] == AUTO {
                node.size[1] = h;
            }
        }
        let id = tree.add(parent, node, self.paint)?;
        if let Some(run) = &self.text {
            collect.placed.push(Placed {
                node: id,
                run: run.clone(),
            });
        }
        if let Some(run) = self.icon {
            collect.icons.push(PlacedIcon { node: id, run });
        }
        if let Some(tag) = self.target {
            collect.targets.push(Target { node: id, tag });
        }
        if let Some(annotation) = self.aria {
            collect.aria.push(PlacedAria {
                node: id,
                aria: annotation,
            });
        }
        for c in &self.children {
            c.attach(tree, id, measure, collect)?;
        }
        Ok(id)
    }

    pub fn build(&self, measure: Measure<'_>) -> Result<Built, TreeError> {
        let mut tree = TreeBuilder::new(LayoutNode::default(), Paint::solid(CLEAR));
        let parent = tree.root();
        let mut collect = Collect::default();
        let root = self.attach(&mut tree, parent, measure, &mut collect)?;
        Ok(Built {
            tree: tree.build()?,
            placed: collect.placed,
            icons: collect.icons,
            targets: collect.targets,
            aria: collect.aria,
            root,
        })
    }
}
