struct FullscreenVertexOutput {
    @builtin(position) position: vec4<f32>,
    @location(0) uv: vec2<f32>,
};
struct PortraitSettings {
    viewport: vec4<f32>,
    centers: array<vec4<f32>,5>,
    control: vec4<u32>,
};
@group(0) @binding(0) var scene: texture_2d<f32>;
@group(0) @binding(1) var linear_sampler: sampler;
@group(0) @binding(2) var<uniform> settings: PortraitSettings;
@group(0) @binding(3) var cards: texture_2d<f32>;
fn encode_srgb(value:vec3<f32>) -> vec3<f32> {
    let c=max(value,vec3(0.));
    return select(1.055*pow(c,vec3(1./2.4))-0.055,c*12.92,c<=vec3(0.0031308));
}
fn decode_srgb(value:vec3<f32>) -> vec3<f32> {
    return select(pow((value+0.055)/1.055,vec3(2.4)),value/12.92,value<=vec3(0.04045));
}
@fragment
fn fragment(input:FullscreenVertexOutput) -> @location(0) vec4<f32> {
    let backdrop=textureLoad(scene,vec2<i32>(input.position.xy),0);
    let point=(input.position.xy-settings.viewport.xy)/settings.viewport.zw*vec2(800.,600.);
    for (var i=0u; i<settings.control.x; i+=1u) {
        let local=(point-settings.centers[i].xy+vec2(20.))/40.;
        if all(local>=vec2(0.)) && all(local<vec2(1.)) {
            let pixel=clamp(local*120.,vec2(0.5),vec2(119.5));
            let uv=vec2((f32(i)*120.+pixel.x)/600.,pixel.y/120.);
            // cards is Rgba8Unorm: RGB stays encoded; alpha is the source76.
            let card=textureSampleLevel(cards,linear_sampler,uv,0.);
            if card.a==0. { return backdrop; }
            let color=card.rgb*card.a+encode_srgb(backdrop.rgb)*(1.-card.a);
            return vec4(decode_srgb(color),backdrop.a);
        }
    }
    return backdrop;
}
