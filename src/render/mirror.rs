//! One local planar reflection. Use the silver as the camera window, so
//! even an oblique view spends all its pixels inside the mirror frame.
use super::*;

pub(super) struct Target {
    image: wgpu::TextureView,
    msaa: Option<wgpu::TextureView>,
    /// Nobody reads them: the pipelines of the scene draw into two targets when the world has contours.
    lines: Option<wgpu::TextureView>,
    depth: wgpu::TextureView,
    uniform: Stream,
    write: wgpu::BindGroup,
    pub read: wgpu::BindGroup,
}

impl Target {
    fn new(r: &Renderer, gpu: &Gpu, size: u32, samples: u32) -> Self {
        let tex = |name, n, format| targets::texture(gpu, name, (size, size), n, format);
        let image = tex("silver", 1, r.pipelines.hdr_format);
        let uniform = Stream::new(
            gpu,
            "reflected eye",
            wgpu::BufferUsages::UNIFORM,
            size_of::<Globals>(),
        );
        let shadows = &r.screen.as_ref().unwrap().targets.shadows;
        Self {
            depth: tex("silver depth", samples, pipelines::DEPTH_FORMAT),
            msaa: (samples > 1).then(|| tex("silver msaa", samples, r.pipelines.hdr_format)),
            lines: r.screen.as_ref().unwrap().targets.lines.as_ref().map(|_| tex("silver lines", samples, ink::FORMAT)),
            write: r.globals_group(gpu, &uniform, shadows, &r.clouds, &r.store.white.view),
            read: r.globals_group(gpu, &r.per_frame.globals, shadows, &r.clouds, &image),
            image,
            uniform,
        }
    }
}

fn projection(m: Mirror, viewer: Vec3, far: f32) -> Option<(Vec3, Mat4, Mat4)> {
    let n = m.rotation * -Vec3::Z;
    let d = (viewer - m.center).dot(n);
    if d <= 0.04 || d + 0.1 >= far {
        return None;
    }
    let eye = viewer - 2. * d * n;
    let view = Mat4::from_rotation_translation(m.rotation, eye).inverse();
    let p = view.transform_point3(m.center);
    // In camera coordinates z = -d on the glass. Map its corners to
    // (+/-1,+/-1) and clip everything on the back, including the silver.
    let near = d + 0.015;
    let z = near / (far - near);
    let proj = Mat4::from_cols(
        Vec4::X * (d / m.radius),
        Vec4::Y * (d / m.radius),
        vec4(p.x / m.radius, p.y / m.radius, z, -1.),
        Vec4::Z * (far * z),
    );
    Some((eye, view, proj * view))
}

impl Renderer {
    #[allow(clippy::too_many_arguments)]
    pub(super) fn reflection(
        &mut self,
        gpu: &Gpu,
        f: &Frame,
        m: Mirror,
        globals: &Globals,
        cascades: &[view::Cascade; CASCADES],
        settings: &Settings,
        scene: &mut Scene,
    ) -> Option<Scene> {
        let bounds = store::Sphere {
            center: m.center,
            radius: m.radius,
        };
        if !view::Frustum::new(&Mat4::from_cols_array_2d(&globals.view_proj)).contains(&bounds) {
            return None;
        }
        let (eye, view, vp) = projection(m, f.camera.eye, f.camera.far)?;
        let width = if settings.simple { 192 } else { 448 };
        if self.screen.as_ref()?.mirror.is_none() {
            let target = Target::new(self, gpu, width, settings.samples);
            self.screen.as_mut()?.mirror = Some(target);
        }
        let w = width as f32;
        let target = self.screen.as_mut()?.mirror.as_mut()?;
        target.uniform.write(
            gpu,
            &[Globals {
                eye: eye.extend(f.time).to_array(),
                view: view.to_cols_array_2d(),
                view_proj: vp.to_cols_array_2d(),
                inv_view_proj: vp.inverse().to_cols_array_2d(),
                screen: [w, w, 1. / w, 1. / w],
                ..*globals
            }],
        );
        let pixel = 2. * m.radius / (w * (eye - m.center).length());
        let mut image = Scene::build(
            f,
            &self.store,
            &vp,
            cascades,
            false,
            settings,
            pixel,
            Some(eye),
        );
        // Skin buffers are in source order even for culled actors. Only
        // the static instance lists differ, so upload both in one write.
        let offset = scene.instances.len() as u32;
        for b in &mut image.opaque {
            b.instances = (offset + b.instances.start)..(offset + b.instances.end);
        }
        scene.instances.append(&mut image.instances);
        self.prepare_pipelines(gpu, &image);
        Some(image)
    }

    pub(super) fn mirror_pass(&self, enc: &mut wgpu::CommandEncoder, scene: &Scene) {
        let Some(t) = self.screen.as_ref().and_then(|s| s.mirror.as_ref()) else {
            return;
        };
        let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("planar reflection"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: t.msaa.as_ref().unwrap_or(&t.image),
                resolve_target: t.msaa.as_ref().map(|_| &t.image),
                depth_slice: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                    store: if t.msaa.is_some() {
                        wgpu::StoreOp::Discard
                    } else {
                        wgpu::StoreOp::Store
                    },
                },
            }), t.lines.as_ref().map(|view| wgpu::RenderPassColorAttachment {
                view,
                resolve_target: None,
                depth_slice: None,
                ops: wgpu::Operations { load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT), store: wgpu::StoreOp::Discard },
            })][..1 + t.lines.is_some() as usize],
            depth_stencil_attachment: Some(clear_depth(&t.depth, 0., wgpu::StoreOp::Discard)),
            ..Default::default()
        });
        pass.set_bind_group(0, &t.write, &[]);
        self.draw_skinned(&mut pass, scene, Pass::Opaque);
        self.draw_batches(&mut pass, &scene.opaque, Pass::Opaque);
        if let Some(p) = self.pipelines.sky() {
            pass.set_pipeline(p);
            pass.draw(0..3, 0..1);
        }
        // Keep the eyes, lashes and transparent layers of the outfit.
        for (i, skin) in scene.skinned.iter().enumerate().filter(|(_, s)| s.visible) {
            self.draw_skinned_item(&mut pass, scene, i, Pass::Blend);
            if skin.face == FaceView::Close {
                self.draw_skinned_item(&mut pass, scene, i, Pass::Veiled);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn glass_is_the_frustum_even_off_axis() {
        let m = Mirror {
            center: vec3(-36., 14., 79.),
            rotation: Quat::from_rotation_y(0.71),
            radius: 2.,
        };
        let at = |v| m.center + m.rotation * v;
        for x in [-6., 0., 3.] {
            let (eye, _, vp) = projection(m, at(vec3(x, 1., -4.)), 300.).unwrap();
            assert!(eye.distance(at(vec3(x, 1., 4.))) < 0.0001);
            for corner in [Vec3::X, -Vec3::X, Vec3::Y, -Vec3::Y] {
                let p = at(corner * m.radius);
                let projected = vp.project_point3(eye.lerp(p, 2.));
                assert!(projected.with_z(0.).distance(corner) < 0.0001);
                assert!((0.0..1.0).contains(&projected.z));
                assert!(vp.project_point3(p).z > 1.);
            }
        }
        assert!(projection(m, at(Vec3::Z), 300.).is_none());
    }
}
