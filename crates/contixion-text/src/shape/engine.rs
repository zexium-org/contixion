use super::*;

impl Shaper {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// 1 行をシェーピングする。`text` は改行を含まない。改行は `wrap` が処理する。
    ///
    /// # Errors
    ///
    /// フォントを読み込めない場合 `TextError::Font`、シェーピングに失敗した場合 `TextError::Shape` を返す。
    pub fn shape(
        &mut self,
        fonts: &mut FontSystem,
        text: &str,
        style: &TextStyle,
    ) -> Result<ShapedLine, TextError> {
        if let Some(line) = self.shape_symbols(fonts, text, *style)? {
            return Ok(line);
        }
        let key = style_key(*style);
        if let Some(line) = self.cache.get(fonts.id(), key, text) {
            return Ok(line);
        }
        let line = self.shape_miss(fonts, text, *style)?;
        self.cache.insert(key, text, line.clone());
        Ok(line)
    }

    /// 複数の行を同じ `style` でシェーピングする。結果は `texts` と同じ順序で、各行の結果は
    /// `shape` と一致する。キャッシュ済みの行・重複する行は再計算せず、残りの行を複数スレッドで処理する。
    /// 空白区切りで単語単位に分割できる行は単語キャッシュを使うため、呼び出しスレッドで処理する。
    ///
    /// # Errors
    ///
    /// フォントを読み込めない場合 `TextError::Font`、シェーピングに失敗した場合 `TextError::Shape` を返す。
    pub fn shape_many(
        &mut self,
        fonts: &mut FontSystem,
        texts: &[&str],
        style: &TextStyle,
    ) -> Result<Vec<ShapedLine>, TextError> {
        enum Slot {
            Ready(ShapedLine),
            Pending(usize),
        }
        let key = style_key(*style);
        let fonts_id = fonts.id();
        let mut slots = Vec::with_capacity(texts.len());
        let mut unique: Vec<&str> = Vec::new();
        let mut unique_of: HashMap<&str, usize> = HashMap::new();
        for &text in texts {
            let ready = if is_token_line(text) {
                Some(self.shape(fonts, text, style)?)
            } else if let Some(line) = self.shape_symbols(fonts, text, *style)? {
                Some(line)
            } else {
                self.cache.get(fonts_id, key, text)
            };
            slots.push(ready.map_or_else(
                || {
                    Slot::Pending(*unique_of.entry(text).or_insert_with(|| {
                        unique.push(text);
                        unique.len() - 1
                    }))
                },
                Slot::Ready,
            ));
        }
        let shaped = if unique.is_empty() {
            Vec::new()
        } else {
            let metrics = line_metrics(fonts, *style)?;
            let plans = unique
                .iter()
                .map(|text| plan(fonts, text, style.weight))
                .collect::<Result<Vec<_>, _>>()?;
            let shared: &FontSystem = fonts;
            let tasks = unique
                .iter()
                .zip(plans)
                .map(|(text, parts)| {
                    Ok(Task {
                        text,
                        runs: runs_of(shared, parts, style.weight)?,
                    })
                })
                .collect::<Result<Vec<_>, FontError>>()?;
            shape_tasks(&mut self.buffer, &tasks, *style, metrics)?
        };
        for (text, line) in unique.iter().zip(&shaped) {
            self.cache.insert(key, text, line.clone());
        }
        Ok(slots
            .into_iter()
            .filter_map(|slot| match slot {
                Slot::Ready(line) => Some(line),
                Slot::Pending(at) => shaped.get(at).cloned(),
            })
            .collect())
    }

    /// 数字・記号だけの行を、シェーピングせずに並べる。対象外の行、または直接配置の前提を満たさない
    /// フォントでは `None`。
    pub(super) fn shape_symbols(
        &mut self,
        fonts: &mut FontSystem,
        text: &str,
        style: TextStyle,
    ) -> Result<Option<ShapedLine>, TextError> {
        if text.is_empty() || !text.chars().all(is_symbol) {
            return Ok(None);
        }
        let key = (fonts.id(), style_key(style));
        if !self.symbols.contains_key(&key) {
            if self.symbols.len() >= SYMBOL_TABLES {
                self.symbols.clear();
            }
            let table = self.build_symbol_table(fonts, style)?;
            self.symbols.insert(key, table);
        }
        Ok(self
            .symbols
            .get(&key)
            .and_then(Option::as_ref)
            .map(|table| table.line(text, style)))
    }

    fn build_symbol_table(
        &mut self,
        fonts: &mut FontSystem,
        style: TextStyle,
    ) -> Result<Option<SymbolTable>, TextError> {
        let font = fonts.default_font();
        let mut entries = Vec::with_capacity(SYMBOLS.len());
        let mut metrics = None;
        for ch in SYMBOLS {
            let line = self.shape_uncached(fonts, &ch.to_string(), style)?;
            let [g] = line.glyphs.as_slice() else {
                return Ok(None);
            };
            if g.font != font || g.rtl || g.cluster != 0 || !same(g.x, 0.0) {
                return Ok(None);
            }
            entries.push(Template {
                glyph: g.glyph,
                y: g.y,
                advance: g.advance,
            });
            metrics = metrics.or(Some(Metrics {
                ascent: line.ascent,
                descent: line.descent,
                leading: line.leading,
            }));
        }
        for (a, first) in SYMBOLS.iter().enumerate() {
            for (b, second) in SYMBOLS.iter().enumerate() {
                let pair: String = [*first, *second].iter().collect();
                let line = self.shape_uncached(fonts, &pair, style)?;
                let ([ga, gb], Some(ta), Some(tb)) =
                    (line.glyphs.as_slice(), entries.get(a), entries.get(b))
                else {
                    return Ok(None);
                };
                let independent = ga.glyph == ta.glyph
                    && gb.glyph == tb.glyph
                    && ga.cluster == 0
                    && gb.cluster == 1
                    && same(ga.x, 0.0)
                    && same(ga.y, ta.y)
                    && same(ga.advance, ta.advance)
                    && same(gb.x, ta.advance)
                    && same(gb.y, tb.y)
                    && same(gb.advance, tb.advance);
                if !independent {
                    return Ok(None);
                }
            }
        }
        Ok(metrics.map(|metrics| SymbolTable {
            font,
            entries,
            metrics,
        }))
    }

    /// 行キャッシュに無い行。単語単位に分割できてフォントが既定の 1 つだけなら単語キャッシュを使う。
    fn shape_miss(
        &mut self,
        fonts: &mut FontSystem,
        text: &str,
        style: TextStyle,
    ) -> Result<ShapedLine, TextError> {
        if is_token_line(text) {
            let parts = split(fonts, text, 0..text.len());
            if matches!(parts.as_slice(), [(_, font)] if *font == fonts.default_font()) {
                return self.shape_tokens(fonts, text, style);
            }
        }
        self.shape_uncached(fonts, text, style)
    }

    pub(super) fn shape_tokens(
        &mut self,
        fonts: &mut FontSystem,
        text: &str,
        style: TextStyle,
    ) -> Result<ShapedLine, TextError> {
        let key = style_key(style);
        let mut glyphs = Vec::new();
        let mut pen = 0.0f32;
        let mut offset = 0usize;
        let mut metrics = None;
        for token in text.split_inclusive(' ') {
            let shaped = self.token_line(fonts, key, token, style)?;
            glyphs.extend(shaped.glyphs.iter().map(|g| ShapedGlyph {
                x: g.x + pen,
                cluster: g.cluster + usize_u32(offset),
                ..*g
            }));
            pen += shaped.width;
            offset += token.len();
            metrics = metrics.or(Some(Metrics {
                ascent: shaped.ascent,
                descent: shaped.descent,
                leading: shaped.leading,
            }));
        }
        let metrics = match metrics {
            Some(metrics) => metrics,
            None => line_metrics(fonts, style)?,
        };
        Ok(ShapedLine {
            glyphs,
            width: pen,
            ascent: metrics.ascent,
            descent: metrics.descent,
            leading: metrics.leading,
            style,
            range: 0..text.len(),
        })
    }

    fn token_line(
        &mut self,
        fonts: &mut FontSystem,
        key: StyleKey,
        token: &str,
        style: TextStyle,
    ) -> Result<ShapedLine, TextError> {
        if let Some(line) = self.tokens.get(fonts.id(), key, token) {
            return Ok(line);
        }
        let line = self.shape_uncached(fonts, token, style)?;
        self.tokens.insert(key, token, line.clone());
        Ok(line)
    }

    pub(super) fn shape_uncached(
        &mut self,
        fonts: &mut FontSystem,
        text: &str,
        style: TextStyle,
    ) -> Result<ShapedLine, TextError> {
        let metrics = line_metrics(fonts, style)?;
        let parts = plan(fonts, text, style.weight)?;
        let runs = runs_of(fonts, parts, style.weight)?;
        shape_runs(&mut self.buffer, text, &runs, style, metrics)
    }

    /// UAX #14 の改行機会で `max_width` 以内に折り返す。
    /// 区間の幅は区間単独のシェーピングで求め、区間境界をまたぐカーニングは含めない。
    ///
    /// # Errors
    ///
    /// フォントを読み込めない場合 `TextError::Font`、シェーピングに失敗した場合 `TextError::Shape` を返す。
    pub fn wrap(
        &mut self,
        fonts: &mut FontSystem,
        text: &str,
        style: &TextStyle,
        max_width: f32,
    ) -> Result<Vec<ShapedLine>, TextError> {
        let mut lines = Vec::new();
        let mut line_start = 0usize;
        let mut seg_start = 0usize;
        let mut used = 0.0f32;
        for (end, opportunity) in linebreaks(text) {
            let segment = text.get(seg_start..end).unwrap_or_default();
            let fit = self.shape(fonts, segment.trim_end(), style)?.width;
            let full = self.shape(fonts, segment, style)?.width;
            if used + fit > max_width && seg_start > line_start {
                lines.push(self.line(fonts, text, line_start..seg_start, *style)?);
                line_start = seg_start;
                used = 0.0;
            }
            used += full;
            seg_start = end;
            if opportunity == BreakOpportunity::Mandatory && end < text.len() {
                lines.push(self.line(fonts, text, line_start..end, *style)?);
                line_start = end;
                used = 0.0;
            }
        }
        if line_start < text.len() {
            lines.push(self.line(fonts, text, line_start..text.len(), *style)?);
        }
        Ok(lines)
    }

    fn line(
        &mut self,
        fonts: &mut FontSystem,
        text: &str,
        range: Range<usize>,
        style: TextStyle,
    ) -> Result<ShapedLine, TextError> {
        let trimmed = text.get(range.clone()).unwrap_or_default().trim_end();
        let end = range.start + trimmed.len();
        let mut line = self.shape(fonts, trimmed, &style)?;
        for g in &mut line.glyphs {
            g.cluster += usize_u32(range.start);
        }
        line.range = range.start..end;
        Ok(line)
    }
}
