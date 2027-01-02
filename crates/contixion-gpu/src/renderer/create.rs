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
        let image = blank_image(&device, &queue)?;
        Ok(Self {
            device,
            queue,
            pipelines,
            image,
            state: None,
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
            None => blank_image(&self.device, &self.queue)?,
        };
        Ok(())
    }

    pub fn load(&mut self, tree: &Tree, size: [u32; 2]) -> Result<(), RendererError> {
        self.load_with_text(tree, size, None)
    }

    /// Like `load`, plus glyphs and atlas. Glyphs draw right after their node, before the next one.
    /// Only changed atlas contents and 32-glyph ranges are uploaded.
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
        let glyph_count = usize_u32(glyphs.len());
        let atlas_side = text.map_or(1, |t| t.atlas().side());
        let reusable = self.state.as_ref().is_some_and(|s| {
            s.size == size
                && s.levels == tree.levels
                && s.node_count as usize == tree.nodes.len()
                && s.glyph_count == glyph_count
                && s.atlas_side == atlas_side
        });
        if !reusable {
            trace!("load: creating state (buffers/textures)");
            self.state = Some(self.create_state(tree, size, [glyph_count, atlas_side])?);
            trace!("load: state created");
        }
        let Some(s) = self.state.as_mut() else {
            return Err(RendererError::NotLoaded);
        };
        let write = |buffer: &Buffer<'d>, bytes: &[u8]| -> Result<(), RendererError> {
            Ok(self.queue.write_buffer_sync(buffer, 0, bytes)?)
        };
        // Node/Paint storage layout pads float4 fields to 16 B alignment
        // (stride 144/112 vs host 124/104); encode into storage bytes.
        write(
            &s.nodes,
            &gpu_types::LayoutNode::GPU_TYPE.encode_pod_slice(&tree.nodes)?,
        )?;
        write(
            &s.paints,
            &gpu_types::Paint::GPU_TYPE.encode_pod_slice(&tree.paints)?,
        )?;
        write(&s.order, bytemuck::cast_slice(&tree.order))?;
        write(&s.children, bytemuck::cast_slice(&tree.children))?;
        let Some(text) = text else {
            if !reusable {
                let identity: Vec<u32> = (0..s.node_count).collect();
                write(&s.slots, bytemuck::cast_slice(&identity))?;
            }
            return Ok(());
        };
        let glyph_revision = text.glyph_revision();
        if s.glyph_revision != Some(glyph_revision) {
            let pack = pack_glyphs(tree.nodes.len(), glyphs)?;
            let queue = &self.queue;
            // Do not advance glyph_revision on failure, so a retry rewrites what is missing.
            let slots =
                upload_changed(queue, &s.slots, &mut s.slot_shadow, pack.slots, SLOT_CHUNK)?;
            let clips = upload_changed(
                queue,
                &s.glyph_clips,
                &mut s.clip_shadow,
                pack.clips,
                CLIP_CHUNK,
            )?;
            let raw = upload_changed_encoded(
                queue,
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
        let revision = text.atlas().revision();
        if s.atlas_revision != Some(revision) {
            self.queue.write_texture_sync(
                &s.atlas,
                text.atlas().pixels(),
                &TextureDataLayout {
                    mip_level: 0,
                    x: 0,
                    y: 0,
                    width: atlas_side,
                    height: atlas_side,
                },
            )?;
            s.atlas_revision = Some(revision);
        }
        Ok(())
    }

    fn create_state(
        &self,
        tree: &Tree,
        size: [u32; 2],
        text: [u32; 2],
    ) -> Result<State<'d>, RendererError> {
        let d = &self.device;
        let n = tree.nodes.len() as u64;
        let node_count = usize_u32(tree.nodes.len());
        let [glyph_count, atlas_side] = text;
        let cmd_count = node_count + glyph_count;
        let tiles = [size[0].div_ceil(TILE), size[1].div_ceil(TILE)];
        let tile_total = u64::from(tiles[0]) * u64::from(tiles[1]);
        let list_capacity = MIN_LIST_CAPACITY.max(cmd_count.saturating_mul(LIST_ENTRIES_PER_NODE));

        let node_stride = gpu_types::LayoutNode::GPU_TYPE.storage_stride()? as u64;
        let paint_stride = gpu_types::Paint::GPU_TYPE.storage_stride()? as u64;
        let nodes = storage(d, "nodes", n * node_stride, node_stride as u32, false)?;
        let paints = storage(d, "paints", n * paint_stride, paint_stride as u32, false)?;
        let order = storage(d, "order", n * 4, 4, false)?;
        let children = storage(d, "children", n * 4, 4, false)?;
        let natural = storage(d, "natural", n * 8, 8, false)?;
        let rects = storage(d, "rects", n * 16, 16, true)?;
        let clips = storage(d, "clips", n * 20, 20, true)?;
        let cmds = storage(d, "cmds", u64::from(cmd_count) * 176, 176, false)?;
        let slots = storage(d, "slots", n * 4, 4, false)?;
        let glyph_slots = u64::from(glyph_count.max(1));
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
            [atlas_side, atlas_side],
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
            size,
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

        let base_frame = Frame {
            view_w: u32_f32(size[0]),
            view_h: u32_f32(size[1]),
            node_count,
            tiles_x: tiles[0],
            tiles_y: tiles[1],
            list_capacity,
            level_start: 0,
            level_count: 0,
            cmd_count,
            glyph_count,
        };
        let frames: Vec<Buffer<'d>> = std::iter::once(None)
            .chain(tree.levels.iter().map(Some))
            .map(|level| {
                let mut frame = base_frame;
                if let Some(&[start, count]) = level {
                    frame.level_start = start;
                    frame.level_count = count;
                }
                d.create_buffer_init_sync(
                    SlotPolicy::Wait,
                    &BufferInitDesc {
                        label: Some("frame"),
                        contents: bytemuck::bytes_of(&frame),
                        // Host-initialized only, never written afterwards: staged host
                        // transfers (DeviceLocal), not GpuOnly.
                        kind: BroadcastKind {
                            placement: BroadcastPlacement::DeviceLocal,
                        },
                        usage: BufferUsage::empty(),
                    },
                )
                .map(|buffer| buffer.erase_kind())
                .map_err(RendererError::from)
            })
            .collect::<Result<_, _>>()?;
        let frame_ids: Vec<BindlessId<'d>> = frames
            .iter()
            .map(|f| buffer_id(f, ResourceAccess::Read, "frame"))
            .collect::<Result<_, _>>()?;

        Ok(State {
            size,
            levels: tree.levels.clone(),
            node_count,
            glyph_count,
            atlas_side,
            atlas_revision: None,
            glyph_revision: None,
            tiles,
            frames,
            frame_ids,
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
            slot_shadow: Vec::new(),
            glyph_shadow: Vec::new(),
            clip_shadow: Vec::new(),
            glyphs_pending: AtomicBool::new(false),
        })
    }
}
