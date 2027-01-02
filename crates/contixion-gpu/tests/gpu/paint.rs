use super::*;

#[test]
fn fill_and_background() -> TestResult {
    let mut b = base();
    b.add(b.root(), boxed(10.0, 10.0, 20.0, 20.0), Paint::solid(RED))?;
    let Some(s) = render(&b.build()?, [64, 64])? else {
        return Ok(());
    };
    assert_px(s.px(20, 20), [255, 0, 0, 255], 1);
    assert_px(s.px(5, 5), [255, 255, 255, 255], 1);
    assert_px(s.px(40, 40), [255, 255, 255, 255], 1);
    assert_px(s.px(9, 20), [255, 255, 255, 255], 1);
    assert_px(s.px(10, 20), [255, 0, 0, 255], 1);
    Ok(())
}

#[test]
fn rounded_corner_is_transparent_and_edge_is_opaque() -> TestResult {
    let mut b = base();
    let paint = Paint {
        corner_radius: [10.0; 4],
        ..Paint::solid(RED)
    };
    b.add(b.root(), boxed(16.0, 16.0, 32.0, 32.0), paint)?;
    let Some(s) = render(&b.build()?, [64, 64])? else {
        return Ok(());
    };
    assert_px(s.px(16, 16), [255, 255, 255, 255], 1);
    assert_px(s.px(47, 47), [255, 255, 255, 255], 1);
    assert_px(s.px(32, 16), [255, 0, 0, 255], 1);
    assert_px(s.px(32, 32), [255, 0, 0, 255], 1);
    Ok(())
}

#[test]
fn horizontal_gradient_interpolates_end_to_end() -> TestResult {
    let mut b = base();
    let paint = Paint {
        fill_end: BLUE,
        ..Paint::solid(RED)
    };
    b.add(b.root(), boxed(0.0, 0.0, 64.0, 8.0), paint)?;
    let Some(s) = render(&b.build()?, [64, 64])? else {
        return Ok(());
    };
    let (left, mid, right) = (s.px(0, 4), s.px(32, 4), s.px(63, 4));
    assert!(left[0] > 245 && left[2] < 10, "{left:?}");
    assert!(right[2] > 245 && right[0] < 10, "{right:?}");
    assert!(
        mid[0].abs_diff(128) < 6 && mid[2].abs_diff(128) < 6,
        "{mid:?}"
    );
    Ok(())
}

#[test]
fn vertical_gradient_uses_angle() -> TestResult {
    let mut b = base();
    let paint = Paint {
        fill_end: BLUE,
        gradient_angle: std::f32::consts::FRAC_PI_2,
        ..Paint::solid(RED)
    };
    b.add(b.root(), boxed(0.0, 0.0, 8.0, 64.0), paint)?;
    let Some(s) = render(&b.build()?, [64, 64])? else {
        return Ok(());
    };
    assert!(s.px(4, 0)[0] > 245);
    assert!(s.px(4, 63)[2] > 245);
    assert!(s.px(0, 32)[0].abs_diff(s.px(7, 32)[0]) < 2);
    Ok(())
}

#[test]
fn hard_shadow_is_offset_and_below_fill() -> TestResult {
    let mut b = base();
    let paint = Paint {
        shadow_color: BLACK,
        shadow_offset: [8.0, 8.0],
        ..Paint::solid(RED)
    };
    b.add(b.root(), boxed(10.0, 10.0, 20.0, 20.0), paint)?;
    let Some(s) = render(&b.build()?, [64, 64])? else {
        return Ok(());
    };
    assert_px(s.px(35, 35), [0, 0, 0, 255], 1);
    assert_px(s.px(20, 20), [255, 0, 0, 255], 1);
    assert_px(s.px(9, 35), [255, 255, 255, 255], 1);
    assert_px(s.px(40, 40), [255, 255, 255, 255], 1);
    Ok(())
}

#[test]
fn blurred_shadow_decreases_with_distance() -> TestResult {
    let mut b = base();
    let paint = Paint {
        shadow_color: [0.0, 0.0, 0.0, 1.0],
        shadow_blur: 8.0,
        ..Paint::solid(RED)
    };
    b.add(b.root(), boxed(20.0, 20.0, 24.0, 24.0), paint)?;
    let Some(s) = render(&b.build()?, [64, 64])? else {
        return Ok(());
    };
    let at = |d: usize| s.px(43 + d, 32)[0];
    assert!(
        at(1) < at(3) && at(3) < at(6),
        "{} {} {}",
        at(1),
        at(3),
        at(6)
    );
    assert_eq!(s.px(43 + 9, 32)[0], 255);
    Ok(())
}

#[test]
fn clip_node_cuts_descendants() -> TestResult {
    let mut b = base();
    let clip = LayoutNode {
        kind: LayoutKind::Clip as u32,
        ..boxed(0.0, 0.0, 20.0, 20.0)
    };
    let c = b.add(b.root(), clip, Paint::solid(WHITE))?;
    b.add(c, boxed(0.0, 0.0, 40.0, 40.0), Paint::solid(GREEN))?;
    let Some(s) = render(&b.build()?, [64, 64])? else {
        return Ok(());
    };
    assert_px(s.px(10, 10), [0, 255, 0, 255], 1);
    assert_px(s.px(19, 19), [0, 255, 0, 255], 1);
    assert_px(s.px(20, 20), [255, 255, 255, 255], 1);
    assert_px(s.px(30, 30), [255, 255, 255, 255], 1);
    Ok(())
}

#[test]
fn later_sibling_and_child_paint_above() -> TestResult {
    let mut b = base();
    let first = b.add(b.root(), boxed(0.0, 0.0, 30.0, 30.0), Paint::solid(RED))?;
    b.add(first, boxed(10.0, 10.0, 30.0, 30.0), Paint::solid(GREEN))?;
    b.add(b.root(), boxed(20.0, 0.0, 30.0, 30.0), Paint::solid(BLUE))?;
    let Some(s) = render(&b.build()?, [64, 64])? else {
        return Ok(());
    };
    assert_px(s.px(5, 5), [255, 0, 0, 255], 1);
    assert_px(s.px(15, 15), [0, 255, 0, 255], 1);
    assert_px(s.px(25, 5), [0, 0, 255, 255], 1);
    assert_px(s.px(25, 15), [0, 0, 255, 255], 1);
    Ok(())
}

#[test]
fn border_draws_ring_between_outer_and_inner_rect() -> TestResult {
    let mut b = base();
    let node = LayoutNode {
        border: [2.0; 4],
        ..boxed(10.0, 10.0, 30.0, 30.0)
    };
    let paint = Paint {
        border_color: BLUE,
        ..Paint::solid(RED)
    };
    b.add(b.root(), node, paint)?;
    let Some(s) = render(&b.build()?, [64, 64])? else {
        return Ok(());
    };
    assert_px(s.px(10, 25), [0, 0, 255, 255], 1);
    assert_px(s.px(11, 25), [0, 0, 255, 255], 1);
    assert_px(s.px(12, 25), [255, 0, 0, 255], 1);
    assert_px(s.px(25, 25), [255, 0, 0, 255], 1);
    assert_px(s.px(38, 25), [0, 0, 255, 255], 1);
    Ok(())
}

#[test]
fn tile_boundary_spanning_rect_is_continuous() -> TestResult {
    let mut b = base();
    b.add(b.root(), boxed(10.0, 10.0, 100.0, 100.0), Paint::solid(RED))?;
    let Some(s) = render(&b.build()?, [130, 130])? else {
        return Ok(());
    };
    for x in 10..110 {
        assert_px(s.px(x, 60), [255, 0, 0, 255], 1);
    }
    assert_px(s.px(110, 60), [255, 255, 255, 255], 1);
    Ok(())
}

#[test]
fn segment_covers_its_diagonal_and_axis_aligned_lines() -> TestResult {
    let mut b = base();
    let segment = |source: FillSource| Paint {
        source: source as u32,
        shadow_spread: 4.0,
        ..Paint::solid(RED)
    };
    b.add(
        b.root(),
        boxed(4.0, 4.0, 40.0, 40.0),
        segment(FillSource::SegmentUp),
    )?;
    b.add(
        b.root(),
        boxed(10.0, 56.0, 40.0, 0.0),
        segment(FillSource::SegmentDown),
    )?;
    let Some(s) = render(&b.build()?, [64, 64])? else {
        return Ok(());
    };
    assert_px(s.px(24, 23), [255, 0, 0, 255], 1);
    assert_px(s.px(8, 8), [255, 255, 255, 255], 1);
    assert_px(s.px(30, 55), [255, 0, 0, 255], 1);
    assert_px(s.px(30, 60), [255, 255, 255, 255], 1);
    Ok(())
}

#[test]
fn image_node_is_scaled_clipped_and_composited_in_order() -> TestResult {
    use std::num::NonZeroU32;

    use ngpu::api::device::SlotPolicy;
    use ngpu::api::resource::{
        Extent2D, InterpolatedKind, MipLevels, SampledFormat, TextureDataLayout, TextureDesc,
        TextureFlags,
    };

    let Some(result) = with_gpu(|gpu| -> TestResult {
        let mut r = Renderer::new(gpu.device.clone(), gpu.queue.clone()).expect("Renderer::new");
        let image = gpu
            .device
            .create_texture(
                SlotPolicy::Wait,
                &TextureDesc {
                    label: Some("image"),
                    extent: Extent2D::new(
                        NonZeroU32::new(2).unwrap_or(NonZeroU32::MIN),
                        NonZeroU32::MIN,
                    ),
                    kind: InterpolatedKind {
                        format: SampledFormat::Rgba8Unorm,
                    },
                    flags: TextureFlags::COPY_DST,
                    mip_levels: MipLevels::Count(NonZeroU32::MIN),
                },
            )?
            .erase_kind();
        gpu.queue.write_texture_sync(
            &image,
            &[255, 0, 0, 255, 0, 0, 255, 255],
            &TextureDataLayout {
                mip_level: 0,
                x: 0,
                y: 0,
                width: 2,
                height: 1,
            },
        )?;
        r.set_image(Some(&image))?;
        let mut b = base();
        let clip = LayoutNode {
            kind: LayoutKind::Clip as u32,
            ..boxed(0.0, 0.0, 64.0, 32.0)
        };
        let clip = b.add(b.root(), clip, Paint::default())?;
        let paint = Paint {
            source: FillSource::Image as u32,
            ..Paint::solid(WHITE)
        };
        b.add(clip, boxed(0.0, 0.0, 64.0, 64.0), paint)?;
        b.add(b.root(), boxed(0.0, 0.0, 8.0, 8.0), Paint::solid(GREEN))?;
        r.load(&b.build()?, [64, 64])?;
        r.draw_and_wait()?;
        let s = Scene {
            pixels: r.read_pixels()?,
            width: 64,
        };
        assert_px(s.px(4, 4), [0, 255, 0, 255], 1);
        assert_px(s.px(12, 20), [255, 0, 0, 255], 1);
        assert_px(s.px(60, 20), [0, 0, 255, 255], 1);
        assert_px(s.px(32, 20), [126, 0, 129, 255], 6);
        assert_px(s.px(32, 40), [255, 255, 255, 255], 1);
        Ok(())
    }) else {
        return Ok(());
    };
    result
}
