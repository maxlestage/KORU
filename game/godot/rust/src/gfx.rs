//! The drawing in Godot: koru-view's meshes as Godot meshes, the game's toon shading as
//! Godot shaders, and transforms. Everything goes straight to Godot's RenderingServer,
//! without nodes: the director decides what to draw every frame, Godot draws it.
//!
//! koru-view's world has Y up and Z forward (left-handed); Godot's has Z towards the
//! viewer. Every transform is mirrored on Z ([`to_godot`]), so the meshes stay as Rust
//! made them and the picture is the same as on the website.

use std::collections::HashMap;

use godot::classes::rendering_server::{ArrayType, PrimitiveType, ShadowCastingSetting};
use godot::classes::{Image, RenderingServer};
use godot::prelude::*;
use koru_view::anim::{Anim, REST, pose};
use koru_view::director::Style;
use koru_view::mesh::{Mesh, V3, add, dot, rotate, sub};
use koru_view::model::{Environment, Model};

/// A transform: the three columns of the rotation and scale, and the offset.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Affine {
    pub x: V3,
    pub y: V3,
    pub z: V3,
    pub o: V3,
}

impl Affine {
    pub const IDENTITY: Affine = Affine {
        x: [1.0, 0.0, 0.0],
        y: [0.0, 1.0, 0.0],
        z: [0.0, 0.0, 1.0],
        o: [0.0, 0.0, 0.0],
    };

    /// Translation, rotation (Euler degrees, Z then X then Y) and scale, as the website's
    /// renderer and the previews place things.
    pub fn trs(t: V3, euler: V3, s: V3) -> Affine {
        Affine {
            x: rotate([s[0], 0.0, 0.0], euler),
            y: rotate([0.0, s[1], 0.0], euler),
            z: rotate([0.0, 0.0, s[2]], euler),
            o: t,
        }
    }

    pub fn apply(&self, p: V3) -> V3 {
        [
            self.x[0] * p[0] + self.y[0] * p[1] + self.z[0] * p[2] + self.o[0],
            self.x[1] * p[0] + self.y[1] * p[1] + self.z[1] * p[2] + self.o[1],
            self.x[2] * p[0] + self.y[2] * p[1] + self.z[2] * p[2] + self.o[2],
        ]
    }

    fn turn(&self, v: V3) -> V3 {
        [
            self.x[0] * v[0] + self.y[0] * v[1] + self.z[0] * v[2],
            self.x[1] * v[0] + self.y[1] * v[1] + self.z[1] * v[2],
            self.x[2] * v[0] + self.y[2] * v[1] + self.z[2] * v[2],
        ]
    }

    /// `self` then `b` inside it (`self × b`).
    pub fn then(&self, b: &Affine) -> Affine {
        Affine {
            x: self.turn(b.x),
            y: self.turn(b.y),
            z: self.turn(b.z),
            o: self.apply(b.o),
        }
    }

    /// From a pose of koru-view's animations (offset, rotation, scale).
    pub fn pose(q: [f32; 9]) -> Affine {
        Affine::trs([q[0], q[1], q[2]], [q[3], q[4], q[5]], [q[6], q[7], q[8]])
    }
}

/// A point of koru-view's world in Godot's.
pub fn point(p: V3) -> Vector3 {
    Vector3::new(p[0], p[1], -p[2])
}

/// A transform of koru-view's world in Godot's: mirrored on Z.
pub fn to_godot(a: &Affine) -> Transform3D {
    let col = |c: V3| Vector3::new(c[0], c[1], -c[2]);
    Transform3D::new(Basis::from_cols(col(a.x), col(a.y), col(a.z)), point(a.o))
}

/// The camera at `eye` looking at `target` (koru-view's world), as Godot places it: it
/// looks along its −Z.
pub fn look_at(eye: V3, target: V3) -> Transform3D {
    let (e, t) = (point(eye), point(target));
    let z = (e - t).normalized();
    let x = Vector3::UP.cross(z).normalized();
    let y = z.cross(x);
    Transform3D::new(Basis::from_cols(x, y, z), e)
}

fn rs() -> Gd<RenderingServer> {
    RenderingServer::singleton()
}

/// A mesh uploaded to Godot, and a sphere around it (in its own space) to skip it when
/// it is out of sight.
pub struct GpuMesh {
    pub rid: Rid,
    pub centre: V3,
    pub radius: f32,
}

impl Drop for GpuMesh {
    fn drop(&mut self) {
        rs().free_rid(self.rid);
    }
}

/// The centre and radius of a sphere around the points.
pub fn bounds(points: &[V3]) -> (V3, f32) {
    if points.is_empty() {
        return ([0.0; 3], 0.0);
    }
    let (mut lo, mut hi) = (points[0], points[0]);
    for p in points {
        for k in 0..3 {
            lo[k] = lo[k].min(p[k]);
            hi[k] = hi[k].max(p[k]);
        }
    }
    let centre = [
        (lo[0] + hi[0]) / 2.0,
        (lo[1] + hi[1]) / 2.0,
        (lo[2] + hi[2]) / 2.0,
    ];
    let d = sub(hi, centre);
    (centre, dot(d, d).sqrt())
}

/// Uploads a mesh: positions, normals, colours (alpha: lit or glowing, grass tips),
/// texture coordinates when there are some. None when it is empty.
pub fn upload(mesh: &Mesh) -> Option<GpuMesh> {
    if mesh.positions.is_empty() || mesh.indices.is_empty() {
        return None;
    }
    let n = mesh.positions.len();
    let positions: PackedVector3Array = mesh
        .positions
        .iter()
        .map(|p| Vector3::new(p[0], p[1], p[2]))
        .collect();
    let normals: PackedVector3Array = (0..n)
        .map(|i| {
            let v = mesh.normals.get(i).copied().unwrap_or([0.0, 1.0, 0.0]);
            Vector3::new(v[0], v[1], v[2])
        })
        .collect();
    let colors: PackedColorArray = (0..n)
        .map(|i| {
            let c = mesh.colors.get(i).copied().unwrap_or([1.0; 4]);
            Color::from_rgba(c[0], c[1], c[2], c[3])
        })
        .collect();
    let indices: PackedInt32Array = mesh.indices.iter().map(|&i| i as i32).collect();
    let mut arrays = VarArray::new();
    arrays.resize(ArrayType::MAX.ord() as usize, &Variant::nil());
    arrays.set(ArrayType::VERTEX.ord() as usize, &positions.to_variant());
    arrays.set(ArrayType::NORMAL.ord() as usize, &normals.to_variant());
    arrays.set(ArrayType::COLOR.ord() as usize, &colors.to_variant());
    if mesh.uvs.len() == n {
        let uvs: PackedVector2Array = mesh.uvs.iter().map(|u| Vector2::new(u[0], u[1])).collect();
        arrays.set(ArrayType::TEX_UV.ord() as usize, &uvs.to_variant());
    }
    arrays.set(ArrayType::INDEX.ord() as usize, &indices.to_variant());
    let mut server = rs();
    let rid = server.mesh_create();
    server.mesh_add_surface_from_arrays(rid, PrimitiveType::TRIANGLES, &arrays);
    let (centre, radius) = bounds(&mesh.positions);
    Some(GpuMesh {
        rid,
        centre,
        radius,
    })
}

/// A part of a model, uploaded, with its motion.
pub struct GpuPart {
    pub name: &'static str,
    pub texture: Option<&'static str>,
    pub mesh: GpuMesh,
    pub pivot: V3,
    pub anim: Anim,
    pub phase: f32,
    pub amount: f32,
}

impl GpuPart {
    /// The part's own motion at `time`: still in calm mode when it only decorates; for
    /// a burst, every part at the burst's phase.
    pub fn matrix(&self, time: f32, calm: bool, burst: Option<f32>) -> Affine {
        let q = match burst {
            Some(phase) => pose(self.anim, phase, self.amount, time),
            None if calm && self.anim.decorative() => REST,
            None => pose(self.anim, self.phase, self.amount, time),
        };
        Affine::trs(
            add(self.pivot, [q[0], q[1], q[2]]),
            [q[3], q[4], q[5]],
            [q[6], q[7], q[8]],
        )
    }

    /// Where the part's sphere is, in its model's space.
    pub fn centre(&self) -> V3 {
        add(self.mesh.centre, self.pivot)
    }
}

pub struct GpuModel {
    pub parts: Vec<GpuPart>,
    /// How far its parts reach from its origin (metres, before scaling).
    pub reach: f32,
}

pub fn upload_model(model: &Model) -> GpuModel {
    let parts: Vec<GpuPart> = model
        .parts
        .iter()
        .filter_map(|p| {
            Some(GpuPart {
                name: p.name,
                texture: p.texture,
                mesh: upload(&p.mesh)?,
                pivot: p.pivot,
                anim: p.anim,
                phase: p.phase,
                amount: p.amount,
            })
        })
        .collect();
    let reach = parts
        .iter()
        .map(|p| {
            let c = p.centre();
            dot(c, c).sqrt() + p.mesh.radius
        })
        .fold(0.0f32, f32::max);
    GpuModel { parts, reach }
}

/// The shading of the game, the same formulas as the website's WebGL shader and the
/// previews: linear colours, light from the sky and the ground, a soft toon sun, a
/// glazed highlight, a rim of backlight, fog, ACES, a little more colour. Godot then
/// turns the linear colour to the screen's.
const SHADER: &str = r#"
shader_type spatial;
render_mode RENDER_MODE;

uniform float gloss = 0.0;
uniform float fog_amount = 1.0;
uniform float outline = 0.0;
uniform float near_fade = 0.0;
uniform float detail = 0.0;
uniform sampler2D tex : hint_default_white, filter_linear_mipmap, repeat_disable;

global uniform vec3 koru_sun_dir;
global uniform vec3 koru_sun;
global uniform vec3 koru_sky;
global uniform vec3 koru_ground;
global uniform vec3 koru_fog;
global uniform vec2 koru_fog_range;
global uniform vec4 koru_focus;
global uniform float koru_wind;

varying vec3 v_world;
varying vec3 v_normal;
varying vec4 v_color;

vec3 lin(vec3 c) { return pow(c, vec3(2.2)); }
float hash(vec2 p) { return fract(sin(dot(p, vec2(127.1, 311.7))) * 43758.5453); }
float vnoise(vec2 p) {
    vec2 i = floor(p);
    vec2 f = fract(p);
    f = f * f * (3.0 - 2.0 * f);
    return mix(mix(hash(i), hash(i + vec2(1.0, 0.0)), f.x),
               mix(hash(i + vec2(0.0, 1.0)), hash(i + vec2(1.0, 1.0)), f.x), f.y);
}
vec3 aces(vec3 x) {
    return clamp((x * (2.51 * x + 0.03)) / (x * (2.43 * x + 0.59) + 0.14), 0.0, 1.0);
}

void vertex() {
    vec3 n = normalize(NORMAL);
    vec3 w = VERTEX + n * outline;
    // Grass: the tips (alpha just under 1) sway in gusts of wind.
    float sway = clamp((1.0 - COLOR.a) * 100.0, 0.0, 1.0) * step(0.98, COLOR.a) * koru_wind;
    float gust = sin(TIME * 1.7 + w.x * 0.45 + w.z * 0.3) * 0.5 + 0.5;
    w.x += sway * (sin(TIME * 2.3 + w.x * 1.3 + w.z * 0.7) * 0.05 + gust * 0.08);
    w.z += sway * cos(TIME * 1.9 + w.z * 1.1) * 0.04;
    VERTEX = w;
    v_world = w;
    v_normal = n;
    v_color = COLOR;
}

void fragment() {
    vec3 eye = CAMERA_POSITION_WORLD;
    float dist = distance(eye, v_world);
    float pattern = fract(sin(dot(floor(FRAGCOORD.xy), vec2(12.9898, 78.233))) * 43758.5453);
    // Props right in front of the camera fade away instead of hiding the player.
    if (dist < near_fade && pattern > (dist - near_fade * 0.4) / (near_fade * 0.6)) {
        discard;
    }
    // Props between the camera and the character open around the line of sight.
    if (near_fade > 0.0 && koru_focus.w > 0.0) {
        vec3 seg = koru_focus.xyz - eye;
        float len = max(length(seg), 1e-3);
        float along = dot(v_world - eye, seg) / len;
        float off = distance(v_world, eye + seg * clamp(along / len, 0.0, 1.0));
        float keep = max(smoothstep(0.45, 1.0, off / 1.7), 1.0 - smoothstep(0.25, 0.6, len - along));
        if (pattern > keep) {
            discard;
        }
    }
    vec3 base = lin(v_color.rgb * texture(tex, UV).rgb);
    if (detail > 1.5) {
        vec2 q = v_world.xz;
        float r1 = vnoise(q * 0.9 + vec2(TIME * 0.35, TIME * 0.6));
        float r2 = vnoise(q * 2.7 - vec2(TIME * 0.5, TIME * 0.2));
        base *= 0.85 + r1 * 0.2 + r2 * 0.12;
        base += vec3(0.5, 0.6, 0.65) * smoothstep(0.82, 0.95, r1 * 0.6 + r2 * 0.4);
    } else if (detail > 0.0) {
        vec2 q = v_world.xz;
        float n1 = vnoise(q * 0.31);
        float n2 = vnoise(q * 1.3 + 17.0);
        float n3 = vnoise(q * 5.1 + 41.0);
        float near = 1.0 - smoothstep(14.0, 40.0, dist);
        base *= 1.0 + (n1 - 0.5) * 0.3 + ((n2 - 0.5) * 0.22 + (n3 - 0.5) * 0.18) * near;
        base = mix(base, base * vec3(1.18, 1.08, 0.7), smoothstep(0.6, 0.85, n1) * 0.55);
    }
    float fog = clamp((dist - koru_fog_range.x) / (koru_fog_range.y - koru_fog_range.x), 0.0, 1.0) * fog_amount;
    vec3 rgb;
    if (outline > 0.0) {
        rgb = base * 0.12 + vec3(0.008, 0.012, 0.02);
    } else {
        vec3 n = normalize(v_normal);
        vec3 v = normalize(eye - v_world);
        if (dot(n, v) < 0.0) {
            n = -n;
        }
        vec3 l = -koru_sun_dir;
        float ndl = dot(n, l);
        float diff = smoothstep(-0.2, 0.25, ndl) * 0.72 + smoothstep(0.45, 0.7, ndl) * 0.28;
        vec3 hemi = mix(lin(koru_ground), lin(koru_sky), n.y * 0.5 + 0.5);
        vec3 h = normalize(l + v);
        float ndh = max(dot(n, h), 0.0);
        float spec = (smoothstep(0.6, 0.78, pow(ndh, 40.0)) * 0.8 + pow(ndh, 8.0) * 0.25) * gloss;
        float rim = pow(1.0 - max(dot(n, v), 0.0), 3.0);
        vec3 sun = lin(koru_sun);
        vec3 lit = base * (hemi * 0.42 + sun * diff * 1.3)
            + sun * spec * 0.55
            + (sun * diff + hemi) * rim * 0.22;
        rgb = mix(base * 1.15, lit, v_color.a > 0.98 ? 1.0 : v_color.a);
    }
    rgb = mix(rgb, lin(koru_fog), fog);
    rgb = aces(rgb);
    rgb = pow(rgb, vec3(1.0 / 2.2));
    float luma = dot(rgb, vec3(0.299, 0.587, 0.114));
    rgb = clamp(mix(vec3(luma), rgb, 1.2), 0.0, 1.0);
    // Back to linear: Godot turns it to the screen's colours.
    ALBEDO = pow(rgb, vec3(2.2));
}
"#;

/// The three ways of drawing: a shape, its outline (the shape a little bigger, seen from
/// behind) and the sky (behind everything, writing no depth).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Pass {
    Shape,
    Outline,
    Sky,
}

impl Pass {
    fn mode(self) -> &'static str {
        match self {
            Pass::Shape => "unshaded, cull_disabled, world_vertex_coords, shadows_disabled",
            Pass::Outline => "unshaded, cull_back, world_vertex_coords, shadows_disabled",
            Pass::Sky => {
                "unshaded, cull_disabled, world_vertex_coords, shadows_disabled, depth_draw_never"
            }
        }
    }
}

/// The shaders, the materials (one per way of drawing, style and texture) and the
/// textures, made once and kept.
pub struct Materials {
    shaders: HashMap<Pass, Rid>,
    materials: HashMap<(Pass, [u32; 5], Option<&'static str>), Rid>,
    textures: HashMap<&'static str, Rid>,
}

impl Materials {
    pub fn new() -> Materials {
        let mut server = rs();
        let shaders = [Pass::Shape, Pass::Outline, Pass::Sky]
            .into_iter()
            .map(|pass| {
                let shader = server.shader_create();
                server.shader_set_code(shader, &SHADER.replace("RENDER_MODE", pass.mode()));
                (pass, shader)
            })
            .collect();
        Materials {
            shaders,
            materials: HashMap::new(),
            textures: HashMap::new(),
        }
    }

    fn texture(&mut self, name: &'static str) -> Option<Rid> {
        if let Some(t) = self.textures.get(name) {
            return Some(*t);
        }
        let bytes = koru_view::textures::bytes(name)?;
        let mut image = Image::new_gd();
        if image.load_jpg_from_buffer(&PackedByteArray::from(bytes)) != godot::global::Error::OK {
            return None;
        }
        image.generate_mipmaps();
        let rid = rs().texture_2d_create(&image);
        self.textures.insert(name, rid);
        Some(rid)
    }

    /// The material of a part drawn with `style`; for a shape with an outline, the
    /// outline comes as its next pass.
    pub fn get(&mut self, pass: Pass, style: Style, texture: Option<&'static str>) -> Rid {
        let key = (pass, style.floats().map(f32::to_bits), texture);
        if let Some(m) = self.materials.get(&key) {
            return *m;
        }
        let tex = texture.and_then(|t| self.texture(t));
        let next = (pass == Pass::Shape && style.outline > 0.0)
            .then(|| self.get(Pass::Outline, style, texture));
        let mut server = rs();
        let m = server.material_create();
        server.material_set_shader(m, self.shaders[&pass]);
        let params = [
            ("gloss", style.gloss),
            ("fog_amount", style.fog),
            (
                "outline",
                if pass == Pass::Outline {
                    style.outline
                } else {
                    0.0
                },
            ),
            ("near_fade", style.near),
            ("detail", style.detail),
        ];
        for (name, value) in params {
            server.material_set_param(m, name, &value.to_variant());
        }
        if let Some(t) = tex {
            server.material_set_param(m, "tex", &t.to_variant());
        }
        if pass == Pass::Sky {
            // The sky first, then everything over it.
            server.material_set_render_priority(m, 100);
        }
        if let Some(next) = next {
            server.material_set_next_pass(m, next);
        }
        self.materials.insert(key, m);
        m
    }
}

impl Drop for Materials {
    fn drop(&mut self) {
        let mut server = rs();
        for rid in self
            .materials
            .values()
            .chain(self.textures.values())
            .chain(self.shaders.values())
        {
            server.free_rid(*rid);
        }
    }
}

/// Instances of meshes in the world, reused frame after frame: those not used in a
/// frame are hidden.
pub struct Instances {
    scenario: Rid,
    pool: Vec<(Rid, Rid)>,
    used: usize,
}

impl Instances {
    pub fn new(scenario: Rid) -> Instances {
        Instances {
            scenario,
            pool: Vec::new(),
            used: 0,
        }
    }

    pub fn begin(&mut self) {
        self.used = 0;
    }

    /// Draws `mesh` with `material` at `at` (koru-view's world) this frame.
    pub fn draw(&mut self, mesh: Rid, material: Rid, at: &Affine) {
        let mut server = rs();
        if self.used == self.pool.len() {
            let instance = server.instance_create2(mesh, self.scenario);
            server.instance_geometry_set_cast_shadows_setting(instance, ShadowCastingSetting::OFF);
            self.pool.push((instance, mesh));
        }
        let (instance, base) = self.pool[self.used];
        if base != mesh {
            server.instance_set_base(instance, mesh);
            self.pool[self.used].1 = mesh;
        }
        server.instance_geometry_set_material_override(instance, material);
        server.instance_set_transform(instance, to_godot(at));
        server.instance_set_visible(instance, true);
        self.used += 1;
    }

    /// Hides what this frame did not draw.
    pub fn end(&mut self) {
        let mut server = rs();
        for (instance, _) in &self.pool[self.used..] {
            server.instance_set_visible(*instance, false);
        }
    }

    /// Forgets the instances showing `mesh`, before it is freed.
    pub fn forget(&mut self, mesh: Rid) {
        let mut server = rs();
        self.pool.retain(|(instance, base)| {
            if *base == mesh {
                server.free_rid(*instance);
                false
            } else {
                true
            }
        });
        self.used = self.used.min(self.pool.len());
    }
}

impl Drop for Instances {
    fn drop(&mut self) {
        let mut server = rs();
        for (instance, _) in &self.pool {
            server.free_rid(*instance);
        }
    }
}

/// The light of the region for the shader: sun, sky, ground and fog.
pub fn light(env: &Environment, focus: Option<V3>, wind: bool) {
    let mut server = rs();
    let rgb = |c: [f32; 4]| Vector3::new(c[0], c[1], c[2]);
    let mut set = |name: &str, value: Variant| server.global_shader_parameter_set(name, &value);
    set("koru_sun_dir", point(env.sun_direction).to_variant());
    set("koru_sun", rgb(env.sun).to_variant());
    set("koru_sky", rgb(env.sky_top).to_variant());
    set("koru_ground", rgb(env.ambient).to_variant());
    set("koru_fog", rgb(env.fog).to_variant());
    set(
        "koru_fog_range",
        Vector2::new(env.fog_start, env.fog_end).to_variant(),
    );
    let focus = focus.map_or(Vector4::ZERO, |f| {
        let p = point(f);
        Vector4::new(p.x, p.y, p.z, 1.0)
    });
    set("koru_focus", focus.to_variant());
    set("koru_wind", (if wind { 1.0f32 } else { 0.0 }).to_variant());
}

/// How bright and coloured the fog is: the background behind the sky.
pub fn fog_color(env: &Environment) -> Color {
    Color::from_rgb(env.fog[0], env.fog[1], env.fog[2])
}
