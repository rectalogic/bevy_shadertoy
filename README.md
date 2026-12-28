# shadertoy

Plays downloaded [shadertoy](https://www.shadertoy.com) JSON shaders using Bevy.
Uses [naga](https://docs.rs/naga/latest/naga/) to translate GLSL to WGLS then renders that using Bevy.

e.g. `cargo run shaders/shader_sclfDn.json`

Can also download shadertoy JSON and use absolute path to the JSON file.

(download using the unofficial shadertoy plugin ([firefox](https://addons.mozilla.org/en-US/firefox/addon/shadertoy-unofficial-plugin/) and [chromium](https://chromewebstore.google.com/detail/shadertoy-unofficial-plug/ohicbclhdmkhoabobgppffepcopomhgl?hl=en)), and pressing the export button. Alternatively, you can create or fork a shadertoy then go to your profile where you'll be able to export it as a json file.)

naga has some [limitations](https://github.com/pygfx/shadertoy/issues/15) translating GLSL.
