#version 450

layout(location=0) out vec4 st_FragColor;

layout(set = 2, binding = 1) uniform sampler texture_sampler;

layout(set = 2, binding = 2) uniform ShadertoyUniforms {
    vec3 iResolution;
    float iTime;
    float iTimeDelta;
    float iFrameRate;
    int iFrame;
    vec4 iChannelTime;
    vec3 iChannelResolution[4];
    vec4 iMouse;
    vec4 iDate;
    float iSampleRate;
};

layout(set = 2, binding = 3) uniform texture2D iChannel0_tex;
layout(set = 2, binding = 4) uniform texture2D iChannel1_tex;
layout(set = 2, binding = 5) uniform texture2D iChannel2_tex;
layout(set = 2, binding = 6) uniform texture2D iChannel3_tex;

#define iChannel0 sampler2D(iChannel0_tex, texture_sampler)
#define iChannel1 sampler2D(iChannel1_tex, texture_sampler)
#define iChannel2 sampler2D(iChannel2_tex, texture_sampler)
#define iChannel3 sampler2D(iChannel3_tex, texture_sampler)

{SHADERTOY_GLSL}

void main()
{
    mainImage(st_FragColor, vec2(gl_FragCoord.x, iResolution.y - gl_FragCoord.y));
}
