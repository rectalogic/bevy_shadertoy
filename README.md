# shadertoy

Plays downloaded [shadertoy](https://www.shadertoy.com) JSON shaders using Bevy.
Uses [naga](https://docs.rs/naga/latest/naga/) to translate GLSL to WGLS then renders that using Bevy.

naga has some [limitations](https://github.com/pygfx/shadertoy/issues/15) translating GLSL.
