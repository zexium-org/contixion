//! App shell: GPU setup and presentation, text measurement and drawing, accessibility root.

use std::cell::RefCell;
use std::time::{Duration, Instant};

use contixion_gpu::{
    AnyTextureKind, Device, GpuError, Presenter, Queue, Renderer, RendererError, Texture,
};
use contixion_layout::{Layout, Tree};
use contixion_platform::Window;
use contixion_platform::accesskit::{Node, NodeId, Role, TreeId, TreeInfo, TreeUpdate};
use contixion_platform::blink::until_toggle;
use contixion_text::{FontSystem, Scene, SceneError, Shaper, TextStyle};
use contixion_widgets::view::{Measure, Placed, PlacedIcon, TextRun};

#[derive(Debug, thiserror::Error)]
pub enum GfxError {
    #[error(transparent)]
    Gpu(#[from] GpuError),
    #[error(transparent)]
    Renderer(#[from] RendererError),
}

/// Renderer and presenter for one window, on the device brand `'d` issued by `Gpu::with`.
pub struct Gfx<'d> {
    renderer: Renderer<'d>,
    presenter: Presenter<'d, Window>,
}

impl<'d> Gfx<'d> {
    pub fn open(device: &Device<'d>, queue: &Queue<'d>, window: &Window) -> Result<Self, GfxError> {
        let presenter = Presenter::open(device, queue, window.clone(), window.size())?;
        Ok(Self {
            renderer: Renderer::new(device.clone(), queue.clone())?,
            presenter,
        })
    }

    #[must_use]
    pub const fn gpu(&self) -> (&Device<'d>, &Queue<'d>) {
        self.renderer.gpu()
    }

    pub fn set_image(
        &mut self,
        image: Option<&Texture<'d, AnyTextureKind>>,
    ) -> Result<(), GfxError> {
        Ok(self.renderer.set_image(image)?)
    }

    pub fn resize(&mut self, size: [u32; 2]) -> Result<(), GfxError> {
        Ok(self.presenter.resize(size)?)
    }

    pub fn present(
        &mut self,
        tree: &Tree,
        size: [u32; 2],
        scene: &Scene,
    ) -> Result<bool, GfxError> {
        self.renderer.load_with_text(tree, size, Some(scene))?;
        let _ = self.renderer.draw()?;
        Ok(self.presenter.present(&self.renderer)?)
    }
}

pub struct Typesetter {
    fonts: FontSystem,
    shaper: Shaper,
}

impl Typesetter {
    #[must_use]
    pub fn new(fonts: FontSystem) -> Self {
        Self {
            fonts,
            shaper: Shaper::new(),
        }
    }

    pub const fn parts(&mut self) -> (&mut FontSystem, &mut Shaper) {
        (&mut self.fonts, &mut self.shaper)
    }

    pub fn measuring<R>(&mut self, body: impl FnOnce(Measure<'_>) -> R) -> R {
        let cell = RefCell::new((&mut self.fonts, &mut self.shaper));
        let measure = |run: &TextRun| measure_run(&cell, run);
        body(&measure)
    }

    /// Clips to each node's `ClipRect`. Returns the first `SceneError`; lines already pushed
    /// remain.
    pub fn push_scene(&mut self, scene: &mut Scene, drawn: &Drawn<'_>) -> Result<(), SceneError> {
        let mut first_error: Option<SceneError> = None;
        let Drawn {
            tree,
            layout,
            placed,
            icons,
        } = drawn;
        let visible = |node| {
            let index = tree.index(node);
            let (Some(&rect), Some(clip)) = (layout.rects.get(index), layout.clips.get(index))
            else {
                return None;
            };
            let id = u32::try_from(index).ok()?;
            (clip.visible != 0).then_some((rect, [clip.x0, clip.y0, clip.x1, clip.y1], id))
        };
        for p in *placed {
            // Visibility first: off-screen rows (most of a long list) are never shaped.
            let Some((r, clip, id)) = visible(p.node) else {
                continue;
            };
            let style = TextStyle {
                size: p.run.size,
                weight: p.run.weight,
            };
            let Ok(line) = self.shaper.shape(&mut self.fonts, &p.run.text, &style) else {
                continue;
            };
            let baseline = r.y + (r.height - (line.ascent + line.descent)) / 2.0 + line.ascent;
            if let Err(error) =
                scene.push_line(&self.fonts, &line, [r.x, baseline], p.run.color, clip, id)
            {
                first_error.get_or_insert(error);
            }
        }
        for p in *icons {
            let Some((r, clip, id)) = visible(p.node) else {
                continue;
            };
            // Center non-square rects on the short side; using the width would overflow and get
            // clipped.
            let side = r.width.min(r.height);
            let origin = [r.x + (r.width - side) / 2.0, r.y + (r.height - side) / 2.0];
            if let Err(error) = scene.push_icon(p.run.data, side, origin, p.run.color, clip, id) {
                first_error.get_or_insert(error);
            }
        }
        match first_error {
            Some(error) => Err(error),
            None => Ok(()),
        }
    }
}

fn measure_run(cell: &RefCell<(&mut FontSystem, &mut Shaper)>, run: &TextRun) -> [f32; 2] {
    let mut guard = cell.borrow_mut();
    let (fonts, shaper) = &mut *guard;
    let style = TextStyle {
        size: run.size,
        weight: run.weight,
    };
    shaper
        .shape(fonts, &run.text, &style)
        .map_or([0.0, run.size * 1.3], |line| {
            [line.width, line.ascent + line.descent]
        })
}

pub struct Drawn<'a> {
    pub tree: &'a Tree,
    pub layout: &'a Layout,
    pub placed: &'a [Placed],
    pub icons: &'a [PlacedIcon],
}

#[must_use]
pub fn window_tree(label: &str) -> TreeUpdate {
    let root = NodeId(0);
    let mut window = Node::new(Role::Window);
    window.set_label(label);
    TreeUpdate {
        nodes: vec![(root, window)],
        tree: Some(TreeInfo::new(root)),
        tree_id: TreeId::ROOT,
        focus: root,
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Clock {
    started: Instant,
    last_input: Instant,
    last_lap: Instant,
}

#[derive(Debug, Clone, Copy)]
pub struct Lap {
    pub elapsed: Duration,
    pub since_start: Duration,
}

impl Clock {
    #[must_use]
    pub fn new() -> Self {
        let now = Instant::now();
        Self {
            started: now,
            last_input: now,
            last_lap: now,
        }
    }

    pub fn touch(&mut self) {
        self.last_input = Instant::now();
    }

    #[must_use]
    pub fn since_input(&self) -> Duration {
        self.last_input.elapsed()
    }

    pub fn lap(&mut self) -> Lap {
        let now = Instant::now();
        let lap = Lap {
            elapsed: now.duration_since(self.last_lap),
            since_start: now.duration_since(self.started),
        };
        self.last_lap = now;
        lap
    }

    #[must_use]
    pub fn deadline(&self, blink: bool, frame: Option<Duration>) -> Option<Instant> {
        let now = Instant::now();
        let blink = blink.then(|| now + until_toggle(self.since_input()));
        let frame = frame.map(|period| now + period);
        blink.into_iter().chain(frame).min()
    }
}

impl Default for Clock {
    fn default() -> Self {
        Self::new()
    }
}
