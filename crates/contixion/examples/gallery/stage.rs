pub(super) const HEADER_H: f32 = 60.0;
/// ヘッダの左右の余白 (論理 px)。
pub(super) const HEADER_INSET: f32 = 20.0;
pub(super) const FOOTER_H: f32 = 40.0;

/// 見本の `Table` の全高 (論理 px)。
pub(super) const TABLE_HEIGHT: f32 = 200.0;
pub(super) const PICKER_OPTIONS: [&str; 3] = ["Option 1", "Option 2", "Option 3"];
/// 内部ドラッグで `ListView` の行を運ぶ種類。
pub(super) const ROW_KIND: u32 = 1;
/// 端スクロールの最大速度 (論理 px / 秒)。
pub(super) const EDGE_SPEED_MAX: f32 = 900.0;
/// `LevelMeter` を進める間隔。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Stage {
    W1,
    W2,
    W3,
    W4,
    W5,
    M1,
    M3,
    M4,
    M5,
}

impl Stage {
    /// ヘッダの並び順。
    pub(super) const ALL: [Self; 9] = [
        Self::W1,
        Self::W2,
        Self::W3,
        Self::W4,
        Self::W5,
        Self::M1,
        Self::M3,
        Self::M4,
        Self::M5,
    ];

    pub(super) const fn label(self) -> &'static str {
        match self {
            Self::W1 => "W1: 基本",
            Self::W2 => "W2: フォーム",
            Self::W3 => "W3: オーバーレイ",
            Self::W4 => "W4: ナビゲーション",
            Self::W5 => "W5: カラー",
            Self::M1 => "M1: スクロール",
            Self::M3 => "M3: 選択",
            Self::M4 => "M4: メニュー",
            Self::M5 => "M5: 仮想化・DnD",
        }
    }

    /// 数字キー `1` から始まる、`ALL` の添字の段階。
    pub(super) fn from_shortcut(text: &str) -> Option<Self> {
        let digit = text.parse::<u8>().ok().filter(|_| text.len() == 1)?;
        Self::ALL.get(usize::from(digit.checked_sub(1)?)).copied()
    }

    /// `ALL` の順で `step` 先の段階。末尾の次は先頭。
    pub(super) fn shifted(self, step: usize) -> Self {
        let at = Self::ALL
            .iter()
            .position(|&stage| stage == self)
            .unwrap_or(0);
        Self::ALL
            .get((at + step) % Self::ALL.len())
            .copied()
            .unwrap_or(self)
    }

    pub(super) fn next(self) -> Self {
        self.shifted(1)
    }

    pub(super) fn prev(self) -> Self {
        self.shifted(Self::ALL.len() - 1)
    }
}

pub(super) const VIRTUAL_ROWS: usize = 100_000;
pub(super) const TABLE_ROWS: usize = 10_000;
pub(super) const VIRTUAL_SIZE: [f32; 2] = [320.0, 240.0];
/// 見本の木の節点数。id `i` の子は `4i + 1..=4i + 4` (節点数未満)。
pub(super) const TREE_NODES: u64 = 100_000;
