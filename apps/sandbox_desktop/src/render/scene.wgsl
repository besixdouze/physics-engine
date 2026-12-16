// The scene pass. Positions are relative to the eye (camera.rs). The colours are worked out
// in the values the screen gets, because the target is not an sRGB texture: egui asks for that.

struct Globals {
    clip_from_eye: mat4x4<f32>,
};
@group(0) @binding(0) var<uniform> globals: Globals;

struct FromBuffers {
    @location(0) position: vec3<f32>,
    @location(1) normal: vec3<f32>,
    // The instance: three axes at right angles, the origin, the colour.
    @location(2) x: vec3<f32>,
    @location(3) y: vec3<f32>,
    @location(4) z: vec3<f32>,
    @location(5) origin: vec3<f32>,
    @location(6) colour: vec4<f32>,
};

struct ToFragment {
    @builtin(position) clip: vec4<f32>,
    @location(0) normal: vec3<f32>,
    @location(1) colour: vec4<f32>,
    @location(2) local: vec3<f32>,
};

fn placed(in: FromBuffers) -> vec4<f32> {
    let p = in.x * in.position.x + in.y * in.position.y + in.z * in.position.z + in.origin;
    return globals.clip_from_eye * vec4<f32>(p, 1.0);
}

@vertex
fn solid_vertex(in: FromBuffers) -> ToFragment {
    var out: ToFragment;
    out.clip = placed(in);
    // The axes are at right angles, so the inverse transpose divides each by its squared
    // length.
    out.normal = in.x * (in.normal.x / dot(in.x, in.x))
        + in.y * (in.normal.y / dot(in.y, in.y))
        + in.z * (in.normal.z / dot(in.z, in.z));
    out.colour = in.colour;
    out.local = in.position;
    return out;
}

@fragment
fn solid_fragment(in: ToFragment) -> @location(0) vec4<f32> {
    let n = normalize(in.normal);
    let light = normalize(vec3<f32>(0.4, 0.9, 0.5));
    let sky = 0.42 + 0.14 * n.y;
    let sun = 0.5 * max(dot(n, light), 0.0);
    // Every other eighth of a shape is a little darker, so that one sees a ball turn.
    let eighth = in.local.x * in.local.y * in.local.z;
    let shade = select(0.86, 1.0, eighth >= 0.0);
    return vec4<f32>(in.colour.rgb * (sky + sun) * shade, in.colour.a);
}

struct LineToFragment {
    @builtin(position) clip: vec4<f32>,
    @location(0) colour: vec4<f32>,
};

@vertex
fn line_vertex(in: FromBuffers) -> LineToFragment {
    var out: LineToFragment;
    out.clip = placed(in);
    out.colour = in.colour;
    return out;
}

@fragment
fn line_fragment(in: LineToFragment) -> @location(0) vec4<f32> {
    return in.colour;
}
