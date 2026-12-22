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
layout(set = MATERIAL_BIND_GROUP, binding = 3) uniform sampler channel0_tex_sampler;
layout(set = MATERIAL_BIND_GROUP, binding = 4) uniform texture2D iChannel1_tex;
layout(set = MATERIAL_BIND_GROUP, binding = 5) uniform sampler channel1_tex_sampler;
layout(set = MATERIAL_BIND_GROUP, binding = 6) uniform texture2D iChannel2_tex;
layout(set = MATERIAL_BIND_GROUP, binding = 7) uniform sampler channel2_tex_sampler;
layout(set = MATERIAL_BIND_GROUP, binding = 8) uniform texture2D iChannel3_tex;
layout(set = MATERIAL_BIND_GROUP, binding = 9) uniform sampler channel3_tex_sampler;

layout(set = MATERIAL_BIND_GROUP, binding = 10) uniform textureCube iChannel0_cube;
layout(set = MATERIAL_BIND_GROUP, binding = 11) uniform sampler channel0_cube_sampler;
layout(set = MATERIAL_BIND_GROUP, binding = 12) uniform textureCube iChannel1_cube;
layout(set = MATERIAL_BIND_GROUP, binding = 13) uniform sampler channel1_cube_sampler;
layout(set = MATERIAL_BIND_GROUP, binding = 14) uniform textureCube iChannel2_cube;
layout(set = MATERIAL_BIND_GROUP, binding = 15) uniform sampler channel2_cube_sampler;
layout(set = MATERIAL_BIND_GROUP, binding = 16) uniform textureCube iChannel3_cube;
layout(set = MATERIAL_BIND_GROUP, binding = 17) uniform sampler channel3_cube_sampler;

//{SHADERTOY_COMMON_GLSL}

//{SHADERTOY_IMAGE_GLSL}

void main()
{
#ifdef SHADERTOY_BUFFER
    mainImage(st_FragColor, gl_FragCoord.xy);
#else
    mainImage(st_FragColor, vec2(gl_FragCoord.x, iResolution.y - gl_FragCoord.y));
#endif
}
