use super::*;

impl Renderer {
    /// 1 フレーム分のパスを発行する。
    /// 前回の `draw` 以降にグリフが書き換わっていれば、先頭で `emit_glyph` パスが命令を展開する。
    ///
    /// # Errors
    ///
    /// `load` 済みでない場合 `RendererError::NotLoaded`、未知のパス名の場合
    /// `RendererError::UnknownStage`、提出に失敗した場合 `RendererError::Ngpu`。
    pub fn draw(&self) -> Result<SubmissionIndex, RendererError> {
        let s = self.loaded()?;
        trace!("draw: encoding");
        let commands = self.encode_frame(s, &STAGES)?;
        trace!("draw: submitting");
        let index = self.queue.submit([commands])?;
        trace!("draw: submitted");
        Ok(index)
    }

    /// `stages` を順に発行するコマンドを作る。展開待ちのグリフがあれば先頭に `emit_glyph` を置き、
    /// 成功したときだけ展開待ちを解除する。
    ///
    /// 全 dispatch は 1 pass 内。段間依存は `declare_uses` の宣言から
    /// submit 時に導出される (計画書 §7)。
    pub(super) fn encode_frame(
        &self,
        s: &State,
        stages: &[&str],
    ) -> Result<CommandBuffer, RendererError> {
        let mut encoder = self.device.create_command_encoder(Some("contixion-frame"));
        encoder.clear_buffer(&s.tile_count, 0, None);
        encoder.clear_buffer(&s.stats, 0, None);
        {
            let mut pass = encoder.begin_compute_pass(Some("contixion"));
            if s.glyphs_pending.load(Ordering::Acquire) {
                self.encode_glyph_expansion(&mut pass, s);
            }
            for stage in stages {
                self.encode_stage(&mut pass, s, stage)?;
            }
        }
        s.glyphs_pending.store(false, Ordering::Release);
        Ok(encoder.finish()?)
    }

    fn encode_glyph_expansion(&self, pass: &mut ComputePass<'_>, s: &State) {
        if s.glyph_count == 0 {
            return;
        }
        let (x, y) = split_groups(groups_count(s.glyph_count, WORKGROUP));
        dispatch(
            pass,
            &self.pipelines.emit_glyph,
            &[s.ids.cmds, s.ids.glyphs, s.ids.glyph_clips],
            s.frame_ids[0],
            &[
                ResourceUse::buffer(&s.glyphs, Access::READ),
                ResourceUse::buffer(&s.glyph_clips, Access::READ),
                ResourceUse::buffer(&s.cmds, Access::WRITE),
            ],
            x,
            y,
        );
    }

    pub(super) fn loaded(&self) -> Result<&State, RendererError> {
        self.state.as_ref().ok_or(RendererError::NotLoaded)
    }

    fn encode_stage(
        &self,
        pass: &mut ComputePass<'_>,
        s: &State,
        pass_name: &str,
    ) -> Result<(), RendererError> {
        trace!("encode stage {pass_name}");
        let p = &self.pipelines;
        let ids = &s.ids;
        let per_node = groups_count(s.node_count, WORKGROUP);
        let tile_total = s.tiles[0] * s.tiles[1];
        let cmd_groups = split_groups(s.node_count + s.glyph_count);
        match pass_name {
            "measure" => {
                for (l, level) in s.levels.iter().enumerate().rev() {
                    let (x, y) = split_groups(level[1]);
                    dispatch(
                        pass,
                        &p.measure,
                        &[ids.nodes, ids.order, ids.children, ids.natural],
                        s.frame_ids[l + 1],
                        &[
                            ResourceUse::buffer(&s.nodes, Access::READ),
                            ResourceUse::buffer(&s.order, Access::READ),
                            ResourceUse::buffer(&s.children, Access::READ),
                            ResourceUse::buffer(&s.natural, Access::READ | Access::WRITE),
                        ],
                        x,
                        y,
                    );
                }
            }
            "place" => {
                for (l, level) in s.levels.iter().enumerate() {
                    let (x, y) = split_groups(level[1]);
                    dispatch(
                        pass,
                        &p.place,
                        &[ids.nodes, ids.order, ids.children, ids.natural, ids.rects],
                        s.frame_ids[l + 1],
                        &[
                            ResourceUse::buffer(&s.nodes, Access::READ),
                            ResourceUse::buffer(&s.order, Access::READ),
                            ResourceUse::buffer(&s.children, Access::READ),
                            ResourceUse::buffer(&s.natural, Access::READ),
                            ResourceUse::buffer(&s.rects, Access::READ | Access::WRITE),
                        ],
                        x,
                        y,
                    );
                }
            }
            "clip" => dispatch(
                pass,
                &p.clip,
                &[ids.nodes, ids.paints, ids.rects, ids.clips],
                s.frame_ids[0],
                &[
                    ResourceUse::buffer(&s.nodes, Access::READ),
                    ResourceUse::buffer(&s.paints, Access::READ),
                    ResourceUse::buffer(&s.rects, Access::READ),
                    ResourceUse::buffer(&s.clips, Access::WRITE),
                ],
                per_node,
                1,
            ),
            "emit" => dispatch(
                pass,
                &p.emit,
                &[
                    ids.nodes, ids.paints, ids.rects, ids.clips, ids.cmds, ids.slots,
                ],
                s.frame_ids[0],
                &[
                    ResourceUse::buffer(&s.nodes, Access::READ),
                    ResourceUse::buffer(&s.paints, Access::READ),
                    ResourceUse::buffer(&s.rects, Access::READ),
                    ResourceUse::buffer(&s.clips, Access::READ),
                    ResourceUse::buffer(&s.slots, Access::READ),
                    ResourceUse::buffer(&s.cmds, Access::WRITE),
                ],
                per_node,
                1,
            ),
            "bin_count" => dispatch(
                pass,
                &p.bin_count,
                &[ids.cmds, ids.tile_count],
                s.frame_ids[0],
                &[
                    ResourceUse::buffer(&s.cmds, Access::READ),
                    ResourceUse::buffer(&s.tile_count, Access::READ | Access::WRITE),
                ],
                cmd_groups.0,
                cmd_groups.1,
            ),
            "scan" => dispatch(
                pass,
                &p.scan,
                &[ids.tile_count, ids.tile_start],
                s.frame_ids[0],
                &[
                    ResourceUse::buffer(&s.tile_count, Access::READ | Access::WRITE),
                    ResourceUse::buffer(&s.tile_start, Access::WRITE),
                ],
                1,
                1,
            ),
            "bin_fill" => dispatch(
                pass,
                &p.bin_fill,
                &[
                    ids.cmds,
                    ids.tile_count,
                    ids.tile_start,
                    ids.tile_list,
                    ids.stats,
                ],
                s.frame_ids[0],
                &[
                    ResourceUse::buffer(&s.cmds, Access::READ),
                    ResourceUse::buffer(&s.tile_start, Access::READ),
                    ResourceUse::buffer(&s.tile_count, Access::READ | Access::WRITE),
                    ResourceUse::buffer(&s.tile_list, Access::WRITE),
                    ResourceUse::buffer(&s.stats, Access::READ | Access::WRITE),
                ],
                cmd_groups.0,
                cmd_groups.1,
            ),
            "bin_sort" => dispatch(
                pass,
                &p.bin_sort,
                &[ids.tile_count, ids.tile_start, ids.tile_list],
                s.frame_ids[0],
                &[
                    ResourceUse::buffer(&s.tile_count, Access::READ),
                    ResourceUse::buffer(&s.tile_start, Access::READ),
                    ResourceUse::buffer(&s.tile_list, Access::READ | Access::WRITE),
                ],
                groups_count(tile_total, WORKGROUP),
                1,
            ),
            "raster" => dispatch(
                pass,
                &p.raster,
                &[
                    ids.cmds,
                    ids.tile_count,
                    ids.tile_start,
                    ids.tile_list,
                    ids.target,
                    ids.atlas,
                    texture_id(&self.image, ResourceAccess::Read, "image")?,
                ],
                s.frame_ids[0],
                &[
                    ResourceUse::buffer(&s.cmds, Access::READ),
                    ResourceUse::buffer(&s.tile_count, Access::READ),
                    ResourceUse::buffer(&s.tile_start, Access::READ),
                    ResourceUse::buffer(&s.tile_list, Access::READ),
                    ResourceUse::texture(&s.atlas, Access::READ | Access::SAMPLED),
                    ResourceUse::texture(&self.image, Access::READ | Access::SAMPLED),
                    ResourceUse::texture(&s.target, Access::Write),
                ],
                s.tiles[0],
                s.tiles[1],
            ),
            unknown => return Err(RendererError::UnknownStage(unknown.to_string())),
        }
        Ok(())
    }

    /// 描画結果のテクスチャ (`Rgba8Unorm`)。`load` 前は `None`。
    #[must_use]
    pub(crate) fn target(&self) -> Option<&Texture> {
        self.state.as_ref().map(|s| &s.target)
    }
}
