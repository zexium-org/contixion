//! アプリ殻: GPU 初期化と表示、文字の測定と描画の積み込み、アクセシビリティ根。

use std::cell::RefCell;
use std::time::{Duration, Instant};

use contixion_gpu::{Device, Gpu, GpuError, Presenter, Queue, Renderer, RendererError, Texture};
use contixion_layout::{Layout, Tree};
use contixion_platform::Window;
use contixion_platform::accesskit::{Node, NodeId, Role, TreeId, TreeInfo, TreeUpdate};
use contixion_platform::blink::until_toggle;
use contixion_text::{FontSystem, Scene, SceneError, Shaper, TextStyle};
use contixion_widgets::view::{Measure, Placed, PlacedIcon, TextRun};

/// `Gfx` の失敗。GPU 取得・表示と描画のどちらで失敗したかを保持する。
#[derive(Debug, thiserror::Error)]
pub enum GfxError {
    #[error(transparent)]
    Gpu(#[from] GpuError),
    #[error(transparent)]
    Renderer(#[from] RendererError),
}

/// ウィンドウの描画面。
pub struct Gfx<'w> {
    renderer: Renderer,
    presenter: Presenter<'w>,
}

impl<'w> Gfx<'w> {
    /// GPU を初期化する。
    ///
    /// # Errors
    ///
    /// アダプタ・デバイス・Surface の取得、パイプライン作成に失敗した場合
    /// `GfxError` を返す。
    pub fn open(window: &'w Window) -> Result<Self, GfxError> {
        let (gpu, presenter) = Gpu::request_with_surface(window, window.size())?;
        Ok(Self {
            renderer: Renderer::new(gpu.device, gpu.queue)?,
            presenter,
        })
    }

    /// `View::image` が描く画像の作成に使う GPU。
    #[must_use]
    pub const fn gpu(&self) -> (&Device, &Queue) {
        self.renderer.gpu()
    }

    /// `View::image` が描く画像を差し替える。
    ///
    /// # Errors
    ///
    /// `image` がサンプル可能でない場合 `GfxError` を返す。
    pub fn set_image(&mut self, image: Option<&Texture>) -> Result<(), GfxError> {
        Ok(self.renderer.set_image(image)?)
    }

    /// # Errors
    ///
    /// Surface のサイズ変更に失敗した場合 `GfxError` を返す。
    pub fn resize(&mut self, size: [u32; 2]) -> Result<(), GfxError> {
        Ok(self.presenter.resize(size)?)
    }

    /// `tree` と `scene` を描いて表示する。表示した場合は `Ok(true)`。
    ///
    /// # Errors
    ///
    /// グリフの所属ノードが範囲外、GPU 資源の確保・書き込み・提出・表示に
    /// 失敗した場合 `GfxError` を返す。失敗したフレームは表示されない。
    pub fn present(
        &mut self,
        tree: &Tree,
        size: [u32; 2],
        scene: &Scene,
    ) -> Result<bool, GfxError> {
        self.renderer.load_with_text(tree, size, Some(scene))?;
        self.renderer.draw()?;
        Ok(self.presenter.present(&self.renderer)?)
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
    ///
    /// # Errors
    ///
    /// アトラス満杯等で積めなかった行・アイコンがある場合、最初に起きた
    /// `SceneError` を返す。積めた分は `scene` に残る (行単位では原子的に
    /// 取り消される)。整形に失敗した行は従来どおり飛ばす。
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
            // 矩形が正方形でない場合も、短辺に合わせて中央へ置く。
            // 幅だけで描くと高さ方向へはみ出し、クリップで潰れて見える。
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

/// `Typesetter::push_scene` が描く 1 フレーム分の配置。
pub struct Drawn<'a> {
    pub tree: &'a Tree,
    pub layout: &'a Layout,
    pub placed: &'a [Placed],
    pub icons: &'a [PlacedIcon],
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
