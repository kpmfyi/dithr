use crate::audio::AudioFrame;
use crate::signal_bus::{FrameSignals, SignalBus};
use crate::studies::study_info;
use bytemuck::{Pod, Zeroable};

const FULL_SIM_WGSL: &str = concat!(
    include_str!("shaders/sim.wgsl"),
    "\n",
    include_str!("shaders/sim_arc.wgsl"),
    "\n",
    include_str!("shaders/sim_landscape.wgsl"),
    "\n",
    include_str!("shaders/sim_fracture.wgsl"),
    "\n",
    include_str!("shaders/sim_ultra.wgsl"),
    "\n",
    include_str!("shaders/sim_media.wgsl"),
    "\n",
    include_str!("shaders/sim_lattice.wgsl"),
    "\n",
    include_str!("shaders/sim_automata.wgsl"),
    "\n",
    include_str!("shaders/sim_kinetic.wgsl"),
    "\n",
    include_str!("shaders/sim_attractor.wgsl"),
    "\n",
    include_str!("shaders/sim_stage.wgsl"),
);

#[repr(C)]
#[derive(Copy, Clone, Pod, Zeroable)]
struct SimParams {
    size: [u32; 2],
    study: u32,
    frame: u32,
    seed: u32,
    reset: u32,
    section_id: u32,
    solo_algo: u32,
    time: f32,
    intensity: f32,
    detail: f32,
    bass: f32,
    mid: f32,
    treble: f32,
    onset: f32,
    tension: f32,
    section_age: f32,
    transition: f32,
    centroid: f32,
    ptr_x: f32,
    ptr_y: f32,
    ptr_active: f32,
    algo_mask: u32,
    beat_pos: f32,
    stems: [f32; 4],
    spectrum: [[f32; 4]; 16],
}

#[repr(C)]
#[derive(Copy, Clone, Pod, Zeroable)]
struct CompParams {
    size: [u32; 2],
    dither_mode: u32,
    sediment_mode: u32,
    sediment_reset: u32,
    role_shift: u32,
    palette_count: u32,
    pixel_scale: u32,
    sediment: f32,
    tick: f32,
    scene_wipe: f32,
    _pad1: f32,
    palette: [[f32; 4]; 5],
    mask_rect: [f32; 4],
    mask_meta: [f32; 4],
    mask_audio: [f32; 4],
    mask_morph: [f32; 4],
}

const MAX_SUBSTEPS: u32 = 3;
const SIM_UBO_STRIDE: u64 = 512;

fn pack_spectrum(spec: &[f32; 64]) -> [[f32; 4]; 16] {
    let mut out = [[0.0f32; 4]; 16];
    for i in 0..16 {
        let b = i * 4;
        out[i] = [spec[b], spec[b + 1], spec[b + 2], spec[b + 3]];
    }
    out
}

struct PingPong {
    _tex: [wgpu::Texture; 2],
    views: [wgpu::TextureView; 2],
    bg: [wgpu::BindGroup; 2],
    cur: usize,
}

impl PingPong {
    fn new(
        device: &wgpu::Device,
        uniform_buf: &wgpu::Buffer,
        layout: &wgpu::BindGroupLayout,
        w: u32,
        h: u32,
    ) -> Self {
        let make = |suffix| {
            device.create_texture(&wgpu::TextureDescriptor {
                label: Some(&format!("sim_{suffix}")),
                size: wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: wgpu::TextureFormat::Rgba16Float,
                usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::STORAGE_BINDING,
                view_formats: &[],
            })
        };
        let tex = [make("a"), make("b")];
        let views = [tex[0].create_view(&Default::default()), tex[1].create_view(&Default::default())];
        let mk_bg = |src: &wgpu::TextureView, dst: &wgpu::TextureView| {
            device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("sim_bg"),
                layout,
                entries: &[
                    wgpu::BindGroupEntry {
                        binding: 0,
                        resource: wgpu::BindingResource::Buffer(wgpu::BufferBinding {
                            buffer: uniform_buf,
                            offset: 0,
                            size: std::num::NonZeroU64::new(std::mem::size_of::<SimParams>() as u64),
                        }),
                    },
                    wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::TextureView(src) },
                    wgpu::BindGroupEntry { binding: 2, resource: wgpu::BindingResource::TextureView(dst) },
                ],
            })
        };
        let bg = [mk_bg(&views[0], &views[1]), mk_bg(&views[1], &views[0])];
        Self { _tex: tex, views, bg, cur: 0 }
    }
}

struct SedimentBuffers {
    _tex: [wgpu::Texture; 2],
    views: [wgpu::TextureView; 2],
    display_bg: [wgpu::BindGroup; 2],
    cur: usize,
}

impl SedimentBuffers {
    fn new(
        device: &wgpu::Device,
        comp_buf: &wgpu::Buffer,
        display_layout: &wgpu::BindGroupLayout,
        w: u32,
        h: u32,
    ) -> Self {
        let make = |suffix| {
            device.create_texture(&wgpu::TextureDescriptor {
                label: Some(&format!("sed_{suffix}")),
                size: wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: wgpu::TextureFormat::Rgba16Float,
                usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::STORAGE_BINDING,
                view_formats: &[],
            })
        };
        let tex = [make("a"), make("b")];
        let views = [tex[0].create_view(&Default::default()), tex[1].create_view(&Default::default())];
        let mk_dbg = |v: &wgpu::TextureView| {
            device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("display_bg"),
                layout: display_layout,
                entries: &[
                    wgpu::BindGroupEntry { binding: 0, resource: comp_buf.as_entire_binding() },
                    wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::TextureView(v) },
                ],
            })
        };
        let display_bg = [mk_dbg(&views[0]), mk_dbg(&views[1])];
        Self { _tex: tex, views, display_bg, cur: 0 }
    }
}

fn build_comp_bgs(
    device: &wgpu::Device,
    comp_layout: &wgpu::BindGroupLayout,
    comp_buf: &wgpu::Buffer,
    sim: &PingPong,
    sed: &SedimentBuffers,
) -> Vec<wgpu::BindGroup> {
    let mut bgs = Vec::with_capacity(4);
    for a in 0..2 {
        for s in 0..2 {
            bgs.push(device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("comp_bg_cached"),
                layout: comp_layout,
                entries: &[
                    wgpu::BindGroupEntry { binding: 0, resource: comp_buf.as_entire_binding() },
                    wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::TextureView(&sim.views[a]) },
                    wgpu::BindGroupEntry { binding: 2, resource: wgpu::BindingResource::TextureView(&sed.views[s]) },
                    wgpu::BindGroupEntry { binding: 3, resource: wgpu::BindingResource::TextureView(&sed.views[s ^ 1]) },
                ],
            }));
        }
    }
    bgs
}

pub struct RenderEngine {
    pub width: u32,
    pub height: u32,
    pub surface_width: u32,
    pub surface_height: u32,
    pub pixel_scale: u32,
    pub player_mask_rect: [f32; 4],
    pub player_mask_meta: [f32; 4],
    pub player_mask_audio: [f32; 4],
    pub player_mask_morph: [f32; 4],
    sim_buf: wgpu::Buffer,
    comp_buf: wgpu::Buffer,
    sim_layout: wgpu::BindGroupLayout,
    comp_layout: wgpu::BindGroupLayout,
    display_layout: wgpu::BindGroupLayout,
    sim_pipe: wgpu::ComputePipeline,
    comp_pipe: wgpu::ComputePipeline,
    display_pipe: wgpu::RenderPipeline,
    sim: PingPong,
    sed: SedimentBuffers,
    comp_bgs: Vec<wgpu::BindGroup>,
    frame_idx: u32,
    sed_primed: bool,
    last_sed_reset: u32,
}

impl RenderEngine {
    pub fn new(device: &wgpu::Device, surface_format: wgpu::TextureFormat, surface_w: u32, surface_h: u32, pixel_scale: u32) -> Self {
        let ps = pixel_scale.clamp(1, 24);
        let w = (surface_w / ps).max(64);
        let h = (surface_h / ps).max(64);

        let sim_mod = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("sim_wgsl"),
            source: wgpu::ShaderSource::Wgsl(FULL_SIM_WGSL.into()),
        });
        let comp_mod = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("comp_wgsl"),
            source: wgpu::ShaderSource::Wgsl(include_str!("shaders/compositor.wgsl").into()),
        });

        let sim_buf = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("sim_buf"),
            size: SIM_UBO_STRIDE * MAX_SUBSTEPS as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let comp_buf = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("comp_buf"),
            size: std::mem::size_of::<CompParams>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });

        let ro_tex = |binding, vis| wgpu::BindGroupLayoutEntry {
            binding,
            visibility: vis,
            ty: wgpu::BindingType::Texture {
                sample_type: wgpu::TextureSampleType::Float { filterable: false },
                view_dimension: wgpu::TextureViewDimension::D2,
                multisampled: false,
            },
            count: None,
        };
        let rw_tex = |binding| wgpu::BindGroupLayoutEntry {
            binding,
            visibility: wgpu::ShaderStages::COMPUTE,
            ty: wgpu::BindingType::StorageTexture {
                access: wgpu::StorageTextureAccess::WriteOnly,
                format: wgpu::TextureFormat::Rgba16Float,
                view_dimension: wgpu::TextureViewDimension::D2,
            },
            count: None,
        };
        let ubo = |binding, vis| wgpu::BindGroupLayoutEntry {
            binding,
            visibility: vis,
            ty: wgpu::BindingType::Buffer {
                ty: wgpu::BufferBindingType::Uniform,
                has_dynamic_offset: false,
                min_binding_size: None,
            },
            count: None,
        };

        let sim_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("sim_layout"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::COMPUTE,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: true,
                        min_binding_size: std::num::NonZeroU64::new(std::mem::size_of::<SimParams>() as u64),
                    },
                    count: None,
                },
                ro_tex(1, wgpu::ShaderStages::COMPUTE),
                rw_tex(2),
            ],
        });
        let comp_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("comp_layout"),
            entries: &[
                ubo(0, wgpu::ShaderStages::COMPUTE),
                ro_tex(1, wgpu::ShaderStages::COMPUTE),
                ro_tex(2, wgpu::ShaderStages::COMPUTE),
                rw_tex(3),
            ],
        });
        let display_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("display_layout"),
            entries: &[
                ubo(0, wgpu::ShaderStages::FRAGMENT),
                ro_tex(1, wgpu::ShaderStages::FRAGMENT),
            ],
        });

        let sim_pipe = device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
            label: Some("sim_pipe"),
            layout: Some(&device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                label: None,
                bind_group_layouts: &[&sim_layout],
                push_constant_ranges: &[],
            })),
            module: &sim_mod,
            entry_point: Some("cs_sim"),
            compilation_options: Default::default(),
            cache: None,
        });
        let comp_pipe = device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
            label: Some("comp_pipe"),
            layout: Some(&device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                label: None,
                bind_group_layouts: &[&comp_layout],
                push_constant_ranges: &[],
            })),
            module: &comp_mod,
            entry_point: Some("cs_composite"),
            compilation_options: Default::default(),
            cache: None,
        });
        let display_pipe = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("display_pipe"),
            layout: Some(&device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                label: None,
                bind_group_layouts: &[&display_layout],
                push_constant_ranges: &[],
            })),
            vertex: wgpu::VertexState {
                module: &comp_mod,
                entry_point: Some("vs_main"),
                buffers: &[],
                compilation_options: Default::default(),
            },
            fragment: Some(wgpu::FragmentState {
                module: &comp_mod,
                entry_point: Some("fs_main"),
                targets: &[Some(wgpu::ColorTargetState {
                    format: surface_format,
                    blend: None,
                    write_mask: wgpu::ColorWrites::ALL,
                })],
                compilation_options: Default::default(),
            }),
            primitive: wgpu::PrimitiveState::default(),
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            multiview: None,
            cache: None,
        });

        let sim = PingPong::new(device, &sim_buf, &sim_layout, w, h);
        let sed = SedimentBuffers::new(device, &comp_buf, &display_layout, w, h);
        let comp_bgs = build_comp_bgs(device, &comp_layout, &comp_buf, &sim, &sed);

        Self {
            width: w,
            height: h,
            surface_width: surface_w.max(64),
            surface_height: surface_h.max(64),
            pixel_scale: ps,
            player_mask_rect: [0.0; 4],
            player_mask_meta: [1.0, 0.0, 0.0, 0.0],
            player_mask_audio: [0.0; 4],
            player_mask_morph: [0.0, 1.0, 0.0, 0.0],
            sim_buf,
            comp_buf,
            sim_layout,
            comp_layout,
            display_layout,
            sim_pipe,
            comp_pipe,
            display_pipe,
            sim,
            sed,
            comp_bgs,
            frame_idx: 0,
            sed_primed: false,
            last_sed_reset: 0,
        }
    }

    pub fn resize(&mut self, device: &wgpu::Device, surface_w: u32, surface_h: u32, pixel_scale: u32) -> bool {
        let ps = pixel_scale.clamp(1, 24);
        self.surface_width = surface_w.max(64);
        self.surface_height = surface_h.max(64);
        let w = (self.surface_width / ps).max(64);
        let h = (self.surface_height / ps).max(64);
        if w == self.width && h == self.height && ps == self.pixel_scale {
            return false;
        }
        self.pixel_scale = ps;
        self.width = w;
        self.height = h;
        self.sim = PingPong::new(device, &self.sim_buf, &self.sim_layout, w, h);
        self.sed = SedimentBuffers::new(device, &self.comp_buf, &self.display_layout, w, h);
        self.comp_bgs = build_comp_bgs(device, &self.comp_layout, &self.comp_buf, &self.sim, &self.sed);
        self.sed_primed = false;
        true
    }

    #[allow(clippy::too_many_arguments)]
    pub fn encode_frame(
        &mut self,
        queue: &wgpu::Queue,
        encoder: &mut wgpu::CommandEncoder,
        target_view: &wgpu::TextureView,
        bus: &mut SignalBus,
        signals: &FrameSignals,
        audio: &AudioFrame,
        sim_time: f32,
        ptr: [f32; 3],
    ) {
        let wg_x = (self.width + 15) / 16;
        let wg_y = (self.height + 15) / 16;
        let spec_packed = pack_spectrum(&audio.spectrum);
        let info = study_info(bus.study_idx);
        let solo_algo = bus.solo_submodule.map(|id| id + 1).unwrap_or(0);
        let algo_mask = bus.active_algo_mask();
        let substeps = if bus.needs_reset || solo_algo > 0 { 1 } else { info.substeps.min(MAX_SUBSTEPS) };

        for s in 0..substeps {
            let p = SimParams {
                size: [self.width, self.height],
                study: info.shader_id,
                frame: self.frame_idx.wrapping_add(s),
                seed: bus.seed,
                reset: if bus.needs_reset && s == 0 { 1 } else { 0 },
                section_id: audio.section_id,
                solo_algo,
                time: sim_time,
                intensity: signals.intensity,
                detail: signals.detail,
                bass: audio.bass,
                mid: audio.mid,
                treble: audio.treble,
                onset: audio.onset,
                tension: audio.tension,
                section_age: audio.section_age,
                transition: audio.transition,
                centroid: audio.centroid,
                ptr_x: ptr[0],
                ptr_y: ptr[1],
                ptr_active: ptr[2],
                algo_mask,
                beat_pos: audio.beat_pos,
                stems: audio.stems,
                spectrum: spec_packed,
            };
            let byte_off = s as u64 * SIM_UBO_STRIDE;
            queue.write_buffer(&self.sim_buf, byte_off, bytemuck::bytes_of(&p));
            let mut cp = encoder.begin_compute_pass(&Default::default());
            cp.set_pipeline(&self.sim_pipe);
            cp.set_bind_group(0, &self.sim.bg[self.sim.cur], &[byte_off as u32]);
            cp.dispatch_workgroups(wg_x, wg_y, 1);
            self.sim.cur ^= 1;
        }
        bus.needs_reset = false;

        let reset_sed = !self.sed_primed || bus.sediment_reset_counter != self.last_sed_reset;
        let cp_params = CompParams {
            size: [self.width, self.height],
            dither_mode: bus.dither_mode,
            sediment_mode: bus.sediment_mode,
            sediment_reset: if reset_sed { 1 } else { 0 },
            role_shift: signals.role_shift,
            palette_count: signals.palette_count,
            pixel_scale: self.pixel_scale,
            sediment: signals.sediment,
            tick: (self.frame_idx % 65536) as f32,
            scene_wipe: bus.scene_wipe,
            _pad1: 0.0,
            palette: signals.palette,
            mask_rect: self.player_mask_rect,
            mask_meta: self.player_mask_meta,
            mask_audio: self.player_mask_audio,
            mask_morph: self.player_mask_morph,
        };
        queue.write_buffer(&self.comp_buf, 0, bytemuck::bytes_of(&cp_params));

        let bg_idx = (self.sim.cur << 1) | self.sed.cur;
        {
            let mut cp = encoder.begin_compute_pass(&Default::default());
            cp.set_pipeline(&self.comp_pipe);
            cp.set_bind_group(0, &self.comp_bgs[bg_idx], &[]);
            cp.dispatch_workgroups(wg_x, wg_y, 1);
        }
        self.sed.cur ^= 1;
        self.sed_primed = true;
        self.last_sed_reset = bus.sediment_reset_counter;
        self.frame_idx = self.frame_idx.wrapping_add(substeps);

        {
            let mut rpass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("display_pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: target_view,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
            });
            rpass.set_pipeline(&self.display_pipe);
            rpass.set_bind_group(0, &self.sed.display_bg[self.sed.cur], &[]);
            rpass.draw(0..3, 0..1);
        }
    }
}
