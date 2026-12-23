struct FullscreenVertexOutput {
    @builtin(position) position: vec4<f32>,
    @location(0) uv: vec2<f32>,
};

@vertex
fn vertex(
    @location(0) position: vec3<f32>,
    @location(2) uv: vec2<f32>,
) -> FullscreenVertexOutput {
    return FullscreenVertexOutput(vec4<f32>(position, 1.0), uv);
}
