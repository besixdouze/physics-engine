//! One frame: the panels are laid out, what was pressed is done, the lists are filled and
//! drawn. The window and `--picture` both go through here.

use crate::png;
use crate::render::lists::{self, Lists};
use crate::render::{DrawStats, Painter, Panels, open_device};
use crate::ui;
use crate::viewer::{Action, Viewer};
use std::error::Error;

pub struct Screen {
    pub context: egui::Context,
    pub painter: Painter,
    lists: Lists,
    /// Of the last frame: the panel is laid out before the scene is drawn.
    stats: DrawStats,
    /// The part of the last frame the scene was in, in points.
    pub picture: egui::Rect,
}

impl Screen {
    pub fn new(painter: Painter) -> Screen {
        Screen {
            context: egui::Context::default(),
            painter,
            lists: Lists::default(),
            stats: DrawStats::default(),
            picture: egui::Rect::ZERO,
        }
    }

    /// Draws the viewer into `target`, which is `size` pixels large.
    pub fn draw(
        &mut self,
        viewer: &mut Viewer,
        input: egui::RawInput,
        target: &wgpu::TextureView,
        size: [u32; 2],
    ) -> egui::PlatformOutput {
        let mut pressed: Vec<Action> = Vec::new();
        let mut picture = egui::Rect::ZERO;
        let stats = self.stats;
        let output = self.context.run_ui(input, |ui| {
            // egui may lay out a frame more than once.
            pressed.clear();
            picture = ui::show(ui, viewer, stats, &mut pressed);
        });
        self.picture = picture;
        viewer.aspect = f64::from(picture.width().max(1.0) / picture.height().max(1.0));
        for action in pressed {
            viewer.perform(action);
        }

        lists::fill(
            &mut self.lists,
            &viewer.stage,
            viewer.show,
            viewer.camera.eye(),
        );
        let scale = output.pixels_per_point;
        // The view must lie inside the target, also when the sizes are rounded.
        let [width, height] = size.map(|pixels| pixels as f32);
        let left = (picture.left() * scale).clamp(0.0, width);
        let top = (picture.top() * scale).clamp(0.0, height);
        let view = [
            left,
            top,
            (picture.width() * scale).clamp(0.0, width - left),
            (picture.height() * scale).clamp(0.0, height - top),
        ];
        let panels = Panels {
            primitives: self.context.tessellate(output.shapes, scale),
            textures: output.textures_delta,
            pixels_per_point: scale,
        };
        self.stats = self.painter.draw(
            target,
            size,
            view,
            viewer.camera.clip_from_eye(viewer.aspect),
            &self.lists,
            panels,
        );
        output.platform_output
    }
}

/// Draws one frame with no window and gives it as a PNG file.
pub fn picture(viewer: &mut Viewer, size: [u32; 2]) -> Result<Vec<u8>, Box<dyn Error>> {
    const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;
    let [width, height] = size;
    let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());
    let (_, device, queue) = open_device(&instance, None)?;
    let mut screen = Screen::new(Painter::new(device, queue, FORMAT, &viewer.stage.hulls));
    let (device, queue) = (screen.painter.device.clone(), screen.painter.queue.clone());

    let extent = wgpu::Extent3d {
        width,
        height,
        depth_or_array_layers: 1,
    };
    let texture = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("picture"),
        size: extent,
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: FORMAT,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
        view_formats: &[],
    });
    let view = texture.create_view(&Default::default());
    let area = egui::vec2(width as f32, height as f32);
    // The first frames find the sizes of the panels and the numbers of the pass.
    for _ in 0..3 {
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, area)),
            ..Default::default()
        };
        screen.draw(viewer, input, &view, size);
        viewer.run(0);
    }

    // A row in a buffer takes a multiple of 256 bytes.
    let row = width * 4;
    let padded = row.next_multiple_of(wgpu::COPY_BYTES_PER_ROW_ALIGNMENT);
    let buffer = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("picture"),
        size: u64::from(padded) * u64::from(height),
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    let mut encoder = device.create_command_encoder(&Default::default());
    encoder.copy_texture_to_buffer(
        texture.as_image_copy(),
        wgpu::TexelCopyBufferInfo {
            buffer: &buffer,
            layout: wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(padded),
                rows_per_image: None,
            },
        },
        extent,
    );
    queue.submit([encoder.finish()]);
    let (done, mapped) = std::sync::mpsc::channel();
    buffer.map_async(wgpu::MapMode::Read, .., move |answer| {
        // If nobody waits any more, the answer is not needed.
        let _ = done.send(answer);
    });
    device.poll(wgpu::PollType::wait_indefinitely())?;
    mapped.recv()??;
    let bytes = buffer.get_mapped_range(..)?;
    let pixels: Vec<u8> = bytes
        .chunks(padded as usize)
        .flat_map(|line| &line[..row as usize])
        .copied()
        .collect();
    Ok(png::encode(width, height, &pixels))
}
