use bevy::{
    asset::RenderAssetUsages,
    image::ImageSampler,
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
};

pub struct KeyboardPlugin;

impl Plugin for KeyboardPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, update_keyboard_texture);
    }
}

/// Shadertoy's keyboard texture is 256 x 5, one float per texel.
pub const KEYBOARD_WIDTH: usize = 256;
pub const KEYBOARD_HEIGHT: usize = 5;

const ROW_STATE: usize = 0;
const ROW_KEY_PRESS: usize = 1;
const ROW_TOGGLE: usize = 2;
const ROW_LAST_PRESS: usize = 3;
const ROW_LAST_RELEASE: usize = 4;

/// The active Shadertoy keyboard texture, updated from Bevy input.
#[derive(Resource, Default, Clone, Debug)]
pub struct KeyboardTexture(pub Handle<Image>);

impl KeyboardTexture {
    /// Creates the keyboard texture: 256 x 5 `R32Float`, nearest filtering, clamped.
    pub fn new_image() -> Image {
        let mut data = vec![0u8; KEYBOARD_WIDTH * KEYBOARD_HEIGHT * 4];
        for key in 0..KEYBOARD_WIDTH {
            set(&mut data, ROW_LAST_PRESS, key, -1e20);
            set(&mut data, ROW_LAST_RELEASE, key, -1e20);
        }

        let mut image = Image::new(
            Extent3d {
                width: KEYBOARD_WIDTH as u32,
                height: KEYBOARD_HEIGHT as u32,
                depth_or_array_layers: 1,
            },
            TextureDimension::D2,
            data,
            TextureFormat::R32Float,
            RenderAssetUsages::default(),
        );
        // R32Float is not filterable without an optional wgpu feature, and Shadertoy
        // uses a non-filtering sampler for the keyboard texture anyway.
        image.sampler = ImageSampler::nearest();
        image
    }
}

fn update_keyboard_texture(
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    keyboard_texture: Option<Res<KeyboardTexture>>,
    mut images: ResMut<Assets<Image>>,
) {
    let Some(texture) = keyboard_texture else {
        return;
    };
    let Some(mut image) = images.get_mut(&texture.0) else {
        return;
    };
    let Some(data) = image.data.as_mut() else {
        return;
    };
    let now = time.elapsed_secs();

    // Row 0 is the current key state, row 1 is the key press edge.
    // Shadertoy clears key presses after each rendered frame.
    for key in 0..KEYBOARD_WIDTH {
        set(data, ROW_STATE, key, 0.0);
        set(data, ROW_KEY_PRESS, key, 0.0);
    }

    for key_code in keys.get_pressed() {
        if let Some(key) = js_key_code(*key_code) {
            set(data, ROW_STATE, key as usize, 1.0);
        }
    }

    for key_code in keys.get_just_pressed() {
        if let Some(key) = js_key_code(*key_code) {
            let key = key as usize;
            set(data, ROW_KEY_PRESS, key, 1.0);
            let toggle = get(data, ROW_TOGGLE, key);
            set(data, ROW_TOGGLE, key, if toggle == 0.0 { 1.0 } else { 0.0 });
            set(data, ROW_LAST_PRESS, key, now);
        }
    }

    for key_code in keys.get_just_released() {
        if let Some(key) = js_key_code(*key_code) {
            set(data, ROW_LAST_RELEASE, key as usize, now);
        }
    }
}

fn set(data: &mut [u8], row: usize, key: usize, value: f32) {
    let offset = (row * KEYBOARD_WIDTH + key) * 4;
    data[offset..offset + 4].copy_from_slice(&value.to_ne_bytes());
}

fn get(data: &[u8], row: usize, key: usize) -> f32 {
    let offset = (row * KEYBOARD_WIDTH + key) * 4;
    f32::from_ne_bytes(data[offset..offset + 4].try_into().unwrap())
}

/// Maps a Bevy physical [`KeyCode`] to the legacy JavaScript `KeyboardEvent.keyCode`
/// value that Shadertoy writes into the keyboard texture.
///
/// Bevy's `KeyCode` corresponds to `KeyboardEvent.code` (physical key), while
/// Shadertoy uses the deprecated `KeyboardEvent.keyCode`. The values below are
/// for a US keyboard layout; printable keys are layout-dependent in browsers.
pub fn js_key_code(key: KeyCode) -> Option<u8> {
    Some(match key {
        KeyCode::Backquote => 192,
        KeyCode::Backslash => 220,
        KeyCode::BracketLeft => 219,
        KeyCode::BracketRight => 221,
        KeyCode::Comma => 188,
        KeyCode::Digit0 => 48,
        KeyCode::Digit1 => 49,
        KeyCode::Digit2 => 50,
        KeyCode::Digit3 => 51,
        KeyCode::Digit4 => 52,
        KeyCode::Digit5 => 53,
        KeyCode::Digit6 => 54,
        KeyCode::Digit7 => 55,
        KeyCode::Digit8 => 56,
        KeyCode::Digit9 => 57,
        KeyCode::Equal => 187,
        KeyCode::IntlBackslash => 226,
        KeyCode::KeyA => 65,
        KeyCode::KeyB => 66,
        KeyCode::KeyC => 67,
        KeyCode::KeyD => 68,
        KeyCode::KeyE => 69,
        KeyCode::KeyF => 70,
        KeyCode::KeyG => 71,
        KeyCode::KeyH => 72,
        KeyCode::KeyI => 73,
        KeyCode::KeyJ => 74,
        KeyCode::KeyK => 75,
        KeyCode::KeyL => 76,
        KeyCode::KeyM => 77,
        KeyCode::KeyN => 78,
        KeyCode::KeyO => 79,
        KeyCode::KeyP => 80,
        KeyCode::KeyQ => 81,
        KeyCode::KeyR => 82,
        KeyCode::KeyS => 83,
        KeyCode::KeyT => 84,
        KeyCode::KeyU => 85,
        KeyCode::KeyV => 86,
        KeyCode::KeyW => 87,
        KeyCode::KeyX => 88,
        KeyCode::KeyY => 89,
        KeyCode::KeyZ => 90,
        KeyCode::Minus => 189,
        KeyCode::Period => 190,
        KeyCode::Quote => 222,
        KeyCode::Semicolon => 186,
        KeyCode::Slash => 191,
        KeyCode::AltLeft | KeyCode::AltRight => 18,
        KeyCode::Backspace => 8,
        KeyCode::CapsLock => 20,
        KeyCode::ContextMenu => 93,
        KeyCode::ControlLeft | KeyCode::ControlRight => 17,
        KeyCode::Enter | KeyCode::NumpadEnter => 13,
        KeyCode::SuperLeft | KeyCode::Meta => 91,
        KeyCode::SuperRight => 92,
        KeyCode::ShiftLeft | KeyCode::ShiftRight => 16,
        KeyCode::Space => 32,
        KeyCode::Tab => 9,
        KeyCode::Delete => 46,
        KeyCode::End => 35,
        KeyCode::Help => 47,
        KeyCode::Home => 36,
        KeyCode::Insert => 45,
        KeyCode::PageDown => 34,
        KeyCode::PageUp => 33,
        KeyCode::ArrowDown => 40,
        KeyCode::ArrowLeft => 37,
        KeyCode::ArrowRight => 39,
        KeyCode::ArrowUp => 38,
        KeyCode::NumLock => 144,
        KeyCode::Numpad0 => 96,
        KeyCode::Numpad1 => 97,
        KeyCode::Numpad2 => 98,
        KeyCode::Numpad3 => 99,
        KeyCode::Numpad4 => 100,
        KeyCode::Numpad5 => 101,
        KeyCode::Numpad6 => 102,
        KeyCode::Numpad7 => 103,
        KeyCode::Numpad8 => 104,
        KeyCode::Numpad9 => 105,
        KeyCode::NumpadAdd => 107,
        KeyCode::NumpadDecimal => 110,
        KeyCode::NumpadDivide => 111,
        KeyCode::NumpadEqual => 187,
        KeyCode::NumpadMultiply => 106,
        KeyCode::NumpadSubtract => 109,
        KeyCode::Escape => 27,
        KeyCode::PrintScreen => 44,
        KeyCode::ScrollLock => 145,
        KeyCode::Pause => 19,
        KeyCode::BrowserBack => 166,
        KeyCode::BrowserFavorites => 171,
        KeyCode::BrowserForward => 167,
        KeyCode::BrowserHome => 172,
        KeyCode::BrowserRefresh => 168,
        KeyCode::BrowserSearch => 170,
        KeyCode::BrowserStop => 169,
        KeyCode::LaunchApp1 => 182,
        KeyCode::LaunchApp2 => 183,
        KeyCode::LaunchMail => 180,
        KeyCode::MediaPlayPause => 179,
        KeyCode::MediaSelect => 181,
        KeyCode::MediaStop => 178,
        KeyCode::MediaTrackNext => 176,
        KeyCode::MediaTrackPrevious => 177,
        KeyCode::AudioVolumeDown => 174,
        KeyCode::AudioVolumeMute => 173,
        KeyCode::AudioVolumeUp => 175,
        KeyCode::F1 => 112,
        KeyCode::F2 => 113,
        KeyCode::F3 => 114,
        KeyCode::F4 => 115,
        KeyCode::F5 => 116,
        KeyCode::F6 => 117,
        KeyCode::F7 => 118,
        KeyCode::F8 => 119,
        KeyCode::F9 => 120,
        KeyCode::F10 => 121,
        KeyCode::F11 => 122,
        KeyCode::F12 => 123,
        KeyCode::F13 => 124,
        KeyCode::F14 => 125,
        KeyCode::F15 => 126,
        KeyCode::F16 => 127,
        KeyCode::F17 => 128,
        KeyCode::F18 => 129,
        KeyCode::F19 => 130,
        KeyCode::F20 => 131,
        KeyCode::F21 => 132,
        KeyCode::F22 => 133,
        KeyCode::F23 => 134,
        KeyCode::F24 => 135,
        _ => return None,
    })
}
