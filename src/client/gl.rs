//! A small WebGL 2 renderer, in Rust: the meshes of koru-view with the toon shading of the
//! game (the same formulas as the Unity shader and the previews), fog, and the textures
//! of the characters, fetched from the server.

use std::cell::RefCell;
use std::collections::HashMap;

use js_sys::{Float32Array, Uint32Array};
use koru_view::mesh::{Mesh, V3, cross, dot, normalize, rotate, sub};
use koru_view::model::Environment;
use wasm_bindgen::JsCast;
use web_sys::{
    HtmlCanvasElement, HtmlImageElement, WebGl2RenderingContext as Gl2, WebGlProgram, WebGlShader,
    WebGlTexture, WebGlUniformLocation, WebGlVertexArrayObject,
};

const VERTEX: &str = r#"#version 300 es
in vec3 a_pos;
in vec3 a_normal;
in vec4 a_color;
in vec2 a_uv;
uniform mat4 u_model;
uniform mat4 u_vp;
uniform float u_outline;
uniform float u_time;
uniform float u_wind;
out vec3 v_normal;
out vec3 v_world;
out vec4 v_color;
out vec2 v_uv;
void main() {
    vec3 n = normalize(mat3(u_model) * a_normal);
    vec4 w = u_model * vec4(a_pos, 1.0);
    // The outline pass: the shape a little bigger, seen from behind.
    w.xyz += n * u_outline;
    // Grass: the tips (alpha just under 1) sway in gusts of wind.
    float sway = clamp((1.0 - a_color.a) * 100.0, 0.0, 1.0) * step(0.98, a_color.a) * u_wind;
    float gust = sin(u_time * 1.7 + w.x * 0.45 + w.z * 0.3) * 0.5 + 0.5;
    w.x += sway * (sin(u_time * 2.3 + w.x * 1.3 + w.z * 0.7) * 0.05 + gust * 0.08);
    w.z += sway * cos(u_time * 1.9 + w.z * 1.1) * 0.04;
    v_world = w.xyz;
    v_normal = n;
    v_color = a_color;
    v_uv = a_uv;
    gl_Position = u_vp * w;
}
"#;

const FRAGMENT: &str = r#"#version 300 es
precision highp float;
in vec3 v_normal;
in vec3 v_world;
in vec4 v_color;
in vec2 v_uv;
uniform sampler2D u_tex;
uniform vec3 u_sun_dir;
uniform vec3 u_sun;
uniform vec3 u_sky;
uniform vec3 u_ground;
uniform vec3 u_fog;
uniform vec2 u_fog_range;
uniform float u_fog_amount;
uniform vec3 u_eye;
uniform float u_gloss;
uniform float u_outline;
uniform float u_near;
uniform vec4 u_focus;
uniform float u_detail;
uniform float u_time;
out vec4 o;

vec3 lin(vec3 c) { return pow(c, vec3(2.2)); }
float hash(vec2 p) {
    return fract(sin(dot(p, vec2(127.1, 311.7))) * 43758.5453);
}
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

void main() {
    // Props right in front of the camera fade away instead of hiding the player.
    float dist = distance(u_eye, v_world);
    if (dist < u_near) {
        float pattern = fract(sin(dot(floor(gl_FragCoord.xy), vec2(12.9898, 78.233))) * 43758.5453);
        if (pattern > (dist - u_near * 0.4) / (u_near * 0.6)) discard;
    }
    // Props between the camera and the character open around the line of sight, so
    // that a tree never hides it.
    if (u_near > 0.0 && u_focus.w > 0.0) {
        vec3 seg = u_focus.xyz - u_eye;
        float len = max(length(seg), 1e-3);
        float along = dot(v_world - u_eye, seg) / len;
        float off = distance(v_world, u_eye + seg * clamp(along / len, 0.0, 1.0));
        // Open in front of the character, never at it or behind it.
        float keep = max(smoothstep(0.45, 1.0, off / 1.7), 1.0 - smoothstep(0.25, 0.6, len - along));
        float pattern = fract(sin(dot(floor(gl_FragCoord.xy), vec2(12.9898, 78.233))) * 43758.5453);
        if (pattern > keep) discard;
    }
    vec3 base = lin(v_color.rgb * texture(u_tex, v_uv).rgb);
    if (u_detail > 1.5) {
        // Water: ripples drifting with the current, and glints of light.
        vec2 q = v_world.xz;
        float r1 = vnoise(q * 0.9 + vec2(u_time * 0.35, u_time * 0.6));
        float r2 = vnoise(q * 2.7 - vec2(u_time * 0.5, u_time * 0.2));
        base *= 0.85 + r1 * 0.2 + r2 * 0.12;
        base += vec3(0.5, 0.6, 0.65) * smoothstep(0.82, 0.95, r1 * 0.6 + r2 * 0.4);
    } else if (u_detail > 0.0) {
        // The land up close: patches of light and dark, sun-dried spots and fine grain,
        // fading with distance so that it never shimmers.
        vec2 q = v_world.xz;
        float n1 = vnoise(q * 0.31);
        float n2 = vnoise(q * 1.3 + 17.0);
        float n3 = vnoise(q * 5.1 + 41.0);
        float near = 1.0 - smoothstep(14.0, 40.0, dist);
        base *= 1.0 + (n1 - 0.5) * 0.3 + ((n2 - 0.5) * 0.22 + (n3 - 0.5) * 0.18) * near;
        base = mix(base, base * vec3(1.18, 1.08, 0.7), smoothstep(0.6, 0.85, n1) * 0.55);
    }
    float fog = clamp((distance(u_eye, v_world) - u_fog_range.x) / (u_fog_range.y - u_fog_range.x), 0.0, 1.0) * u_fog_amount;
    vec3 rgb;
    if (u_outline > 0.0) {
        // A dark line around the shape, in its own colour.
        rgb = base * 0.12 + vec3(0.008, 0.012, 0.02);
    } else {
        vec3 n = normalize(v_normal);
        vec3 v = normalize(u_eye - v_world);
        if (dot(n, v) < 0.0) n = -n;
        vec3 l = -u_sun_dir;
        float ndl = dot(n, l);
        // Soft toon light: a broad lit side and a brighter band.
        float diff = smoothstep(-0.2, 0.25, ndl) * 0.72 + smoothstep(0.45, 0.7, ndl) * 0.28;
        vec3 hemi = mix(lin(u_ground), lin(u_sky), n.y * 0.5 + 0.5);
        vec3 h = normalize(l + v);
        // A crisp highlight and a soft sheen, like a glazed figurine.
        float ndh = max(dot(n, h), 0.0);
        float spec = (smoothstep(0.6, 0.78, pow(ndh, 40.0)) * 0.8 + pow(ndh, 8.0) * 0.25) * u_gloss;
        float rim = pow(1.0 - max(dot(n, v), 0.0), 3.0);
        vec3 sun = lin(u_sun);
        vec3 lit = base * (hemi * 0.42 + sun * diff * 1.3)
            + sun * spec * 0.55
            + (sun * diff + hemi) * rim * 0.22;
        rgb = mix(base * 1.15, lit, v_color.a > 0.98 ? 1.0 : v_color.a);
    }
    rgb = mix(rgb, lin(u_fog), fog);
    rgb = aces(rgb);
    rgb = pow(rgb, vec3(1.0 / 2.2));
    // A little more colour, like a painted picture.
    float luma = dot(rgb, vec3(0.299, 0.587, 0.114));
    o = vec4(clamp(mix(vec3(luma), rgb, 1.2), 0.0, 1.0), 1.0);
}
"#;

const VIGNETTE_VERTEX: &str = r#"#version 300 es
out vec2 v_uv;
void main() {
    vec2 p = vec2(float((gl_VertexID << 1) & 2), float(gl_VertexID & 2));
    v_uv = p;
    gl_Position = vec4(p * 2.0 - 1.0, 0.0, 1.0);
}
"#;

const VIGNETTE_FRAGMENT: &str = r#"#version 300 es
precision mediump float;
in vec2 v_uv;
out vec4 o;
void main() {
    vec2 d = v_uv - 0.5;
    float k = smoothstep(0.45, 0.95, length(d * vec2(1.1, 0.9)));
    o = vec4(0.02, 0.05, 0.06, k * 0.3);
}
"#;

/// How a mesh is drawn: decided by the game's presentation (koru-view).
pub use koru_view::director::Style;

/// A 4 × 4 matrix, column by column (as WebGL reads it).
pub type Mat4 = [f32; 16];

pub fn mul(a: &Mat4, b: &Mat4) -> Mat4 {
    let mut out = [0.0; 16];
    for c in 0..4 {
        for r in 0..4 {
            out[c * 4 + r] = (0..4).map(|k| a[k * 4 + r] * b[c * 4 + k]).sum();
        }
    }
    out
}

/// Translation, rotation (Euler degrees, Unity's order) and scale.
pub fn trs(t: V3, euler: V3, s: V3) -> Mat4 {
    let x = rotate([s[0], 0.0, 0.0], euler);
    let y = rotate([0.0, s[1], 0.0], euler);
    let z = rotate([0.0, 0.0, s[2]], euler);
    [
        x[0], x[1], x[2], 0.0, y[0], y[1], y[2], 0.0, z[0], z[1], z[2], 0.0, t[0], t[1], t[2], 1.0,
    ]
}

/// The camera's view and projection: `eye` looking at `target`, vertical field of view
/// in degrees. The world is Unity's: Y up, Z forward.
pub fn view_projection(eye: V3, target: V3, fov: f32, aspect: f32) -> Mat4 {
    let f = normalize(sub(target, eye));
    let r = normalize(cross([0.0, 1.0, 0.0], f));
    let u = cross(f, r);
    let (near, far) = (0.1f32, 220.0f32);
    let t = 1.0 / (fov.to_radians() / 2.0).tan();
    // View: x along `r`, y along `u`, depth along `f` (in front: positive).
    let view: Mat4 = [
        r[0],
        u[0],
        f[0],
        0.0,
        r[1],
        u[1],
        f[1],
        0.0,
        r[2],
        u[2],
        f[2],
        0.0,
        -dot(r, eye),
        -dot(u, eye),
        -dot(f, eye),
        1.0,
    ];
    let a = (far + near) / (far - near);
    let b = -2.0 * far * near / (far - near);
    let projection: Mat4 = [
        t / aspect,
        0.0,
        0.0,
        0.0,
        0.0,
        t,
        0.0,
        0.0,
        0.0,
        0.0,
        a,
        1.0,
        0.0,
        0.0,
        b,
        0.0,
    ];
    mul(&projection, &view)
}

/// A mesh on the graphics card.
pub struct GpuMesh {
    vao: WebGlVertexArrayObject,
    count: i32,
    texture: Option<&'static str>,
}

pub struct Renderer {
    pub gl: Gl2,
    /// The style of the last part drawn: the next one with the same style skips setting
    /// it again.
    last_style: std::cell::Cell<Option<Style>>,
    program: WebGlProgram,
    vignette: Option<WebGlProgram>,
    u_sky: Option<WebGlUniformLocation>,
    u_ground: Option<WebGlUniformLocation>,
    u_fog_amount: Option<WebGlUniformLocation>,
    u_gloss: Option<WebGlUniformLocation>,
    u_outline: Option<WebGlUniformLocation>,
    u_near: Option<WebGlUniformLocation>,
    u_detail: Option<WebGlUniformLocation>,
    u_time: Option<WebGlUniformLocation>,
    u_wind: Option<WebGlUniformLocation>,
    u_focus: Option<WebGlUniformLocation>,
    u_model: Option<WebGlUniformLocation>,
    u_vp: Option<WebGlUniformLocation>,
    u_sun_dir: Option<WebGlUniformLocation>,
    u_sun: Option<WebGlUniformLocation>,
    u_fog: Option<WebGlUniformLocation>,
    u_fog_range: Option<WebGlUniformLocation>,
    u_eye: Option<WebGlUniformLocation>,
    /// White: what untextured meshes (and textures still on their way) show.
    white: Option<WebGlTexture>,
    textures: RefCell<HashMap<&'static str, WebGlTexture>>,
}

fn shader(gl: &Gl2, kind: u32, source: &str) -> Option<WebGlShader> {
    let s = gl.create_shader(kind)?;
    gl.shader_source(&s, source);
    gl.compile_shader(&s);
    if gl.get_shader_parameter(&s, Gl2::COMPILE_STATUS).as_bool() != Some(true) {
        web_sys::console::warn_1(&gl.get_shader_info_log(&s).unwrap_or_default().into());
        return None;
    }
    Some(s)
}

impl Renderer {
    /// A renderer on `canvas`, or `None` without WebGL 2.
    pub fn new(canvas: &HtmlCanvasElement) -> Option<Renderer> {
        let gl: Gl2 = canvas.get_context("webgl2").ok()??.dyn_into().ok()?;
        let program = gl.create_program()?;
        gl.attach_shader(&program, &shader(&gl, Gl2::VERTEX_SHADER, VERTEX)?);
        gl.attach_shader(&program, &shader(&gl, Gl2::FRAGMENT_SHADER, FRAGMENT)?);
        gl.bind_attrib_location(&program, 0, "a_pos");
        gl.bind_attrib_location(&program, 1, "a_normal");
        gl.bind_attrib_location(&program, 2, "a_color");
        gl.bind_attrib_location(&program, 3, "a_uv");
        gl.link_program(&program);
        if gl
            .get_program_parameter(&program, Gl2::LINK_STATUS)
            .as_bool()
            != Some(true)
        {
            return None;
        }
        let u = |name: &str| gl.get_uniform_location(&program, name);
        let vignette = (|| {
            let p = gl.create_program()?;
            gl.attach_shader(&p, &shader(&gl, Gl2::VERTEX_SHADER, VIGNETTE_VERTEX)?);
            gl.attach_shader(&p, &shader(&gl, Gl2::FRAGMENT_SHADER, VIGNETTE_FRAGMENT)?);
            gl.link_program(&p);
            Some(p)
        })();
        let white = blank(&gl);
        gl.use_program(Some(&program));
        gl.uniform1i(gl.get_uniform_location(&program, "u_tex").as_ref(), 0);
        Some(Renderer {
            last_style: std::cell::Cell::new(None),
            white,
            textures: RefCell::new(HashMap::new()),
            vignette,
            u_sky: u("u_sky"),
            u_ground: u("u_ground"),
            u_fog_amount: u("u_fog_amount"),
            u_gloss: u("u_gloss"),
            u_outline: u("u_outline"),
            u_near: u("u_near"),
            u_detail: u("u_detail"),
            u_time: u("u_time"),
            u_wind: u("u_wind"),
            u_focus: u("u_focus"),
            u_model: u("u_model"),
            u_vp: u("u_vp"),
            u_sun_dir: u("u_sun_dir"),
            u_sun: u("u_sun"),
            u_fog: u("u_fog"),
            u_fog_range: u("u_fog_range"),
            u_eye: u("u_eye"),
            program,
            gl,
        })
    }

    /// Sends a mesh to the graphics card.
    pub fn upload(&self, mesh: &Mesh) -> Option<GpuMesh> {
        self.upload_textured(mesh, None)
    }

    /// The texture of this name: white at first, then the picture once it has arrived.
    fn texture(&self, name: &'static str) -> Option<WebGlTexture> {
        if let Some(t) = self.textures.borrow().get(name) {
            return Some(t.clone());
        }
        let t = blank(&self.gl)?;
        self.textures.borrow_mut().insert(name, t.clone());
        let image = HtmlImageElement::new().ok()?;
        let (gl, tex, img) = (self.gl.clone(), t.clone(), image.clone());
        let loaded = wasm_bindgen::closure::Closure::once_into_js(move || {
            gl.bind_texture(Gl2::TEXTURE_2D, Some(&tex));
            let _ = gl.tex_image_2d_with_u32_and_u32_and_html_image_element(
                Gl2::TEXTURE_2D,
                0,
                Gl2::RGBA as i32,
                Gl2::RGBA,
                Gl2::UNSIGNED_BYTE,
                &img,
            );
            gl.generate_mipmap(Gl2::TEXTURE_2D);
            gl.tex_parameteri(
                Gl2::TEXTURE_2D,
                Gl2::TEXTURE_MIN_FILTER,
                Gl2::LINEAR_MIPMAP_LINEAR as i32,
            );
        });
        image.set_onload(Some(loaded.unchecked_ref()));
        image.set_src(&format!(
            "../../people/{name}.jpg?v={}",
            koru_view::textures::VERSION
        ));
        Some(t)
    }

    /// Sends a mesh to the graphics card, with the texture laid over its colours.
    pub fn upload_textured(&self, mesh: &Mesh, texture: Option<&'static str>) -> Option<GpuMesh> {
        let gl = &self.gl;
        let vao = gl.create_vertex_array()?;
        gl.bind_vertex_array(Some(&vao));
        let attribute = |index: u32, size: i32, data: &[f32]| {
            let buffer = gl.create_buffer();
            gl.bind_buffer(Gl2::ARRAY_BUFFER, buffer.as_ref());
            gl.buffer_data_with_array_buffer_view(
                Gl2::ARRAY_BUFFER,
                &Float32Array::from(data),
                Gl2::STATIC_DRAW,
            );
            gl.enable_vertex_attrib_array(index);
            gl.vertex_attrib_pointer_with_i32(index, size, Gl2::FLOAT, false, 0, 0);
        };
        attribute(0, 3, mesh.positions.as_flattened());
        attribute(1, 3, mesh.normals.as_flattened());
        attribute(2, 4, mesh.colors.as_flattened());
        let textured = texture.is_some() && mesh.uvs.len() == mesh.positions.len();
        if textured {
            attribute(3, 2, mesh.uvs.as_flattened());
        }
        let indices = gl.create_buffer();
        gl.bind_buffer(Gl2::ELEMENT_ARRAY_BUFFER, indices.as_ref());
        gl.buffer_data_with_array_buffer_view(
            Gl2::ELEMENT_ARRAY_BUFFER,
            &Uint32Array::from(mesh.indices.as_slice()),
            Gl2::STATIC_DRAW,
        );
        gl.bind_vertex_array(None);
        Some(GpuMesh {
            vao,
            count: mesh.indices.len() as i32,
            texture: texture.filter(|_| textured),
        })
    }

    /// Starts a frame: size, clear, light and camera.
    pub fn begin(&self, width: i32, height: i32, env: &Environment, vp: &Mat4, eye: V3) {
        let gl = &self.gl;
        gl.viewport(0, 0, width, height);
        let sky = env.sky_horizon;
        gl.clear_color(sky[0], sky[1], sky[2], 1.0);
        gl.clear(Gl2::COLOR_BUFFER_BIT | Gl2::DEPTH_BUFFER_BIT);
        gl.enable(Gl2::DEPTH_TEST);
        gl.disable(Gl2::CULL_FACE);
        gl.use_program(Some(&self.program));
        self.last_style.set(None);
        gl.uniform_matrix4fv_with_f32_array(self.u_vp.as_ref(), false, vp);
        gl.uniform3fv_with_f32_array(self.u_sun_dir.as_ref(), &env.sun_direction);
        gl.uniform3fv_with_f32_array(self.u_sun.as_ref(), &env.sun[..3]);
        // The light from above (sky) and from below (ground) on every surface.
        let a = env.ambient;
        let top = env.sky_top;
        let sky = [
            (a[0] + top[0]) * 0.55,
            (a[1] + top[1]) * 0.55,
            (a[2] + top[2]) * 0.55,
        ];
        let ground = [a[0] * 0.5 + 0.06, a[1] * 0.55 + 0.08, a[2] * 0.4 + 0.03];
        gl.uniform3fv_with_f32_array(self.u_sky.as_ref(), &sky);
        gl.uniform3fv_with_f32_array(self.u_ground.as_ref(), &ground);
        gl.uniform3fv_with_f32_array(self.u_fog.as_ref(), &env.fog[..3]);
        gl.uniform2f(self.u_fog_range.as_ref(), env.fog_start, env.fog_end);
        gl.uniform3fv_with_f32_array(self.u_eye.as_ref(), &eye);
    }

    pub fn draw(&self, mesh: &GpuMesh, model: &Mat4) {
        self.draw_styled(mesh, model, Style::MATT);
    }

    /// Draws a mesh; with an outline, first its dark hull seen from behind.
    pub fn draw_styled(&self, mesh: &GpuMesh, model: &Mat4, style: Style) {
        let gl = &self.gl;
        gl.uniform_matrix4fv_with_f32_array(self.u_model.as_ref(), false, model);
        if self.last_style.get() != Some(style) {
            gl.uniform1f(self.u_fog_amount.as_ref(), style.fog);
            gl.uniform1f(self.u_gloss.as_ref(), style.gloss);
            gl.uniform1f(self.u_near.as_ref(), style.near);
            gl.uniform1f(self.u_detail.as_ref(), style.detail);
            self.last_style.set(Some(style));
        }
        gl.bind_vertex_array(Some(&mesh.vao));
        let texture = match mesh.texture {
            Some(name) => self.texture(name),
            None => self.white.clone(),
        };
        gl.active_texture(Gl2::TEXTURE0);
        gl.bind_texture(Gl2::TEXTURE_2D, texture.as_ref());
        if style.outline > 0.0 {
            // Front faces turn clockwise on screen: hide them, keep the hull's back.
            gl.enable(Gl2::CULL_FACE);
            gl.front_face(Gl2::CW);
            gl.cull_face(Gl2::FRONT);
            gl.uniform1f(self.u_outline.as_ref(), style.outline);
            gl.draw_elements_with_i32(Gl2::TRIANGLES, mesh.count, Gl2::UNSIGNED_INT, 0);
            gl.disable(Gl2::CULL_FACE);
        }
        gl.uniform1f(self.u_outline.as_ref(), 0.0);
        gl.draw_elements_with_i32(Gl2::TRIANGLES, mesh.count, Gl2::UNSIGNED_INT, 0);
    }

    /// Draws without writing depth (the sky, far behind everything).
    pub fn draw_far(&self, mesh: &GpuMesh, model: &Mat4) {
        self.gl.depth_mask(false);
        self.draw_styled(
            mesh,
            model,
            Style {
                gloss: 0.0,
                fog: 0.0,
                outline: 0.0,
                near: 0.0,
                detail: 0.0,
            },
        );
        self.gl.depth_mask(true);
    }

    /// The wind on the grass: the time in seconds, and how strong (0: still).
    pub fn wind(&self, time: f32, amount: f32) {
        self.gl.uniform1f(self.u_time.as_ref(), time);
        self.gl.uniform1f(self.u_wind.as_ref(), amount);
    }

    /// The character the camera follows: the props between them open around the line
    /// of sight (none: nothing opens).
    pub fn focus(&self, at: Option<[f32; 3]>) {
        let v = at.map_or([0.0; 4], |p| [p[0], p[1], p[2], 1.0]);
        self.gl.uniform4fv_with_f32_array(self.u_focus.as_ref(), &v);
    }

    /// Darkens the edges of the picture a little.
    pub fn vignette(&self) {
        let Some(p) = &self.vignette else { return };
        let gl = &self.gl;
        gl.use_program(Some(p));
        gl.disable(Gl2::DEPTH_TEST);
        gl.enable(Gl2::BLEND);
        gl.blend_func(Gl2::SRC_ALPHA, Gl2::ONE_MINUS_SRC_ALPHA);
        gl.bind_vertex_array(None);
        gl.draw_arrays(Gl2::TRIANGLES, 0, 3);
        gl.disable(Gl2::BLEND);
        gl.enable(Gl2::DEPTH_TEST);
        gl.use_program(Some(&self.program));
    }
}

/// A texture of one white pixel, repeating.
fn blank(gl: &Gl2) -> Option<WebGlTexture> {
    let t = gl.create_texture()?;
    gl.bind_texture(Gl2::TEXTURE_2D, Some(&t));
    let _ = gl.tex_image_2d_with_i32_and_i32_and_i32_and_format_and_type_and_opt_u8_array(
        Gl2::TEXTURE_2D,
        0,
        Gl2::RGBA as i32,
        1,
        1,
        0,
        Gl2::RGBA,
        Gl2::UNSIGNED_BYTE,
        Some(&[255, 255, 255, 255]),
    );
    for (p, v) in [
        (Gl2::TEXTURE_MIN_FILTER, Gl2::LINEAR),
        (Gl2::TEXTURE_MAG_FILTER, Gl2::LINEAR),
        (Gl2::TEXTURE_WRAP_S, Gl2::REPEAT),
        (Gl2::TEXTURE_WRAP_T, Gl2::REPEAT),
    ] {
        gl.tex_parameteri(Gl2::TEXTURE_2D, p, v as i32);
    }
    Some(t)
}
