use super::*;

impl<'d> Renderer<'d> {
    pub fn new(device: Device<'d>, queue: Queue<'d>) -> Result<Self, RendererError> {
        trace!("renderer: creating pipelines");
        let pipelines = Pipelines {
            measure: pipeline(&device, "measure", shader_source!("shader/measure.slang"))?,
            place: pipeline(&device, "place", shader_source!("shader/place.slang"))?,
            clip: pipeline(&device, "clip", shader_source!("shader/clip.slang"))?,
            emit: pipeline(&device, "emit", shader_source!("shader/emit.slang"))?,
            emit_glyph: pipeline(
                &device,
                "emit_glyph",
                shader_source!("shader/emit_glyph.slang"),
            )?,
            bin_count: pipeline(
                &device,
                "bin_count",
                shader_source!("shader/bin_count.slang"),
            )?,
            scan: pipeline(&device, "scan", shader_source!("shader/scan.slang"))?,
            bin_fill: pipeline(&device, "bin_fill", shader_source!("shader/bin_fill.slang"))?,
            bin_sort: pipeline(&device, "bin_sort", shader_source!("shader/bin_sort.slang"))?,
            raster: pipeline(&device, "raster", shader_source!("shader/raster.slang"))?,
        };
        trace!("renderer: pipelines ready");
        let mut pending_uploads = Vec::new();
        let image = blank_image(&device, &mut pending_uploads)?;
        Ok(Self {
            device,
            queue,
            pipelines,
            image,
            state: None,
            pending_uploads: RefCell::new(pending_uploads),
        })
    }

    /// Lets apps that produce images on the same GPU share the device.
    #[must_use]
    pub const fn gpu(&self) -> (&Device<'d>, &Queue<'d>) {
        (&self.device, &self.queue)
    }

    /// Replaces the image for `FillSource::Image` nodes (`None` = transparent). Keeps the old one
    /// on failure.
    pub fn set_image(&mut self, image: Option<&Texture<'d>>) -> Result<(), RendererError> {
        self.image = match image {
            Some(image) => {
                texture_id(image, ResourceAccess::Read, "image")?;
                image.clone()
            }
            None => blank_image(&self.device, &mut self.pending_uploads.borrow_mut())?,
        };
        Ok(())
    }

    pub fn load(&mut self, tree: &Tree, size: [u32; 2]) -> Result<(), RendererError> {
        self.load_with_text(tree, size, None)
    }

    /// Like `load`, plus glyphs and atlas. Glyphs draw right after their node, before the next one.
    /// Buffers are capacity-sized and reused while the frame fits (see `Capacity`); only
    /// changed ranges of tree/glyph buffers and the atlas dirty rect are uploaded, queued
    /// and recorded into the next `draw` submission (no per-upload submit+wait).
    /// Node indices are validated before any allocation or write.
    pub fn load_with_text(
        &mut self,
        tree: &Tree,
        size: [u32; 2],
        text: Option<&Scene>,
    ) -> Result<(), RendererError> {
        trace!(
            "load: nodes={} size={size:?} glyphs={}",
            tree.nodes.len(),
            text.map_or(0, |t| t.glyphs().len())
        );
        let glyphs = text.map_or(&[][..], |t| t.glyphs());
        // `Scene` does not know the node count, so validate here, before writing, to keep the
        // previous state.
        for g in glyphs {
            if g.node as usize >= tree.nodes.len() {
                return Err(RendererError::GlyphNode {
                    node: g.node,
                    node_count: tree.nodes.len(),
                });
            }
        }
        let node_count = usize_u32(tree.nodes.len());
        let glyph_count = usize_u32(glyphs.len());
        let atlas_side = text.map_or(1, |t| t.atlas().side());
        let atlas_pages = text.map_or(1, |t| t.atlas().page_count());
        let fits = self.state.as_ref().is_some_and(|s| {
            s.capacity
                .fits(size, node_count, glyph_count, atlas_side, atlas_pages)
        });
        if !fits {
            let capacity = self.state.as_ref().map_or_else(
                || Capacity::exact(size, node_count, glyph_count, atlas_side, atlas_pages),
                |s| {
                    s.capacity
                        .grown(size, node_count, glyph_count, atlas_side, atlas_pages)
                },
            );
            trace!("load: creating state (buffers/textures) capacity={capacity:?}");
            self.state = Some(self.create_state(tree, size, glyph_count, capacity)?);
            trace!("load: state created");
        }
        let Some(s) = self.state.as_mut() else {
            return Err(RendererError::NotLoaded);
        };
        let mut pending = self.pending_uploads.borrow_mut();
        // Node/Paint storage layout pads float4 fields to 16 B alignment
        // (stride 144/112 vs host 124/104); encode into storage bytes. Only ranges that
        // differ from the shadow are written, so an unchanged tree uploads nothing.
        upload_changed_encoded(
            &mut pending,
            &s.nodes,
            &mut s.node_shadow,
            tree.nodes.clone(),
            NODE_CHUNK,
            &gpu_types::LayoutNode::GPU_TYPE,
        )?;
        upload_changed_encoded(
            &mut pending,
            &s.paints,
            &mut s.paint_shadow,
            tree.paints.clone(),
            PAINT_CHUNK,
            &gpu_types::Paint::GPU_TYPE,
        )?;
        upload_changed(
            &mut pending,
            &s.order,
            &mut s.order_shadow,
            tree.order.clone(),
            INDEX_CHUNK,
        )?;
        upload_changed(
            &mut pending,
            &s.children,
            &mut s.children_shadow,
            tree.children.clone(),
            INDEX_CHUNK,
        )?;
        match text {
            None => {
                // Slots must be the identity for the current nodes. Rewrite unless the
                // shadow already is exactly that (previous text load, or a longer
                // identity from a larger tree, both leave a wrong prefix).
                let identity = s.slot_shadow.len() >= tree.nodes.len()
                    && s.slot_shadow
                        .iter()
                        .take(tree.nodes.len())
                        .enumerate()
                        .all(|(i, &slot)| slot == usize_u32(i));
                if !identity {
                    let slots: Vec<u32> = (0..node_count).collect();
                    pending.push(PendingUpload::Buffer {
                        buffer: s.slots.clone(),
                        offset: 0,
                        data: bytemuck::cast_slice(&slots).to_vec(),
                    });
                    s.slot_shadow = slots;
                }
                // Force the next text load to repack: slots no longer hold glyph offsets.
                s.glyph_revision = None;
            }
            Some(text) => {
                let glyph_revision = text.glyph_revision();
                // The pack also depends on the node count, which the scene revision
                // does not cover.
                if s.glyph_revision != Some(glyph_revision) || s.node_count != node_count {
                    let pack = pack_glyphs(tree.nodes.len(), atlas_side, glyphs)?;
                    // Do not advance glyph_revision on failure, so a retry rewrites
                    // what is missing.
                    let slots = upload_changed(
                        &mut pending,
                        &s.slots,
                        &mut s.slot_shadow,
                        pack.slots,
                        SLOT_CHUNK,
                    )?;
                    let clips = upload_changed(
                        &mut pending,
                        &s.glyph_clips,
                        &mut s.clip_shadow,
                        pack.clips,
                        CLIP_CHUNK,
                    )?;
                    let raw = upload_changed_encoded(
                        &mut pending,
                        &s.glyphs,
                        &mut s.glyph_shadow,
                        pack.glyphs,
                        GLYPH_CHUNK,
                        &gpu_types::GlyphRaw::GPU_TYPE,
                    )?;
                    if slots || clips || raw {
                        s.glyphs_pending.store(true, Ordering::Release);
                    }
                    s.glyph_revision = Some(glyph_revision);
                }
                // Pages stack vertically in the one atlas texture; upload each page's
                // dirty rect at its y offset. A fresh texture or page (no revision yet)
                // needs the whole page; a missing dirty rect with a changed revision
                // means another uploader acked it, so fall back to the whole page
                // rather than trusting this texture.
                for (index, page) in text.atlas().pages().iter().enumerate() {
                    let revision = page.revision();
                    let uploaded = s.atlas_revisions.get(index).copied().flatten();
                    if uploaded == Some(revision) {
                        continue;
                    }
                    let y_offset = u32::try_from(index).unwrap_or(0) * atlas_side;
                    match (uploaded, page.dirty_rect()) {
                        (Some(_), Some([x, y, width, height])) => {
                            pending.push(PendingUpload::Texture {
                                texture: s.atlas.clone(),
                                layout: TextureDataLayout {
                                    mip_level: 0,
                                    x,
                                    y: y_offset + y,
                                    width,
                                    height,
                                },
                                data: page.rect_bytes([x, y, width, height]),
                            });
                        }
                        _ => {
                            pending.push(PendingUpload::Texture {
                                texture: s.atlas.clone(),
                                layout: TextureDataLayout {
                                    mip_level: 0,
                                    x: 0,
                                    y: y_offset,
                                    width: atlas_side,
                                    height: atlas_side,
                                },
                                data: page.pixels().to_vec(),
                            });
                        }
                    }
                    page.mark_uploaded(revision);
                    if s.atlas_revisions.len() <= index {
                        s.atlas_revisions.resize(index + 1, None);
                    }
                    if let Some(slot) = s.atlas_revisions.get_mut(index) {
                        *slot = Some(revision);
                    }
                }
            }
        }
        // Exact counts for the shaders; rewritten only when they change. Last upload, so
        // a failure above leaves the previous frame's counts committed for a retry.
        let tiles = [size[0].div_ceil(TILE), size[1].div_ceil(TILE)];
        if s.size != size || s.node_count != node_count || s.glyph_count != glyph_count {
            let frame = Frame {
                view_w: u32_f32(size[0]),
                view_h: u32_f32(size[1]),
                node_count,
                tiles_x: tiles[0],
                tiles_y: tiles[1],
                list_capacity: s.capacity.list,
                cmd_count: node_count + glyph_count,
                glyph_count,
            };
            pending.push(PendingUpload::Buffer {
                buffer: s.frame.clone(),
                offset: 0,
                data: bytemuck::bytes_of(&frame).to_vec(),
            });
        }
        s.size = size;
        s.levels.clone_from(&tree.levels);
        s.node_count = node_count;
        s.glyph_count = glyph_count;
        s.tiles = tiles;
        Ok(())
    }

    fn create_state(
        &self,
        tree: &Tree,
        size: [u32; 2],
        glyph_count: u32,
        capacity: Capacity,
    ) -> Result<State<'d>, RendererError> {
        let d = &self.device;
        let node_count = usize_u32(tree.nodes.len());
        let cmd_count = node_count + glyph_count;
        let tiles = [size[0].div_ceil(TILE), size[1].div_ceil(TILE)];
        let cap_tiles = [
            capacity.size[0].div_ceil(TILE),
            capacity.size[1].div_ceil(TILE),
        ];
        let tile_total = u64::from(cap_tiles[0]) * u64::from(cap_tiles[1]);
        let cap_cmds = u64::from(capacity.nodes) + u64::from(capacity.glyphs);
        let list_capacity = capacity.list;
        let n = u64::from(capacity.nodes);

        let node_stride = gpu_types::LayoutNode::GPU_TYPE.storage_stride()? as u64;
        let paint_stride = gpu_types::Paint::GPU_TYPE.storage_stride()? as u64;
        let nodes = storage(d, "nodes", n * node_stride, node_stride as u32, false)?;
        let paints = storage(d, "paints", n * paint_stride, paint_stride as u32, false)?;
        let order = storage(d, "order", n * 4, 4, false)?;
        let children = storage(d, "children", n * 4, 4, false)?;
        let natural = storage(d, "natural", n * 8, 8, false)?;
        let rects = storage(d, "rects", n * 16, 16, true)?;
        let clips = storage(d, "clips", n * 20, 20, true)?;
        let cmds = storage(d, "cmds", cap_cmds * 176, 176, false)?;
        let slots = storage(d, "slots", n * 4, 4, false)?;
        let glyph_slots = u64::from(capacity.glyphs.max(1));
        // GlyphRaw storage stride follows the GPU type (32, = host; SPIR-V std430 rounds float2 struct stride to 32).
        let glyph_stride = gpu_types::GlyphRaw::GPU_TYPE.storage_stride()? as u64;
        let glyphs = storage(
            d,
            "glyphs",
            glyph_slots * glyph_stride,
            glyph_stride as u32,
            false,
        )?;
        let glyph_clips = storage(d, "glyph_clips", glyph_slots * 16, 16, false)?;
        let atlas = texture(
            d,
            "atlas",
            [
                capacity.atlas_side,
                capacity.atlas_side * capacity.atlas_pages,
            ],
            TextureFormat::R8Unorm,
            TextureKind::Interpolated,
            TextureFlags::COPY_DST,
        )?;
        let tile_count = storage(d, "tile_count", tile_total * 4, 4, true)?;
        let tile_start = storage(d, "tile_start", tile_total * 4, 4, false)?;
        let tile_list = storage(d, "tile_list", u64::from(list_capacity) * 4, 4, false)?;
        let stats = storage(d, "stats", 4, 4, true)?;
        let target = texture(
            d,
            "target",
            capacity.size,
            TextureFormat::Rgba8Unorm,
            TextureKind::DirectInterpolated,
            TextureFlags::COPY_SRC,
        )?;

        let ids = Ids {
            nodes: buffer_id(&nodes, ResourceAccess::Read, "nodes")?,
            paints: buffer_id(&paints, ResourceAccess::Read, "paints")?,
            order: buffer_id(&order, ResourceAccess::Read, "order")?,
            children: buffer_id(&children, ResourceAccess::Read, "children")?,
            natural: buffer_id(&natural, ResourceAccess::ReadWrite, "natural")?,
            rects: buffer_id(&rects, ResourceAccess::ReadWrite, "rects")?,
            clips: buffer_id(&clips, ResourceAccess::ReadWrite, "clips")?,
            cmds: buffer_id(&cmds, ResourceAccess::ReadWrite, "cmds")?,
            slots: buffer_id(&slots, ResourceAccess::Read, "slots")?,
            glyphs: buffer_id(&glyphs, ResourceAccess::Read, "glyphs")?,
            glyph_clips: buffer_id(&glyph_clips, ResourceAccess::Read, "glyph_clips")?,
            atlas: texture_id(&atlas, ResourceAccess::Read, "atlas")?,
            tile_count: buffer_id(&tile_count, ResourceAccess::ReadWrite, "tile_count")?,
            tile_start: buffer_id(&tile_start, ResourceAccess::ReadWrite, "tile_start")?,
            tile_list: buffer_id(&tile_list, ResourceAccess::ReadWrite, "tile_list")?,
            stats: buffer_id(&stats, ResourceAccess::ReadWrite, "stats")?,
            target: texture_id(&target, ResourceAccess::Write, "target")?,
        };

        let frame_value = Frame {
            view_w: u32_f32(size[0]),
            view_h: u32_f32(size[1]),
            node_count,
            tiles_x: tiles[0],
            tiles_y: tiles[1],
            list_capacity,
            cmd_count,
            glyph_count,
        };
        let frame = d
            .create_buffer(
                SlotPolicy::Wait,
                &BufferDesc {
                    label: Some("frame"),
                    size: NonZeroU64::new(size_of::<Frame>() as u64).unwrap_or(NonZeroU64::MIN),
                    // Host-written on count changes, staged (DeviceLocal), not GpuOnly.
                    kind: BroadcastKind {
                        placement: BroadcastPlacement::DeviceLocal,
                    },
                    usage: BufferUsage::COPY_DST,
                },
            )
            .map(|buffer| buffer.erase_kind())
            .map_err(RendererError::from)?;
        let frame_id = buffer_id(&frame, ResourceAccess::Read, "frame")?;
        // Initial contents ride the next draw submission like every other upload.
        self.pending_uploads
            .borrow_mut()
            .push(PendingUpload::Buffer {
                buffer: frame.clone(),
                offset: 0,
                data: bytemuck::bytes_of(&frame_value).to_vec(),
            });

        Ok(State {
            size,
            levels: tree.levels.clone(),
            node_count,
            glyph_count,
            capacity,
            atlas_revisions: Vec::new(),
            glyph_revision: None,
            tiles,
            frame,
            frame_id,
            nodes,
            paints,
            order,
            children,
            natural,
            rects,
            clips,
            cmds,
            slots,
            glyphs,
            glyph_clips,
            atlas,
            tile_count,
            tile_start,
            tile_list,
            stats,
            target,
            ids,
            node_shadow: Vec::new(),
            paint_shadow: Vec::new(),
            order_shadow: Vec::new(),
            children_shadow: Vec::new(),
            slot_shadow: Vec::new(),
            glyph_shadow: Vec::new(),
            clip_shadow: Vec::new(),
            glyphs_pending: AtomicBool::new(false),
        })
    }
}
