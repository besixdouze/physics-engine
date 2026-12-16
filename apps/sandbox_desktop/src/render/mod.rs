//! The graphics: one pass for the scene with one instanced draw call for each mesh, then the
//! panels of egui. It draws into any texture view, so the window and `--picture` use the
//! same code.

pub mod lists;
mod mesh;

use lists::{Instance, Lists, Look, MeshId, Part};
use mesh::{Mesh, Vertex};
use phys_collision::HullAsset;
use std::error::Error;
use wgpu::util::DeviceExt;

/// The depth buffer is reversed: 1 at the eye, 0 far away (`camera.rs`).
const DEPTH: wgpu::TextureFormat = wgpu::TextureFormat::Depth32Float;
/// Four samples a pixel: every device has that for these formats.
const SAMPLES: u32 = 4;
const BACKGROUND: wgpu::Color = wgpu::Color {
    r: 0.085,
    g: 0.095,
    b: 0.115,
    a: 1.0,
};

/// What one frame of the scene pass took. The panel shows it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DrawStats {
    pub draw_calls: u32,
    pub instances: u32,
}

/// The panels of one frame, ready to draw.
pub struct Panels {
    pub primitives: Vec<egui::ClippedPrimitive>,
    pub textures: egui::TexturesDelta,
    pub pixels_per_point: f32,
}

/// The part of the picture the scene is drawn in, in pixels: left, top, width, height.
pub type View = [f32; 4];

struct GpuMesh {
    vertices: wgpu::Buffer,
    indices: wgpu::Buffer,
    count: u32,
}

/// Textures of the size of the picture.
struct Targets {
    size: [u32; 2],
    colour: wgpu::TextureView,
    depth: wgpu::TextureView,
}

pub struct Painter {
    pub device: wgpu::Device,
    pub queue: wgpu::Queue,
    format: wgpu::TextureFormat,
    solid: wgpu::RenderPipeline,
    glass: wgpu::RenderPipeline,
    lines: wgpu::RenderPipeline,
    globals: wgpu::Buffer,
    bind_group: wgpu::BindGroup,
    /// By [`MeshId`].
    meshes: Vec<GpuMesh>,
    wire_box: GpuMesh,
    segment: GpuMesh,
    /// The instances of all lists, one after the other. It grows when it must.
    instances: wgpu::Buffer,
    targets: Option<Targets>,
    egui: egui_wgpu::Renderer,
}

/// A graphics device that can draw to `surface`, or to textures only.
pub fn open_device(
    instance: &wgpu::Instance,
    surface: Option<&wgpu::Surface<'_>>,
) -> Result<(wgpu::Adapter, wgpu::Device, wgpu::Queue), Box<dyn Error>> {
    let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
        power_preference: wgpu::PowerPreference::HighPerformance,
        compatible_surface: surface,
        ..Default::default()
    }))?;
    let (device, queue) = pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor {
        label: Some("sandbox"),
        required_limits: wgpu::Limits::default().using_resolution(adapter.limits()),
        ..Default::default()
    }))?;
    Ok((adapter, device, queue))
}

impl Painter {
    pub fn new(
        device: wgpu::Device,
        queue: wgpu::Queue,
        format: wgpu::TextureFormat,
        hulls: &[HullAsset],
    ) -> Painter {
        let globals = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("globals"),
            size: size_of::<[[f32; 4]; 4]>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("globals"),
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::VERTEX,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            }],
        });
        let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("globals"),
            layout: &layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: globals.as_entire_binding(),
            }],
        });
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("scene"),
            source: wgpu::ShaderSource::Wgsl(include_str!("scene.wgsl").into()),
        });
        let pipeline = |look| new_pipeline(&device, &shader, &layout, format, look);
        let upload = |mesh: &Mesh| upload(&device, mesh);
        let fixed = [mesh::sphere(), mesh::cube(), mesh::cylinder(), mesh::dome()];
        debug_assert_eq!(fixed.len(), MeshId::FIXED);
        Painter {
            solid: pipeline(Look::Solid),
            glass: pipeline(Look::Glass),
            lines: pipeline(Look::Lines),
            meshes: fixed
                .iter()
                .map(upload)
                .chain(hulls.iter().map(|asset| upload(&mesh::hull(asset))))
                .collect(),
            wire_box: upload(&mesh::wire_cube()),
            segment: upload(&mesh::segment()),
            instances: instance_buffer(&device, 1024 * size_of::<Instance>() as u64),
            targets: None,
            egui: egui_wgpu::Renderer::new(&device, format, Default::default()),
            format,
            globals,
            bind_group,
            device,
            queue,
        }
    }

    /// Draws one frame into `target`, which is `size` pixels large.
    pub fn draw(
        &mut self,
        target: &wgpu::TextureView,
        size: [u32; 2],
        view: View,
        clip_from_eye: [[f32; 4]; 4],
        lists: &Lists,
        mut panels: Panels,
    ) -> DrawStats {
        if self.targets.as_ref().is_none_or(|old| old.size != size) {
            self.targets = Some(new_targets(&self.device, self.format, size));
        }
        self.queue
            .write_buffer(&self.globals, 0, bytemuck::cast_slice(&clip_from_eye));
        self.upload_instances(lists);

        let mut encoder = self.device.create_command_encoder(&Default::default());
        let stats = self.scene_pass(&mut encoder, target, view, lists);

        let screen = egui_wgpu::ScreenDescriptor {
            size_in_pixels: size,
            pixels_per_point: panels.pixels_per_point,
        };
        for (id, deltas) in panels.textures.set.drain() {
            for delta in &deltas {
                self.egui
                    .update_texture(&self.device, &self.queue, id, delta);
            }
        }
        let before = self.egui.update_buffers(
            &self.device,
            &self.queue,
            &mut encoder,
            &panels.primitives,
            &screen,
        );
        {
            let pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("panels"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: target,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Load,
                        store: wgpu::StoreOp::Store,
                    },
                })],
                ..Default::default()
            });
            self.egui
                .render(&mut pass.forget_lifetime(), &panels.primitives, &screen);
        }
        self.queue
            .submit(before.into_iter().chain([encoder.finish()]));
        for id in panels.textures.free.drain() {
            self.egui.free_texture(&id);
        }
        stats
    }

    /// Puts the instances of all calls into the buffer, in the order of the calls.
    fn upload_instances(&mut self, lists: &Lists) {
        let all: Vec<Instance> = lists
            .calls()
            .flat_map(|call| call.copies)
            .copied()
            .collect();
        let bytes: &[u8] = bytemuck::cast_slice(&all);
        if bytes.len() as u64 > self.instances.size() {
            let room = (bytes.len() as u64).next_power_of_two();
            self.instances = instance_buffer(&self.device, room);
        }
        self.queue.write_buffer(&self.instances, 0, bytes);
    }

    fn scene_pass(
        &self,
        encoder: &mut wgpu::CommandEncoder,
        target: &wgpu::TextureView,
        [left, top, width, height]: View,
        lists: &Lists,
    ) -> DrawStats {
        let mut stats = DrawStats::default();
        let Some(targets) = &self.targets else {
            return stats;
        };
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("scene"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: &targets.colour,
                depth_slice: None,
                resolve_target: Some(target),
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(BACKGROUND),
                    store: wgpu::StoreOp::Discard,
                },
            })],
            depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                view: &targets.depth,
                depth_ops: Some(wgpu::Operations {
                    load: wgpu::LoadOp::Clear(0.0),
                    store: wgpu::StoreOp::Discard,
                }),
                stencil_ops: None,
            }),
            ..Default::default()
        });
        if width < 1.0 || height < 1.0 {
            return stats;
        }
        pass.set_viewport(left, top, width, height, 0.0, 1.0);
        pass.set_bind_group(0, &self.bind_group, &[]);
        let mut offset = 0;
        for call in lists.calls() {
            let mesh = match call.part {
                Part::Mesh(at) => &self.meshes[at],
                Part::WireBox => &self.wire_box,
                Part::Segment => &self.segment,
            };
            pass.set_pipeline(match call.look {
                Look::Solid => &self.solid,
                Look::Glass => &self.glass,
                Look::Lines => &self.lines,
            });
            pass.set_vertex_buffer(0, mesh.vertices.slice(..));
            pass.set_vertex_buffer(1, self.instances.slice(offset..));
            pass.set_index_buffer(mesh.indices.slice(..), wgpu::IndexFormat::Uint32);
            let copies = call.copies.len() as u32;
            pass.draw_indexed(0..mesh.count, 0, 0..copies);
            offset += size_of_val(call.copies) as u64;
            stats.draw_calls += 1;
            stats.instances += copies;
        }
        stats
    }
}

fn upload(device: &wgpu::Device, mesh: &Mesh) -> GpuMesh {
    let buffer = |contents: &[u8], usage| {
        device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("mesh"),
            contents,
            usage,
        })
    };
    GpuMesh {
        vertices: buffer(
            bytemuck::cast_slice(&mesh.vertices),
            wgpu::BufferUsages::VERTEX,
        ),
        indices: buffer(
            bytemuck::cast_slice(&mesh.indices),
            wgpu::BufferUsages::INDEX,
        ),
        count: mesh.indices.len() as u32,
    }
}

fn instance_buffer(device: &wgpu::Device, size: u64) -> wgpu::Buffer {
    device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("instances"),
        size,
        usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    })
}

fn new_targets(device: &wgpu::Device, format: wgpu::TextureFormat, size: [u32; 2]) -> Targets {
    let view = |format| {
        device
            .create_texture(&wgpu::TextureDescriptor {
                label: Some("target"),
                size: wgpu::Extent3d {
                    width: size[0],
                    height: size[1],
                    depth_or_array_layers: 1,
                },
                mip_level_count: 1,
                sample_count: SAMPLES,
                dimension: wgpu::TextureDimension::D2,
                format,
                usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
                view_formats: &[],
            })
            .create_view(&Default::default())
    };
    Targets {
        size,
        colour: view(format),
        depth: view(DEPTH),
    }
}

fn new_pipeline(
    device: &wgpu::Device,
    shader: &wgpu::ShaderModule,
    globals: &wgpu::BindGroupLayout,
    format: wgpu::TextureFormat,
    look: Look,
) -> wgpu::RenderPipeline {
    let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: Some("scene"),
        bind_group_layouts: &[Some(globals)],
        immediate_size: 0,
    });
    let (vertex, fragment) = match look {
        Look::Lines => ("line_vertex", "line_fragment"),
        Look::Solid | Look::Glass => ("solid_vertex", "solid_fragment"),
    };
    let of_vertex = wgpu::vertex_attr_array![0 => Float32x3, 1 => Float32x3];
    let of_instance = wgpu::vertex_attr_array![
        2 => Float32x3, 3 => Float32x3, 4 => Float32x3, 5 => Float32x3, 6 => Float32x4
    ];
    device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some("scene"),
        layout: Some(&layout),
        vertex: wgpu::VertexState {
            module: shader,
            entry_point: Some(vertex),
            compilation_options: Default::default(),
            buffers: &[
                Some(wgpu::VertexBufferLayout {
                    array_stride: size_of::<Vertex>() as u64,
                    step_mode: wgpu::VertexStepMode::Vertex,
                    attributes: &of_vertex,
                }),
                Some(wgpu::VertexBufferLayout {
                    array_stride: size_of::<Instance>() as u64,
                    step_mode: wgpu::VertexStepMode::Instance,
                    attributes: &of_instance,
                }),
            ],
        },
        primitive: wgpu::PrimitiveState {
            topology: if look == Look::Lines {
                wgpu::PrimitiveTopology::LineList
            } else {
                wgpu::PrimitiveTopology::TriangleList
            },
            cull_mode: (look != Look::Lines).then_some(wgpu::Face::Back),
            ..Default::default()
        },
        depth_stencil: Some(wgpu::DepthStencilState {
            format: DEPTH,
            depth_write_enabled: Some(look != Look::Glass),
            depth_compare: Some(wgpu::CompareFunction::GreaterEqual),
            stencil: Default::default(),
            bias: Default::default(),
        }),
        multisample: wgpu::MultisampleState {
            count: SAMPLES,
            ..Default::default()
        },
        fragment: Some(wgpu::FragmentState {
            module: shader,
            entry_point: Some(fragment),
            compilation_options: Default::default(),
            targets: &[Some(wgpu::ColorTargetState {
                format,
                blend: (look == Look::Glass).then_some(wgpu::BlendState::ALPHA_BLENDING),
                write_mask: wgpu::ColorWrites::ALL,
            })],
        }),
        multiview_mask: None,
        cache: None,
    })
}
