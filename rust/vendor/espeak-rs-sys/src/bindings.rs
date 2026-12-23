// Minimal pre-generated bindings for the espeak-ng functions used by `espeak-rs`.
// (Avoids running bindgen/libclang at build time.)

use std::ffi::{c_char, c_int, c_void};

pub const espeak_AUDIO_OUTPUT_AUDIO_OUTPUT_RETRIEVAL: u32 = 1;
pub const espeakCHARS_UTF8: u32 = 1;
pub const espeakINITIALIZE_DONT_EXIT: u32 = 0x8000;
pub const espeakINITIALIZE_PHONEME_IPA: u32 = 0x0002;
pub const espeak_ERROR_EE_OK: u32 = 0;

extern "C" {
    pub fn espeak_Initialize(
        output: u32,
        buflength: c_int,
        path: *const c_char,
        options: c_int,
    ) -> c_int;
    pub fn espeak_SetVoiceByName(name: *const c_char) -> u32;
    pub fn espeak_TextToPhonemes(
        textptr: *mut *const c_void,
        textmode: c_int,
        phonememode: c_int,
    ) -> *const c_char;
}
