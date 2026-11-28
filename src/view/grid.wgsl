// The dot grid behind the circuit board.
//
// Every fragment finds the closest grid point in world space and draws a dot of a
// fixed size in pixels, so the dots look the same at every zoom level.
// Grid points closer than a few pixels fade out, every `major_every`-th point is
// drawn bigger and stays visible longer.

struct GridMaterial {
    minor_color: vec4<f32>,
    major_color: vec4<f32>,
    spacing: f32,
    major_every: f32,
    // dot radii in pixels
    minor_radius: f32,
    major_radius: f32,
}

// 2 is `MATERIAL_2D_BIND_GROUP_INDEX`, plain wgsl shaders are not preprocessed
@group(2) @binding(0) var<uniform> material: GridMaterial;

// only the world position of the mesh2d vertex output (location 0) is needed
struct FragmentInput {
    @location(0) world_position: vec4<f32>,
}

// alpha of a dot of `radius` pixels at `point`, faded out when the grid points
// are less than 12 pixels apart
fn dot(point: vec2<f32>, spacing: f32, radius: f32, world_per_pixel: f32) -> f32 {
    let gap = spacing / world_per_pixel;
    let fade = smoothstep(6.0, 12.0, gap);
    let offset = point - round(point / spacing) * spacing;
    let distance = length(offset) / world_per_pixel;
    return (1.0 - smoothstep(radius - 0.5, radius + 0.5, distance)) * fade;
}

@fragment
fn fragment(in: FragmentInput) -> @location(0) vec4<f32> {
    let point = in.world_position.xy;
    let world_per_pixel = max(length(dpdx(point)), 1e-6);

    let minor = dot(point, material.spacing, material.minor_radius, world_per_pixel);
    let major = dot(
        point,
        material.spacing * material.major_every,
        material.major_radius,
        world_per_pixel,
    );

    let minor_color = vec4(material.minor_color.rgb, material.minor_color.a * minor);
    let major_color = vec4(material.major_color.rgb, material.major_color.a * major);
    return select(minor_color, major_color, major_color.a >= minor_color.a);
}
