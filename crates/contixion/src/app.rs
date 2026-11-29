//! アプリ殻: GPU 初期化と表示、文字の測定と描画の積み込み、計測後の再レイアウト、アクセシビリティ根。

use std::cell::RefCell;
use std::time::{Duration, Instant};

use contixion_gpu::{Gpu, Presenter, Renderer};
use contixion_layout::{Layout, Tree, compute};
use contixion_platform::Window;
use contixion_platform::accesskit::{Node, NodeId, Role, TreeId, TreeInfo, TreeUpdate};
use contixion_platform::blink::until_toggle;
use contixion_text::{FontSystem, Scene, Shaper, TextStyle};
use contixion_widgets::num::u32_f32;
use contixion_widgets::view::{Built, Measure, Placed, PlacedIcon, TextRun, View};

/// ウィンドウの描画面。
pub struct Gfx {
    renderer: Renderer,
    presenter: Presenter,
}

impl Gfx {
    /// GPU を初期化する。失敗は標準エラーへ出して `None` を返す。
    #[must_use]
    pub fn open(window: &Window) -> Option<Self> {
        match pollster::block_on(Gpu::request_with_surface(window.clone(), window.size())) {
            Ok((gpu, presenter)) => Some(Self {
                renderer: Renderer::new(gpu.device, gpu.queue),
                presenter,
            }),
            Err(error) => {
                eprintln!("gpu init error: {error}");
                None
            }
        }
    }

    pub fn resize(&mut self, size: [u32; 2]) {
        self.presenter.resize(size);
    }

    /// `tree` と `scene` を描いて表示する。描画に失敗したら何も表示しない。
    pub fn present(&mut self, tree: &Tree, size: [u32; 2], scene: &Scene) {
        self.renderer.load_with_text(tree, size, Some(scene));
        if self.renderer.draw().is_ok() {
            self.presenter.present(&self.renderer);
        }
    }
}

/// フォントと整形器の組。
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

    /// `body` へ `TextRun` の実測寸法を返す `Measure` を貸す。
    pub fn measuring<R>(&mut self, body: impl FnOnce(Measure<'_>) -> R) -> R {
        let cell = RefCell::new((&mut self.fonts, &mut self.shaper));
        let measure = |run: &TextRun| measure_run(&cell, run);
        body(&measure)
    }

    /// テキストとアイコンを、ノード自身の `ClipRect` で切り取って `scene` へ積む。不可視のノードは積まない。
    pub fn push_scene(&mut self, scene: &mut Scene, drawn: &Drawn<'_>) {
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
            let style = TextStyle {
                size: p.run.size,
                weight: p.run.weight,
            };
            let Ok(line) = self.shaper.shape(&mut self.fonts, &p.run.text, &style) else {
                continue;
            };
            let Some((r, clip, id)) = visible(p.node) else {
                continue;
            };
            let baseline = r.y + (r.height - (line.ascent + line.descent)) / 2.0 + line.ascent;
            let _ = scene.push_line(&self.fonts, &line, [r.x, baseline], p.run.color, clip, id);
        }
        for p in *icons {
            let Some((r, clip, id)) = visible(p.node) else {
                continue;
            };
            let _ = scene.push_icon(p.run.name, r.width, [r.x, r.y], p.run.color, clip, id);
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

/// `Typesetter::push_scene` が描く 1 フレーム分の配置。
pub struct Drawn<'a> {
    pub tree: &'a Tree,
    pub layout: &'a Layout,
    pub placed: &'a [Placed],
    pub icons: &'a [PlacedIcon],
}

/// `settle` が繰り返し構築する画面。
pub trait Page {
    /// `measure` で文字を測って画面を作る。
    fn view(&self, measure: Measure<'_>) -> View;

    /// `layout` から得た寸法を状態へ送る。状態が変わったら真。
    fn absorb(&mut self, built: &Built, layout: &Layout) -> bool;

    /// 操作を受ける帯 (物理 px の [上, 下])。`size` はウィンドウの物理 px。既定は全面。
    fn band(&self, _size: [u32; 2]) -> [f32; 2] {
        [0.0, f32::INFINITY]
    }
}

/// `page` を構築して配置する。`absorb` が状態を変えたら、1 回だけ構築し直す。
pub fn settle(
    page: &mut impl Page,
    size: [u32; 2],
    measure: Measure<'_>,
) -> Option<(Built, Layout)> {
    let extent = size.map(u32_f32);
    let mut retry = true;
    loop {
        let built = page.view(measure).build(measure).ok()?;
        let layout = compute(&built.tree, extent);
        if page.absorb(&built, &layout) && retry {
            retry = false;
            continue;
        }
        return Some((built, layout));
    }
}

/// ラベルだけを持つ `Window` 根のアクセシビリティ木。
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

/// 入力時刻・周期・起動時刻と、そこから得る期限。
#[derive(Debug, Clone, Copy)]
pub struct Clock {
    started: Instant,
    last_input: Instant,
    last_lap: Instant,
}

/// `Clock::lap` の結果。
#[derive(Debug, Clone, Copy)]
pub struct Lap {
    /// 前回の `lap` からの経過。
    pub elapsed: Duration,
    /// 起動からの経過。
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

    /// 入力があったことを記録する。
    pub fn touch(&mut self) {
        self.last_input = Instant::now();
    }

    #[must_use]
    pub fn since_input(&self) -> Duration {
        self.last_input.elapsed()
    }

    /// 前回の `lap` からの経過と起動からの経過を返し、周期の起点を今にする。
    pub fn lap(&mut self) -> Lap {
        let now = Instant::now();
        let lap = Lap {
            elapsed: now.duration_since(self.last_lap),
            since_start: now.duration_since(self.started),
        };
        self.last_lap = now;
        lap
    }

    /// 次に起きる時刻。`blink` が真なら次のキャレット切替、`frame` が `Some` ならその周期の次フレーム。両方なら早い方。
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
