use std::{borrow::Cow, mem, sync::mpsc::channel};

use bevy::{ecs::resource::Resource, log::info_span, render::{render_resource::{BindGroup, BindGroupEntry, BindGroupLayout, Buffer, BufferDescriptor, BufferUsages, ComputePipeline, MapMode, PollType, RawComputePipelineDescriptor, ShaderModuleDescriptor, ShaderSource}, renderer::{RenderDevice, RenderQueue}}};
use biosim_core::{world::Cell, WORLD_WIDTH};
use ndarray::{ArrayBase, ArrayView, Dim, OwnedRepr, SliceArg};

#[derive(Resource)]
pub struct BiosimComputeShader {
    render_device: RenderDevice,
    render_queue: RenderQueue,
    pipeline: ComputePipeline,
    bind_group: BindGroup,
    staging_input_buffer: Buffer,
    input_buffer: Buffer,
    output_buffer: Buffer,
    staging_output_buffer: Buffer,
}

impl BiosimComputeShader {
    pub fn dispatch(&self) {
        const THREADS_PER_WORKGROUP: u32 = 32;

        let mut encoder = self.render_device.create_command_encoder(&Default::default());
        {
            let mut pass = encoder.begin_compute_pass(&Default::default());
            pass.set_pipeline(&self.pipeline);
            pass.set_bind_group(0, &self.bind_group, &[]);
            pass.dispatch_workgroups(WORLD_WIDTH as u32 / THREADS_PER_WORKGROUP, WORLD_WIDTH as u32 / THREADS_PER_WORKGROUP, 1);
        }

        let gpu_execution_span = info_span!("gpu").entered();
        self.render_queue.submit([encoder.finish()]);        
        self.render_device.poll(PollType::wait_indefinitely()).unwrap();
        gpu_execution_span.exit();
    }

    pub fn get_cells_buffer(&self) -> Buffer {
        self.input_buffer.clone()
    }

    pub fn swap_buffers(&mut self) {
        (self.input_buffer, self.output_buffer) = (self.output_buffer.clone(), self.input_buffer.clone());
        self.bind_group = Self::create_bind_group(&self.render_device, &self.pipeline, &self.input_buffer, &self.output_buffer);
    }

    fn create_bind_group(render_device: &RenderDevice, pipeline: &ComputePipeline, input_buffer: &Buffer, output_buffer: &Buffer) -> BindGroup {
        render_device.create_bind_group(
            None,
            &BindGroupLayout::from(pipeline.get_bind_group_layout(0)),
            &[
                BindGroupEntry {
                    binding: 0,
                    resource: input_buffer.as_entire_binding()
                },
                BindGroupEntry {
                    binding: 1,
                    resource: output_buffer.as_entire_binding()
                },
            ]
        )
    }

    pub fn copy_to_buffer(&self, input: &[Cell]) {
        let _copy_span = info_span!("copy_to_buffer");
        {
            self.map_buffer(&self.staging_input_buffer, MapMode::Write);

            let mut content = self.staging_input_buffer.slice(..).get_mapped_range_mut().unwrap();
            content.copy_from_slice(bytemuck::cast_slice(input));
        }
        let mut encoder = self.render_device.create_command_encoder(&Default::default());
        encoder.copy_buffer_to_buffer(&self.staging_input_buffer, 0, &self.input_buffer, 0, self.staging_input_buffer.size());
        self.staging_input_buffer.unmap();
        self.render_queue.submit([encoder.finish()]);
        self.render_device.poll(PollType::wait_indefinitely()).unwrap();
    }

    #[allow(dead_code)]
    pub fn read_back<S: SliceArg<Dim<[usize; 2]>>>(&self, slice_arg: S) -> ArrayBase<OwnedRepr<Cell>, S::OutDim> {
        let _readback_span = info_span!("readback").entered();
        let mut encoder = self.render_device.create_command_encoder(&Default::default());
        encoder.copy_buffer_to_buffer(&self.output_buffer, 0, &self.staging_output_buffer, 0, self.output_buffer.size());
        self.render_queue.submit([encoder.finish()]);
        self.render_device.poll(PollType::wait_indefinitely()).unwrap();

        let chunk_from_gpu = {
            self.map_buffer(&self.staging_output_buffer, MapMode::Read);

            let output_data = self.staging_output_buffer.slice(..).get_mapped_range().unwrap();

            let bytes_from_gpu = ArrayView::from_shape((WORLD_WIDTH, WORLD_WIDTH, mem::size_of::<Cell>()), &output_data).unwrap();
            let mapping_span = info_span!("gpu_chunk").entered();
            let cells_from_gpu = bytes_from_gpu.map_axis(ndarray::Axis(2), |bytes| *bytemuck::from_bytes::<Cell>(bytes.as_slice().unwrap())); // as of 2026-11-26, almost all of the time of read_back is coming from this line, but only in debug mode. On release it is much faster. It doesn't seem like it's the bytemuck (replacing it with a simple constructor is about the same speed). Current best guess is that the actual readback is happening on this line, but haven't been able to isolate that.
            mapping_span.exit();
            let chunk_from_gpu = cells_from_gpu.slice(slice_arg);

            chunk_from_gpu.into_owned()
        };

        self.staging_output_buffer.unmap();

        chunk_from_gpu
    }

    fn map_buffer(&self, buffer: &Buffer, mode: MapMode) {
        let (tx, rx) = channel();
        buffer.slice(..).map_async(mode, move |result| {
            tx.send(result).unwrap()
        });
        self.render_device.poll(PollType::wait_indefinitely()).unwrap();
        rx.recv().unwrap().unwrap();
    }

    pub fn new(buffer_length: usize, render_device: RenderDevice, render_queue: RenderQueue) -> BiosimComputeShader {
        // SPIR-V is a stream of u32 words; include_bytes! gives unaligned u8s, so copy into an aligned Vec<u32>.
        let spirv_words: Vec<u32> = bytemuck::pod_collect_to_vec(include_bytes!(env!("biosim_rust_shader.spv")));
        let shader = unsafe { render_device.create_shader_module(ShaderModuleDescriptor {
            label: Some("biosim compute shader"),
            source: ShaderSource::SpirV(Cow::Owned(spirv_words)),
        }) };

        // wgpu wants us to use staging buffers to transfer data between the cpu and gpu. Beyond our staging
        // buffers, we have two buffers to form a swappable buffer pair, where input is treated as readonly
        // and output as writeonly. The two buffers are swapped each step of the simulation.
        let staging_input_buffer = render_device.create_buffer(&BufferDescriptor {
            label: Some("staging in"),
            size: (buffer_length * mem::size_of::<Cell>()) as u64,
            usage: BufferUsages::MAP_WRITE | BufferUsages::COPY_SRC,
            mapped_at_creation: false,
        });
        let input_buffer = render_device.create_buffer(&BufferDescriptor {
            label: Some("buffer a"),
            size: staging_input_buffer.size(),
            usage: BufferUsages::STORAGE | BufferUsages::COPY_SRC | BufferUsages::COPY_DST,
            mapped_at_creation: false
        });
        let output_buffer = render_device.create_buffer(&BufferDescriptor {
            label: Some("buffer b"),
            size: input_buffer.size(),
            usage: BufferUsages::STORAGE | BufferUsages::COPY_SRC | BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let staging_output_buffer = render_device.create_buffer(&BufferDescriptor {
            label: Some("staging out"),
            size: output_buffer.size(),
            usage: BufferUsages::COPY_DST | BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });

        let pipeline = render_device.create_compute_pipeline(&RawComputePipelineDescriptor {
            label: Some("Main compute pipeline"),
            layout: None, // infer
            module: &shader,
            entry_point: Some("main"),
            compilation_options: Default::default(),
            cache: None,
        });
        let bind_group = Self::create_bind_group(&render_device, &pipeline, &input_buffer, &output_buffer);

        BiosimComputeShader { render_device, render_queue, pipeline, bind_group, staging_input_buffer, input_buffer, output_buffer, staging_output_buffer }
    }
}