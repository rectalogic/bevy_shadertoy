#version 450

layout(location=0) out vec4 st_FragColor;

struct Gamepad {
    vec4 stick[2];
    vec4 buttons;
    vec2 bumper;
    vec2 trigger;
    vec4 dpad;
    vec2 controls;
    float home;
    float connected;
};

layout(set = MATERIAL_BIND_GROUP, binding = 1) uniform ShadertoyUniforms {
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
    Gamepad iGamepad;
};

layout(set = MATERIAL_BIND_GROUP, binding = 2) uniform texture2D iChannel0_tex;
layout(set = MATERIAL_BIND_GROUP, binding = 3) uniform sampler channel0_sampler;
layout(set = MATERIAL_BIND_GROUP, binding = 4) uniform texture2D iChannel1_tex;
layout(set = MATERIAL_BIND_GROUP, binding = 5) uniform sampler channel1_sampler;
layout(set = MATERIAL_BIND_GROUP, binding = 6) uniform texture2D iChannel2_tex;
layout(set = MATERIAL_BIND_GROUP, binding = 7) uniform sampler channel2_sampler;
layout(set = MATERIAL_BIND_GROUP, binding = 8) uniform texture2D iChannel3_tex;
layout(set = MATERIAL_BIND_GROUP, binding = 9) uniform sampler channel3_sampler;

#define iChannel0 sampler2D(iChannel0_tex, channel0_sampler)
#define iChannel1 sampler2D(iChannel1_tex, channel1_sampler)
#define iChannel2 sampler2D(iChannel2_tex, channel2_sampler)
#define iChannel3 sampler2D(iChannel3_tex, channel3_sampler)

//{SHADERTOY_COMMON_GLSL}

//{SHADERTOY_IMAGE_GLSL}

void main()
{
    mainImage(st_FragColor, vec2(gl_FragCoord.x, iResolution.y - gl_FragCoord.y));
}
