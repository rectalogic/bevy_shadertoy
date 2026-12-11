use bevy::prelude::*;
use shadertoy::AppPlugin;

fn main() {
    println!("{}", translate()); //XXX
    return;
    App::new().add_plugins((DefaultPlugins, AppPlugin)).run();
}

fn translate() -> String {
    let glsl_source = "
        #version 450

        layout(location=0) out vec4 st_FragColor;

        layout(binding=100) uniform vec3 iResolution;

        layout(binding=101) uniform float iTime;
        layout(binding=102) uniform float iTimeDelta;
        layout(binding=103) uniform int   iFrame;
        layout(binding=104) uniform float iFrameRate;

        layout(binding=105) uniform vec4 iMouse;
        layout(binding=106) uniform vec4 iDate;

        layout(binding=107) uniform float iSampleRate;

        layout(binding=108) uniform vec4 iChannelTime;
        layout(binding=109) uniform vec4 iChannelResolution[4]; // XXX need to pad vec3 to a vec4

        layout(binding=110) uniform sampler iChannel_samp;
        layout(binding=111) uniform texture2D iChannel0_tex;
        layout(binding=112) uniform texture2D iChannel1_tex;
        layout(binding=113) uniform texture2D iChannel2_tex;
        layout(binding=114) uniform texture2D iChannel3_tex;


        #define iChannel0 sampler2D(iChannel0_tex, iChannel_samp)
        #define iChannel1 sampler2D(iChannel1_tex, iChannel_samp)
        #define iChannel2 sampler2D(iChannel2_tex, iChannel_samp)
        #define iChannel3 sampler2D(iChannel3_tex, iChannel_samp)

        // ================================================
        // USER SHADER SOURCE STARTS HERE
        // ================================================

        void mainImage(out vec4 fragColor, in vec2 fragCoord)
        {
            vec2 uv = fragCoord / iResolution.xy;

            vec3 col = 0.5 + 0.5 * cos(
                iTime + uv.xyx + vec3(0.0, 2.0, 4.0)
            );

            fragColor = vec4(col, 1.0);
        }

        // ================================================
        // SHADERTOY HARNESS ENTRY POINT
        // ================================================

        void main()
        {
            mainImage(st_FragColor, gl_FragCoord.xy);
        }
    ";
    use naga::front::glsl;
    let mut frontend = glsl::Frontend::default();
    let options = glsl::Options::from(naga::ShaderStage::Fragment);
    let module = frontend.parse(&options, glsl_source).unwrap();

    // Validate the module.
    // Validation can be made less restrictive by changing the ValidationFlags.
    let module_info: naga::valid::ModuleInfo = naga::valid::Validator::new(
        naga::valid::ValidationFlags::all(),
        naga::valid::Capabilities::all(),
    )
    .subgroup_stages(naga::valid::ShaderStages::all())
    .subgroup_operations(naga::valid::SubgroupOperationSet::all())
    .validate(&module)
    .unwrap();

    // Translate the module.
    use naga::back::wgsl;
    let mut wgsl_source = String::new();
    wgsl::Writer::new(&mut wgsl_source, wgsl::WriterFlags::empty())
        .write(&module, &module_info)
        .unwrap();

    wgsl_source
}
