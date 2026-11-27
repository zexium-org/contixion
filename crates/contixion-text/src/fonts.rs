use std::collections::HashMap;
use std::collections::hash_map::Entry;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use fontique::{
    Blob, Collection, CollectionOptions, FallbackKey, FamilyId, GenericFamily, QueryFamily,
    QueryStatus, Script, SourceCache,
};
use harfrust::font::Font;

static NEXT_ID: AtomicU64 = AtomicU64::new(0);

#[derive(Debug, thiserror::Error)]
pub enum FontError {
    #[error("no usable font: {0}")]
    NoFont(String),
    #[error("font data unreadable: {0:?}")]
    Unreadable(FontId),
    #[error("glyph id {0} exceeds u16")]
    GlyphIdRange(u32),
}

/// フォントデータの識別子 (blob の ID と面番号)。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct FontId {
    blob: u64,
    index: u32,
}

impl FontId {
    /// フォントデータを持たないテスト用の識別子。
    #[cfg(test)]
    pub(crate) const fn synthetic() -> Self {
        Self { blob: 0, index: 0 }
    }
}

struct Face {
    blob: Blob<u8>,
    index: u32,
    family: FamilyId,
    font: Font,
}

/// fontique が列挙・フォールバックを行うフォント集合。既定フォントは `sans-serif` の先頭。
pub struct FontSystem {
    id: u64,
    collection: Collection,
    cache: SourceCache,
    default: FontId,
    faces: HashMap<FontId, Face>,
    instances: HashMap<(FontId, u32), Font>,
    char_font: HashMap<char, FontId>,
}

fn script_of(ch: char) -> Script {
    Script::from_bytes(harfrust::unicode::script(ch as u32).tag().to_be_bytes())
}

impl FontSystem {
    /// # Errors
    ///
    /// 既定フォントを列挙できない場合 `FontError::NoFont`、読み込めない場合 `FontError::Unreadable` を返す。
    pub fn system() -> Result<Self, FontError> {
        Self::with_default_family(None)
    }

    /// `family` を既定フォントにする。`None` は `sans-serif`。
    ///
    /// # Errors
    ///
    /// 既定フォントを列挙できない場合 `FontError::NoFont`、読み込めない場合 `FontError::Unreadable` を返す。
    pub fn with_default_family(family: Option<&str>) -> Result<Self, FontError> {
        let mut collection = Collection::new(CollectionOptions {
            system_fonts: true,
            ..CollectionOptions::default()
        });
        let mut cache = SourceCache::new_shared();
        let first = {
            let mut query = collection.query(&mut cache);
            match family {
                Some(name) => query.set_families([QueryFamily::Named(name)]),
                None => query.set_families([GenericFamily::SansSerif]),
            }
            let mut found = None;
            query.matches_with(|f| {
                found = Some(f.clone());
                QueryStatus::Stop
            });
            found
        };
        let first =
            first.ok_or_else(|| FontError::NoFont(family.unwrap_or("sans-serif").into()))?;
        let mut system = Self {
            id: NEXT_ID.fetch_add(1, Ordering::Relaxed),
            collection,
            cache,
            default: FontId {
                blob: first.blob.id(),
                index: first.index,
            },
            faces: HashMap::new(),
            instances: HashMap::new(),
            char_font: HashMap::new(),
        };
        system.register(&first)?;
        Ok(system)
    }

    fn register(&mut self, f: &fontique::QueryFont) -> Result<FontId, FontError> {
        let id = FontId {
            blob: f.blob.id(),
            index: f.index,
        };
        if let Entry::Vacant(slot) = self.faces.entry(id) {
            let font = Font::new(
                Arc::new(f.blob.clone()) as Arc<dyn AsRef<[u8]> + Send + Sync>,
                f.index,
            )
            .ok_or(FontError::Unreadable(id))?;
            slot.insert(Face {
                blob: f.blob.clone(),
                index: f.index,
                family: f.family.0,
                font,
            });
        }
        Ok(id)
    }

    /// プロセス内で一意な識別子。`FontId` はこの値が等しい `FontSystem` の間でのみ有効。
    #[must_use]
    pub const fn id(&self) -> u64 {
        self.id
    }

    #[must_use]
    pub const fn default_font(&self) -> FontId {
        self.default
    }

    pub fn family(&mut self, font: FontId) -> Option<String> {
        let id = self.faces.get(&font)?.family;
        self.collection.family_name(id).map(str::to_owned)
    }

    fn face(&self, id: FontId) -> Result<&Face, FontError> {
        self.faces.get(&id).ok_or(FontError::Unreadable(id))
    }

    /// 面のバイト列と面番号。
    ///
    /// # Errors
    ///
    /// `id` が登録されていない場合 `FontError::Unreadable` を返す。
    pub fn data(&self, id: FontId) -> Result<(Blob<u8>, u32), FontError> {
        let face = self.face(id)?;
        Ok((face.blob.clone(), face.index))
    }

    /// `wght` 軸を設定したフォント。軸を持たないフォントは既定位置のまま。
    ///
    /// # Errors
    ///
    /// `id` が登録されていない場合 `FontError::Unreadable` を返す。
    pub fn instance(&mut self, id: FontId, weight: f32) -> Result<&Font, FontError> {
        let key = (id, weight.to_bits());
        if !self.instances.contains_key(&key) {
            let font = self
                .face(id)?
                .font
                .instance_builder()
                .variations([("wght", weight)])
                .build();
            self.instances.insert(key, font);
        }
        self.instances.get(&key).ok_or(FontError::Unreadable(id))
    }

    /// `instance` で準備済みのフォント。共有参照だけで読めるため、複数スレッドから使える。
    pub(crate) fn prepared_instance(&self, id: FontId, weight: f32) -> Option<&Font> {
        self.instances.get(&(id, weight.to_bits()))
    }

    #[must_use]
    pub fn has_glyph(&self, id: FontId, ch: char) -> bool {
        self.face(id)
            .ok()
            .and_then(|f| {
                swash::FontRef::from_index(f.blob.as_ref(), f.index as usize)
                    .map(|r| r.charmap().map(ch) != 0)
            })
            .unwrap_or(false)
    }

    /// 既定フォントを先頭に、スクリプトとロケールに対する fontique のフォールバック順で
    /// `ch` を持つ最初のフォント。無ければ既定フォント。
    pub fn font_for(&mut self, ch: char) -> FontId {
        if let Some(&id) = self.char_font.get(&ch) {
            return id;
        }
        let id = if self.has_glyph(self.default, ch) {
            self.default
        } else {
            self.fallback(ch).unwrap_or(self.default)
        };
        self.char_font.insert(ch, id);
        id
    }

    fn fallback(&mut self, ch: char) -> Option<FontId> {
        let found = {
            let mut query = self.collection.query(&mut self.cache);
            query.set_families([GenericFamily::SansSerif]);
            query.set_fallbacks(FallbackKey::new(script_of(ch), None));
            let mut found = None;
            query.matches_with(|f| {
                if f.charmap().is_some_and(|m| m.map(ch).is_some()) {
                    found = Some(f.clone());
                    QueryStatus::Stop
                } else {
                    QueryStatus::Continue
                }
            });
            found
        }?;
        self.register(&found).ok()
    }
}
