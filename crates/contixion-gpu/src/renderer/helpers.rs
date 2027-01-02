use super::*;

pub(super) fn pipeline<'d>(
    device: &Device<'d>,
    label: &str,
    source: &str,
) -> Result<ComputePipeline<'d>, RendererError> {
    trace!("pipeline: creating {label}");
    let shader = device.create_shader_as::<ComputeStage>(&ShaderDesc {
        label: Some(label),
        source,
        gpu_types: GPU_TYPES,
    })?;
    let pipeline = device.create_compute_pipeline(
        (),
        None,
        &ComputePipelineDesc {
            label: Some(label),
            shader: &shader,
        },
    )?;
    trace!("pipeline: created {label}");
    Ok(pipeline)
}

pub(super) fn storage<'d>(
    device: &Device<'d>,
    label: &str,
    bytes: u64,
    stride: u32,
    copy_src: bool,
) -> Result<Buffer<'d>, RendererError> {
    let mut usage = BufferUsage::COPY_DST;
    if copy_src {
        usage |= BufferUsage::COPY_SRC;
    }
    // Sizes are at least one element by construction at every call site; `max(4)` keeps a
    // zero-node tree allocatable, as before.
    let size = NonZeroU64::new(bytes.max(4)).unwrap_or(NonZeroU64::MIN);
    Ok(device
        .create_buffer(
            SlotPolicy::Wait,
            &BufferDesc {
                label: Some(label),
                size,
                kind: ScatteredKind {
                    element_stride: NonZeroU32::new(stride),
                    placement: MemoryPlacement::DeviceLocal,
                },
                usage,
            },
        )?
        .erase_kind())
}

pub(super) fn texture<'d>(
    device: &Device<'d>,
    label: &str,
    size: [u32; 2],
    format: TextureFormat,
    kind: TextureKind,
    flags: TextureFlags,
) -> Result<Texture<'d>, RendererError> {
    let extent = Extent2D::new(
        NonZeroU32::new(size[0].max(1)).unwrap_or(NonZeroU32::MIN),
        NonZeroU32::new(size[1].max(1)).unwrap_or(NonZeroU32::MIN),
    );
    let mip_levels = MipLevels::Count(NonZeroU32::MIN);
    // The typed kind proves the format subset at creation; storage keeps the erased form.
    let texture = match kind {
        TextureKind::Interpolated => device
            .create_texture(
                SlotPolicy::Wait,
                &TextureDesc {
                    label: Some(label),
                    extent,
                    kind: InterpolatedKind {
                        format: SampledFormat::from_texture_format(format)
                            .ok_or(RendererError::UnsupportedFormat(format))?,
                    },
                    flags,
                    mip_levels,
                },
            )?
            .erase_kind(),
        TextureKind::Direct => device
            .create_texture(
                SlotPolicy::Wait,
                &TextureDesc {
                    label: Some(label),
                    extent,
                    kind: DirectKind {
                        format: StorageFormat::from_texture_format(format)
                            .ok_or(RendererError::UnsupportedFormat(format))?,
                    },
                    flags,
                    mip_levels,
                },
            )?
            .erase_kind(),
        TextureKind::DirectInterpolated => device
            .create_texture(
                SlotPolicy::Wait,
                &TextureDesc {
                    label: Some(label),
                    extent,
                    kind: DirectInterpolatedKind {
                        format: StorageFormat::from_texture_format(format)
                            .ok_or(RendererError::UnsupportedFormat(format))?,
                    },
                    flags,
                    mip_levels,
                },
            )?
            .erase_kind(),
    };
    Ok(texture)
}

/// 1x1 transparent image; its zero upload is queued for the next draw encoder.
pub(super) fn blank_image<'d>(
    device: &Device<'d>,
    pending: &mut Vec<PendingUpload<'d>>,
) -> Result<Texture<'d>, RendererError> {
    let image = texture(
        device,
        "blank_image",
        [1, 1],
        TextureFormat::Rgba8Unorm,
        TextureKind::Interpolated,
        TextureFlags::COPY_DST,
    )?;
    pending.push(PendingUpload::Texture {
        texture: image.clone(),
        layout: TextureDataLayout {
            mip_level: 0,
            x: 0,
            y: 0,
            width: 1,
            height: 1,
        },
        data: vec![0; 4],
    });
    Ok(image)
}

pub(super) fn buffer_id<'d>(
    buffer: &Buffer<'d>,
    access: ResourceAccess,
    label: &'static str,
) -> Result<BindlessId<'d>, RendererError> {
    buffer
        .bindless_id(access)
        .ok_or(RendererError::MissingBindlessId(label))
}

pub(super) fn texture_id<'d>(
    texture: &Texture<'d>,
    access: ResourceAccess,
    label: &'static str,
) -> Result<BindlessId<'d>, RendererError> {
    texture
        .bindless_id(access, 0)
        .ok_or(RendererError::MissingBindlessId(label))
}

pub(super) const fn groups_count(items: u32, per_group: u32) -> u32 {
    items.div_ceil(per_group)
}

/// Split a 1D workgroup count across x/y at the 65535 limit.
pub(super) fn split_groups(groups: u32) -> (u32, u32) {
    (groups.min(MAX_GROUPS), groups.div_ceil(MAX_GROUPS))
}

pub(super) fn workgroups(count: u32) -> Result<WorkgroupCount, RendererError> {
    WorkgroupCount::from_u32(count).ok_or(RendererError::WorkgroupCount { count })
}

/// One dispatch: pipeline + bindless ids + push words + declared uses.
///
/// `set_pipeline` consumes the pass, so the bound pass is returned for the next dispatch;
/// rebinding replaces the pipeline. Counts past the per-dimension limit are an error, never
/// a clamped (silently partial) dispatch.
pub(super) fn dispatch<'d, 'a, S, const N: usize>(
    pass: ComputePass<'d, 'a, S>,
    pipeline: &ComputePipeline<'d>,
    bindings: &[BindlessId<'d>],
    frame_id: BindlessId<'d>,
    push: PushWords<N>,
    uses: &[ResourceUse<'d, '_, AnyBufferKind, AnyTextureKind>],
    groups: [u32; 2],
) -> Result<ComputePass<'d, 'a, BoundSignature<AnySignature>>, RendererError> {
    let (x, y) = (workgroups(groups[0])?, workgroups(groups[1])?);
    let mut pass = pass.set_pipeline(pipeline);
    // Frame is the last binding in every entry point; scalar push words follow it.
    let mut all = [frame_id; 8];
    all[..bindings.len()].copy_from_slice(bindings);
    pass.set_bindings(&all[..=bindings.len()], push);
    pass.declare_uses(uses);
    pass.dispatch_workgroups(x, y, WorkgroupCount::ONE);
    Ok(pass)
}
