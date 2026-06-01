use crate::comp::camera2d::{ActiveCamera2D, Camera2D};
use crate::render::{PROJECTION_MATRIX_BUFFER, RENDERABLE_OBJECTS, VIEW_MATRIX_BUFFER};
use corrosive_ecs_core::ecs_core::{Arch, LockedRef, Member, Ref, Reference, Res};
use corrosive_ecs_core_macro::task;
use corrosive_ecs_renderer_backend::comp::RenderGraph;
use corrosive_ecs_renderer_backend::public_functions::{
    create_buffer_init, get_resolution_bind_group, get_window_ratio, get_window_resolution,
    write_to_buffer,
};
use corrosive_ecs_renderer_backend::render_graph::{CommandEncoder, Device, Queue, RenderNode};
use corrosive_ecs_renderer_backend::wgpu::{
    BufferUsages, Color, LoadOp, Operations, RenderPass, RenderPassColorAttachment,
    RenderPassDepthStencilAttachment, RenderPassDescriptor, StoreOp,
};
use corrosive_ecs_renderer_backend::{bytemuck, public_functions, wgpu};
use corrosive_position::comp::Position;
use corrosive_position::position_operations::Move;
use crossbeam_channel::{unbounded, Receiver, Sender};
use corrosive_position::glam::{Mat4, Vec3, Vec4};
use std::cmp::PartialEq;
use std::sync::atomic::Ordering;

struct Renderer2DNode {}
impl RenderNode for Renderer2DNode {
    fn name(&self) -> &str {
        "Renderer2D"
    }

    fn execute(
        &self,
        device: &Device,
        queue: &Queue,
        encoder: &mut CommandEncoder,
        view: &wgpu::TextureView,
        depth_view: &wgpu::TextureView,
    ) {
        let mut render_pass = encoder.begin_render_pass(&RenderPassDescriptor {
            label: Some("2D Render Pass"),
            color_attachments: &[Option::from(RenderPassColorAttachment {
                view,
                depth_slice: None,
                resolve_target: None,
                ops: Operations {
                    load: LoadOp::Clear(Color {
                        r: 0.0,
                        g: 0.0,
                        b: 0.0,
                        a: 0.0,
                    }),
                    store: StoreOp::Store,
                },
            })],
            depth_stencil_attachment: None,
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        });
        RENDERABLE_OBJECTS
            .read()
            .unwrap()
            .iter()
            .for_each(|r| r.1.draw(&mut render_pass))
    }
}

#[task]
pub fn start_2d_renderer(graph: Res<RenderGraph>) {
    *VIEW_MATRIX_BUFFER.write().unwrap() = Some(create_buffer_init(
        "view_matrix",
        bytemuck::cast_slice(&Mat4::ZERO.to_cols_array()),
        BufferUsages::UNIFORM | BufferUsages::COPY_DST,
    ));
    *PROJECTION_MATRIX_BUFFER.write().unwrap() = Some(create_buffer_init(
        "projection_matrix",
        bytemuck::cast_slice(&Mat4::ZERO.to_cols_array()),
        BufferUsages::UNIFORM | BufferUsages::COPY_DST,
    ));
    graph.write().add_node(Box::new(Renderer2DNode {}));
}
#[derive(Debug, Copy, Clone)]
struct Bounds {
    min_x: f32,
    max_x: f32,
    min_y: f32,
    max_y: f32,
    min_zoom: f32,
    max_zoom: f32,
}
#[task]
pub fn update_2d_positions(
    cam_pos: Arch<(&Member<Position>, &LockedRef<Camera2D>)>,
    active_camera: Res<ActiveCamera2D>,
) {
    for cam_poses in cam_pos.iter() {
        {
            let (transition, scale) = if let Reference::Some(t) = &*cam_poses.0.read() {
                if !t.is_dirty() {
                    continue;
                }
                (
                    /*t.global_position.x * t.global_scale.x) * t.global_rotation.cos()
                        + (t.global_position.y * t.global_scale.y) * t.global_rotation.sin(),
                    (t.global_position.y * t.global_scale.y) * t.global_rotation.cos()
                        + (t.global_position.x * t.global_scale.x) * t.global_rotation.sin(),*/
                    t.global_position(),
                    t.global_scale(),
                )
            } else {
                continue;
            };

            let (new_transition, new_scale) = if let Reference::Some(c) = &*cam_poses.1.f_read() {
                let mut new_transition = transition.clone();
                let mut new_scale = scale.x;

                new_scale = new_scale.min(
                    (c.right_boundary.unwrap_or(f32::MAX) - c.left_boundary.unwrap_or(f32::MIN))
                        .abs()
                        * get_window_ratio()
                        / 2.0,
                );
                new_scale = new_scale.min(
                    (c.top_boundary.unwrap_or(f32::MAX) - c.bottom_boundary.unwrap_or(f32::MIN))
                        .abs()
                        / 2.0,
                );
                new_scale = new_scale.max(c.min_zoom.unwrap_or(0.01));
                new_scale = new_scale.min(c.max_zoom.unwrap_or(f32::MAX));

                let left = c.left_boundary.unwrap_or(f32::MIN) * get_window_ratio() + new_scale;
                let right = c.right_boundary.unwrap_or(f32::MAX) * get_window_ratio() - new_scale;
                let bottom = c.bottom_boundary.unwrap_or(f32::MIN) + new_scale;
                let top = c.top_boundary.unwrap_or(f32::MAX) - new_scale;

                if new_transition.x >= right {
                    new_transition.x = right;
                };
                if new_transition.x <= left {
                    new_transition.x = left;
                };
                if new_transition.y >= top {
                    new_transition.y = top;
                };
                if new_transition.y <= bottom {
                    new_transition.y = bottom;
                };
                (new_transition, Vec3::new(new_scale, new_scale, new_scale))
            } else {
                continue;
            };
            let _ = Move::start(cam_poses.0)
                .set_transition_global(new_transition)
                .set_scale_global(new_scale)
                .finish();
        };
    }

    let lock = active_camera.write();

    if let Some(b) = &*VIEW_MATRIX_BUFFER.write().unwrap() {
        if let Some(t) = &lock.data {
            if let Reference::Some(p) = &mut *t.1.dry_write() {
                write_to_buffer(b, 0, bytemuck::cast_slice(&p.view().to_cols_array()));
            } else {
                write_to_buffer(
                    b,
                    0,
                    bytemuck::cast_slice(&[Mat4::IDENTITY.to_cols_array_2d()]),
                );
            }
        }
    } else {
        panic!("Run start_2d_renderer in setup.")
    }
    if let Some(b) = &*PROJECTION_MATRIX_BUFFER.write().unwrap() {
        write_to_buffer(
            b,
            0,
            bytemuck::cast_slice(
                &{
                    let ratio = get_window_ratio();
                    Mat4::orthographic_rh(-ratio, ratio, -1.0, 1.0, -1000.0, 1000.0)
                }
                .to_cols_array(),
            ),
        );
    } else {
        panic!("Run start_2d_renderer in setup.")
    }
}
