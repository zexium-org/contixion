use super::*;

pub(super) fn pipeline(
    device: &Device,
    label: &str,
    source: &str,
) -> Result<ComputePipeline, RendererError> {
    trace!("pipeline: creating {label}");
    let shader = device.create_shader(&ShaderDesc {
        label: Some(label),
        source,
        gpu_types: GPU_TYPES,
    })?;
    let pipeline = device.create_compute_pipeline(&ComputePipelineDesc {
        label: Some(label),
        shader: &shader,
    })?;
    trace!("pipeline: created {label}");
    Ok(pipeline)
}

pub(super) fn storage(
    device: &Device,
    label: &str,
    bytes: u64,
    stride: u32,
    copy_src: bool,
) -> Result<Buffer, RendererError> {
    let mut flags = BufferFlags::COPY_DST;
    if copy_src {
        flags |= BufferFlags::COPY_SRC;
    }
    Ok(device.create_buffer(&BufferDesc {
        label: Some(label),
        size: bytes.max(4),
        kind: BufferKind::Scattered,
        element_stride: Some(stride),
        flags,
    })?)
}

pub(super) fn texture(
    device: &Device,
    label: &str,
    size: [u32; 2],
    format: TextureFormat,
    kind: TextureKind,
    flags: TextureFlags,
) -> Result<Texture, RendererError> {
    Ok(device.create_texture(&TextureDesc {
        label: Some(label),
        width: size[0].max(1),
        height: size[1].max(1),
        format,
        kind,
        flags,
        mip_levels: 1,
    })?)
}

/// 画像が未設定の間に束縛する、透明な 1 画素。
pub(super) fn blank_image(device: &Device, queue: &Queue) -> Result<Texture, RendererError> {
    let image = texture(
        device,
        "blank_image",
        [1, 1],
        TextureFormat::Rgba8Unorm,
        TextureKind::Interpolated,
        TextureFlags::COPY_DST,
    )?;
    queue.write_texture(
        &image,
        &[0; 4],
        &TextureDataLayout {
            mip_level: 0,
            x: 0,
            y: 0,
            width: 1,
            height: 1,
        },
    )?;
    Ok(image)
}

pub(super) fn buffer_id(
    buffer: &Buffer,
    access: ResourceAccess,
    label: &'static str,
) -> Result<BindlessId, RendererError> {
    buffer
        .bindless_id(access)
        .ok_or(RendererError::MissingBindlessId(label))
}

pub(super) fn texture_id(
    texture: &Texture,
    access: ResourceAccess,
    label: &'static str,
) -> Result<BindlessId, RendererError> {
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

/// One dispatch: pipeline + bindless ids + Frame push words + declared uses.
pub(super) fn dispatch(
    pass: &mut ComputePass<'_>,
    pipeline: &ComputePipeline,
    bindings: &[BindlessId],
    frame_id: BindlessId,
    uses: &[ResourceUse<'_>],
    x: u32,
    y: u32,
) {
    pass.set_pipeline(pipeline);
    // Frame is the last shader parameter in every entry point.
    let mut all = [frame_id; 8];
    all[..bindings.len()].copy_from_slice(bindings);
    pass.set_bindings(&all[..=bindings.len()], &[]);
    pass.declare_uses(uses);
    pass.dispatch_workgroups(x, y, 1);
}
