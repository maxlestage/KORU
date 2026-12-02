//! A small WebGL 2 renderer, in Rust: the meshes of koru-view with the toon shading of the
//! game (the same formulas as the Unity shader and the previews), fog, no textures.

use js_sys::{Float32Array, Uint32Array};
use koru_view::mesh::{Mesh, V3, cross, dot, normalize, rotate, sub};
use koru_view::model::Environment;
use wasm_bindgen::JsCast;
use web_sys::{
    HtmlCanvasElement, WebGl2RenderingContext as Gl2, WebGlProgram, WebGlShader,
    WebGlUniformLocation, WebGlVertexArrayObject,
};

const VERTEX: &str = r#"#version 300 es
in vec3 a_pos;
in vec3 a_normal;
in vec4 a_color;
uniform mat4 u_model;
uniform mat4 u_vp;
out vec3 v_normal;
out vec3 v_world;
out vec4 v_color;
void main() {
    vec4 w = u_model * vec4(a_pos, 1.0);
    v_world = w.xyz;
    v_normal = mat3(u_model) * a_normal;
    v_color = a_color;
    gl_Position = u_vp * w;
}
"#;

const FRAGMENT: &str = r#"#version 300 es
precision highp float;
in vec3 v_normal;
in vec3 v_world;
in vec4 v_color;
uniform vec3 u_sun_dir;
uniform vec3 u_sun;
uniform vec3 u_ambient;
uniform vec3 u_fog;
uniform vec2 u_fog_range;
uniform vec3 u_eye;
out vec4 o;
void main() {
    vec3 n = normalize(v_normal);
    vec3 v = normalize(u_eye - v_world);
    if (dot(n, v) < 0.0) n = -n;
    vec3 c = v_color.rgb;
    float ndl = dot(n, -u_sun_dir);
    float band = smoothstep(-0.05, 0.05, ndl) * 0.55 + smoothstep(0.45, 0.55, ndl) * 0.3;
    float rim = pow(1.0 - max(dot(n, v), 0.0), 3.0) * 0.35;
    vec3 lit = c * (u_ambient * 0.75 + u_sun * band) + u_sun * rim * 0.6;
    vec3 rgb = mix(c, lit, v_color.a);
    float f = clamp((distance(u_eye, v_world) - u_fog_range.x) / (u_fog_range.y - u_fog_range.x), 0.0, 1.0);
    o = vec4(mix(rgb, u_fog, f), 1.0);
}
"#;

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
}

pub struct Renderer {
    pub gl: Gl2,
    program: WebGlProgram,
    u_model: Option<WebGlUniformLocation>,
    u_vp: Option<WebGlUniformLocation>,
    u_sun_dir: Option<WebGlUniformLocation>,
    u_sun: Option<WebGlUniformLocation>,
    u_ambient: Option<WebGlUniformLocation>,
    u_fog: Option<WebGlUniformLocation>,
    u_fog_range: Option<WebGlUniformLocation>,
    u_eye: Option<WebGlUniformLocation>,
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
        gl.link_program(&program);
        if gl
            .get_program_parameter(&program, Gl2::LINK_STATUS)
            .as_bool()
            != Some(true)
        {
            return None;
        }
        let u = |name: &str| gl.get_uniform_location(&program, name);
        Some(Renderer {
            u_model: u("u_model"),
            u_vp: u("u_vp"),
            u_sun_dir: u("u_sun_dir"),
            u_sun: u("u_sun"),
            u_ambient: u("u_ambient"),
            u_fog: u("u_fog"),
            u_fog_range: u("u_fog_range"),
            u_eye: u("u_eye"),
            program,
            gl,
        })
    }

    /// Sends a mesh to the graphics card.
    pub fn upload(&self, mesh: &Mesh) -> Option<GpuMesh> {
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
        gl.uniform_matrix4fv_with_f32_array(self.u_vp.as_ref(), false, vp);
        gl.uniform3fv_with_f32_array(self.u_sun_dir.as_ref(), &env.sun_direction);
        gl.uniform3fv_with_f32_array(self.u_sun.as_ref(), &env.sun[..3]);
        gl.uniform3fv_with_f32_array(self.u_ambient.as_ref(), &env.ambient[..3]);
        gl.uniform3fv_with_f32_array(self.u_fog.as_ref(), &env.fog[..3]);
        gl.uniform2f(self.u_fog_range.as_ref(), env.fog_start, env.fog_end);
        gl.uniform3fv_with_f32_array(self.u_eye.as_ref(), &eye);
    }

    pub fn draw(&self, mesh: &GpuMesh, model: &Mat4) {
        let gl = &self.gl;
        gl.uniform_matrix4fv_with_f32_array(self.u_model.as_ref(), false, model);
        gl.bind_vertex_array(Some(&mesh.vao));
        gl.draw_elements_with_i32(Gl2::TRIANGLES, mesh.count, Gl2::UNSIGNED_INT, 0);
    }
}
