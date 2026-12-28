// Uma parte do corpo com a skin 3D: `SkinVertex` e `SkinInstance` em gpu_skins.rs.
struct SkinIn {
    @location(0) pos: vec3<f32>,
    @location(1) uv: vec2<f32>,
    @location(2) side: u32,
    @location(3) row_x: vec4<f32>,
    @location(4) row_y: vec4<f32>,
    @location(5) row_z: vec4<f32>,
    @location(6) color: vec4<f32>,
    @location(7) origin_extra: vec4<f32>,
    @location(8) light_low: vec4<f32>,
    @location(9) light_high_lamp: vec4<f32>,
    @location(10) lamp_blue: f32,
};

@vertex
fn vs_skin(v: SkinIn) -> VertexOut {
    var lights = array<f32, 6>(
        v.light_low.x, v.light_low.y, v.light_low.z, v.light_low.w,
        v.light_high_lamp.x, v.light_high_lamp.y,
    );
    let at = vec4<f32>(v.pos, 1.0);
    let lamp = vec3<f32>(v.light_high_lamp.zw, v.lamp_blue);
    let lit = min(v.color.rgb * lights[v.side], vec3<f32>(1.0)) * lamp;
    return placed(
        vec3<f32>(dot(v.row_x, at), dot(v.row_y, at), dot(v.row_z, at)),
        (v.origin_extra.xy + v.uv) / SHEET_SIZE,
        vec4<f32>(lit, v.color.a),
        v.origin_extra.zw,
    );
}
