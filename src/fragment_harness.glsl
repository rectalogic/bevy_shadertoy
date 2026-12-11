#version 450

layout(location=0) out vec4 st_FragColor;

layout(set = 0, binding = 1) uniform sampler texture_sampler;

layout(set = 0, binding = 2) uniform ShadertoyUniforms {
    vec3 iResolution;
    float iTime;
    float iTimeDelta;
    float iFrameRate;
    int iFrame;
    float iChannelTime[4];
    vec3 iChannelResolution[4];
    vec4 iMouse;
    vec4 iDate;
    float iSampleRate;
};

layout(set = 0, binding = 3) uniform texture2D iChannel0_tex;
layout(set = 0, binding = 4) uniform texture2D iChannel1_tex;
layout(set = 0, binding = 5) uniform texture2D iChannel2_tex;
layout(set = 0, binding = 6) uniform texture2D iChannel3_tex;

#define iChannel0 sampler2D(iChannel0_tex, texture_sampler)
#define iChannel1 sampler2D(iChannel1_tex, texture_sampler)
#define iChannel2 sampler2D(iChannel2_tex, texture_sampler)
#define iChannel3 sampler2D(iChannel3_tex, texture_sampler)

// ================================================
// USER SHADER SOURCE STARTS HERE
// ================================================

void mainImage(out vec4 fragColor, in vec2 fragCoord)
{
    vec2 uv = fragCoord / iResolution.xy;

    vec3 col = 0.5 + 0.5 * cos(
        iTime + uv.xyx + vec3(0.0, 2.0, 4.0)
    ) + texture(iChannel0, uv).rgb;

    fragColor = vec4(col, 1.0);
}

// ================================================
// SHADERTOY HARNESS ENTRY POINT
// ================================================

void main()
{
    mainImage(st_FragColor, gl_FragCoord.xy);
}
