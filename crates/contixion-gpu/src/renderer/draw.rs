use super::*;

// Declared-use mapping from the old `Access` vocabulary: READ -> COMPUTE_STORAGE_READ,
// WRITE and READ|WRITE -> COMPUTE_STORAGE_WRITE (it includes READ; ngpu has no separate
// read-write constant), texture READ|SAMPLED -> COMPUTE_SAMPLED_READ, texture Write ->
// COMPUTE_STORAGE_WRITE.
const READ: BufferUse = BufferUse::COMPUTE_STORAGE_READ;
const WRITE: BufferUse = BufferUse::COMPUTE_STORAGE_WRITE;

impl<'d> Renderer<'d> {
    pub fn draw(&self) -> Result<SubmissionIndex<'d>, RendererError> {
        let s = self.loaded()?;
        trace!("draw: encoding");
        let (commands, pending) = self.encode_frame(s, &STAGES)?;
        trace!("draw: submitting");
        // On submission failure the uploads were not received; queue them again so
        // the next draw re-records them (shadows already advanced at `load`).
        let index = match self.queue.submit([commands]) {
            Ok(index) => index,
            Err(error) => {
                self.pending_uploads.borrow_mut().extend(pending);
                return Err(error.into());
            }
        };
        trace!("draw: submitted");
        Ok(index)
    }

    /// All dispatches share one pass; barriers are derived at submit from `declare_uses` (plan §7).
    /// Queued uploads are recorded first, into this same submission. Returns them so
    /// the caller can re-queue on submission failure; on encoding failure they are
    /// re-queued here. Pending glyph expansion is cleared only on success.
    pub(super) fn encode_frame(
        &self,
        s: &State<'d>,
        stages: &[&str],
    ) -> Result<(CommandBuffer<'d>, Vec<PendingUpload<'d>>), RendererError> {
        let pending = self.pending_uploads.take();
        match self.encode_frame_inner(s, stages, &pending) {
            Ok(commands) => {
                s.glyphs_pending.store(false, Ordering::Release);
                Ok((commands, pending))
            }
            Err(error) => {
                self.pending_uploads.borrow_mut().extend(pending);
                Err(error)
            }
        }
    }

    fn encode_frame_inner(
        &self,
        s: &State<'d>,
        stages: &[&str],
        pending: &[PendingUpload<'d>],
    ) -> Result<CommandBuffer<'d>, RendererError> {
        let mut encoder = self.device.create_command_encoder(&CommandEncoderDesc {
            label: Some("contixion-frame"),
        });
        for upload in pending {
            upload.record(&mut encoder)?;
        }
        for (buffer, label) in [(&s.tile_count, "tile_count"), (&s.stats, "stats")] {
            let slice = BufferSlice::whole(buffer)
                .try_aligned::<4>()
                .ok_or(RendererError::ClearAlignment(label))?;
            encoder.clear_buffer(&slice);
        }
        {
            let pass = encoder.begin_compute_pass(&ComputePassDesc {
                label: Some("contixion"),
            });
            let mut pass = pass.set_pipeline(&self.pipelines.measure);
            if s.glyphs_pending.load(Ordering::Acquire) {
                pass = self.encode_glyph_expansion(pass, s)?;
            }
            for stage in stages {
                pass = self.encode_stage(pass, s, stage)?;
            }
            drop(pass);
        }
        Ok(encoder.finish()?)
    }

    fn encode_glyph_expansion<'a>(
        &self,
        pass: ComputePass<'d, 'a, BoundSignature<AnySignature>>,
        s: &State<'d>,
    ) -> Result<ComputePass<'d, 'a, BoundSignature<AnySignature>>, RendererError> {
        if s.glyph_count == 0 {
            return Ok(pass);
        }
        let (x, y) = split_groups(groups_count(s.glyph_count, WORKGROUP));
        dispatch(
            pass,
            &self.pipelines.emit_glyph,
            &[s.ids.cmds, s.ids.glyphs, s.ids.glyph_clips],
            s.frame_id,
            PushWords::EMPTY,
            &[
                ResourceUse::buffer(&s.glyphs, READ),
                ResourceUse::buffer(&s.glyph_clips, READ),
                ResourceUse::buffer(&s.cmds, WRITE),
            ],
            [x, y],
        )
    }

    pub(super) fn loaded(&self) -> Result<&State<'d>, RendererError> {
        self.state.as_ref().ok_or(RendererError::NotLoaded)
    }

    fn encode_stage<'a>(
        &self,
        mut pass: ComputePass<'d, 'a, BoundSignature<AnySignature>>,
        s: &State<'d>,
        pass_name: &str,
    ) -> Result<ComputePass<'d, 'a, BoundSignature<AnySignature>>, RendererError> {
        trace!("encode stage {pass_name}");
        let p = &self.pipelines;
        let ids = &s.ids;
        let per_node = groups_count(s.node_count, WORKGROUP);
        let tile_total = s.tiles[0] * s.tiles[1];
        let cmd_groups = split_groups(s.node_count + s.glyph_count);
        match pass_name {
            "measure" => {
                for level in s.levels.iter().rev() {
                    let (x, y) = split_groups(level[1]);
                    pass = dispatch(
                        pass,
                        &p.measure,
                        &[ids.nodes, ids.order, ids.children, ids.natural],
                        s.frame_id,
                        PushWords::new(*level),
                        &[
                            ResourceUse::buffer(&s.nodes, READ),
                            ResourceUse::buffer(&s.order, READ),
                            ResourceUse::buffer(&s.children, READ),
                            ResourceUse::buffer(&s.natural, WRITE),
                        ],
                        [x, y],
                    )?;
                }
            }
            "place" => {
                for level in &s.levels {
                    let (x, y) = split_groups(level[1]);
                    pass = dispatch(
                        pass,
                        &p.place,
                        &[ids.nodes, ids.order, ids.children, ids.natural, ids.rects],
                        s.frame_id,
                        PushWords::new(*level),
                        &[
                            ResourceUse::buffer(&s.nodes, READ),
                            ResourceUse::buffer(&s.order, READ),
                            ResourceUse::buffer(&s.children, READ),
                            ResourceUse::buffer(&s.natural, READ),
                            ResourceUse::buffer(&s.rects, WRITE),
                        ],
                        [x, y],
                    )?;
                }
            }
            "clip" => {
                pass = dispatch(
                    pass,
                    &p.clip,
                    &[ids.nodes, ids.paints, ids.rects, ids.clips],
                    s.frame_id,
                    PushWords::EMPTY,
                    &[
                        ResourceUse::buffer(&s.nodes, READ),
                        ResourceUse::buffer(&s.paints, READ),
                        ResourceUse::buffer(&s.rects, READ),
                        ResourceUse::buffer(&s.clips, WRITE),
                    ],
                    [per_node, 1],
                )?;
            }
            "emit" => {
                pass = dispatch(
                    pass,
                    &p.emit,
                    &[
                        ids.nodes, ids.paints, ids.rects, ids.clips, ids.cmds, ids.slots,
                    ],
                    s.frame_id,
                    PushWords::EMPTY,
                    &[
                        ResourceUse::buffer(&s.nodes, READ),
                        ResourceUse::buffer(&s.paints, READ),
                        ResourceUse::buffer(&s.rects, READ),
                        ResourceUse::buffer(&s.clips, READ),
                        ResourceUse::buffer(&s.slots, READ),
                        ResourceUse::buffer(&s.cmds, WRITE),
                    ],
                    [per_node, 1],
                )?;
            }
            "bin_count" => {
                pass = dispatch(
                    pass,
                    &p.bin_count,
                    &[ids.cmds, ids.tile_count],
                    s.frame_id,
                    PushWords::EMPTY,
                    &[
                        ResourceUse::buffer(&s.cmds, READ),
                        ResourceUse::buffer(&s.tile_count, WRITE),
                    ],
                    [cmd_groups.0, cmd_groups.1],
                )?;
            }
            "scan" => {
                pass = dispatch(
                    pass,
                    &p.scan,
                    &[ids.tile_count, ids.tile_start],
                    s.frame_id,
                    PushWords::EMPTY,
                    &[
                        ResourceUse::buffer(&s.tile_count, WRITE),
                        ResourceUse::buffer(&s.tile_start, WRITE),
                    ],
                    [1, 1],
                )?;
            }
            "bin_fill" => {
                pass = dispatch(
                    pass,
                    &p.bin_fill,
                    &[
                        ids.cmds,
                        ids.tile_count,
                        ids.tile_start,
                        ids.tile_list,
                        ids.stats,
                    ],
                    s.frame_id,
                    PushWords::EMPTY,
                    &[
                        ResourceUse::buffer(&s.cmds, READ),
                        ResourceUse::buffer(&s.tile_start, READ),
                        ResourceUse::buffer(&s.tile_count, WRITE),
                        ResourceUse::buffer(&s.tile_list, WRITE),
                        ResourceUse::buffer(&s.stats, WRITE),
                    ],
                    [cmd_groups.0, cmd_groups.1],
                )?;
            }
            "bin_sort" => {
                pass = dispatch(
                    pass,
                    &p.bin_sort,
                    &[ids.tile_count, ids.tile_start, ids.tile_list],
                    s.frame_id,
                    PushWords::EMPTY,
                    &[
                        ResourceUse::buffer(&s.tile_count, READ),
                        ResourceUse::buffer(&s.tile_start, READ),
                        ResourceUse::buffer(&s.tile_list, WRITE),
                    ],
                    [groups_count(tile_total, WORKGROUP), 1],
                )?;
            }
            "raster" => {
                pass = dispatch(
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
                    s.frame_id,
                    PushWords::EMPTY,
                    &[
                        ResourceUse::buffer(&s.cmds, READ),
                        ResourceUse::buffer(&s.tile_count, READ),
                        ResourceUse::buffer(&s.tile_start, READ),
                        ResourceUse::buffer(&s.tile_list, READ),
                        ResourceUse::texture(&s.atlas, TextureUse::COMPUTE_SAMPLED_READ),
                        ResourceUse::texture(&self.image, TextureUse::COMPUTE_SAMPLED_READ),
                        ResourceUse::texture(&s.target, TextureUse::COMPUTE_STORAGE_WRITE),
                    ],
                    s.tiles,
                )?;
            }
            unknown => return Err(RendererError::UnknownStage(unknown.to_string())),
        }
        Ok(pass)
    }

    #[must_use]
    pub(crate) fn target(&self) -> Option<&Texture<'d>> {
        self.state.as_ref().map(|s| &s.target)
    }
}
