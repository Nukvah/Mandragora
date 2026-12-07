//! Renders the sample document on whatever GPU (or software Vulkan) is
//! available and checks a few pixels. Skips itself if there is no adapter.

use mandragora_doc::Document;
use mandragora_doc::kurbo::{Point, Size};
use mandragora_render::{CanvasTarget, DocumentRenderer, GpuContext, VelloBackend, Viewport, wgpu};

const W: u32 = 400;
const H: u32 = 300;

fn gpu() -> Option<(wgpu::Device, wgpu::Queue)> {
    let instance =
        wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle_from_env());
    let adapter =
        pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions::default()))
            .ok()?;
    pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor::default())).ok()
}

fn read_pixels(device: &wgpu::Device, queue: &wgpu::Queue, target: &CanvasTarget) -> Vec<u8> {
    let bytes_per_row = (W * 4).next_multiple_of(wgpu::COPY_BYTES_PER_ROW_ALIGNMENT);
    let buffer = device.create_buffer(&wgpu::BufferDescriptor {
        label: None,
        size: (bytes_per_row * H) as u64,
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    let mut encoder = device.create_command_encoder(&Default::default());
    encoder.copy_texture_to_buffer(
        target.texture().as_image_copy(),
        wgpu::TexelCopyBufferInfo {
            buffer: &buffer,
            layout: wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(bytes_per_row),
                rows_per_image: None,
            },
        },
        wgpu::Extent3d {
            width: W,
            height: H,
            depth_or_array_layers: 1,
        },
    );
    queue.submit([encoder.finish()]);
    buffer
        .slice(..)
        .map_async(wgpu::MapMode::Read, |r| r.unwrap());
    device.poll(wgpu::PollType::wait_indefinitely()).unwrap();
    let data = buffer.slice(..).get_mapped_range().unwrap();
    let mut out = Vec::with_capacity((W * H * 4) as usize);
    for row in data.chunks(bytes_per_row as usize) {
        out.extend_from_slice(&row[..(W * 4) as usize]);
    }
    out
}

#[test]
fn vello_renders_sample_document() {
    let Some((device, queue)) = gpu() else {
        eprintln!("no GPU adapter, skipping");
        return;
    };
    let doc = Document::sample();
    let viewport = Viewport::fit(doc.artboard, Size::new(W as f64, H as f64), 1.0);
    let target = CanvasTarget::new(&device, W, H);
    let mut backend = VelloBackend::new(&device).expect("Vello init");
    backend
        .render(
            &GpuContext {
                device: &device,
                queue: &queue,
            },
            &doc,
            &viewport,
            &target,
        )
        .expect("render");

    let px = read_pixels(&device, &queue, &target);
    let at = |p: Point| {
        let s = viewport.doc_to_pixels() * p;
        let i = ((s.y as u32 * W + s.x as u32) * 4) as usize;
        [px[i], px[i + 1], px[i + 2]]
    };

    assert_eq!(px[0..3], [0x53, 0x53, 0x53], "pasteboard corner");
    assert_eq!(
        at(Point::new(20.0, 20.0)),
        [0xff, 0xff, 0xff],
        "empty artboard"
    );
    assert_eq!(
        at(Point::new(600.0, 420.0)),
        [0xe0, 0xa1, 0x3a],
        "circle fill"
    );
    assert_eq!(
        at(Point::new(420.0, 280.0)),
        [0x5a, 0x9e, 0x6f],
        "leaf fill"
    );
}
