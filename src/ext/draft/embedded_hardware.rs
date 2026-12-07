use crate::{
    color::clap_color,
    cstr,
    events::{clap_event_header, clap_input_events, clap_output_events},
    host::clap_host,
    id::clap_id,
    plugin::clap_plugin,
    string_sizes::CLAP_NAME_SIZE,
};

use core::ffi::{c_char, c_void, CStr};
use core::fmt::Debug;

pub const CLAP_EXT_EMBEDDED_HARDWARE: &CStr = cstr!("clap.embedded-hardware/2");

pub const CLAP_PLUGIN_FEATURE_EMBEDDED_HARDWARE: &CStr = cstr!("embedded-hardware");

pub const CLAP_EMBEDDED_HARDWARE_DISPLAY_API_PIXELS: &CStr = cstr!("pixels/2");

pub const CLAP_EMBEDDED_HARDWARE_PROPERTY_HOUSING_COLOR: &CStr = cstr!("housing_color");

pub const CLAP_EMBEDDED_HARDWARE_NO_ROLE: u32 = u32::MAX;

pub const CLAP_EMBEDDED_HARDWARE_DEVICE_HOST: clap_embedded_hardware_device_flags = 1 << 0;
pub const CLAP_EMBEDDED_HARDWARE_DEVICE_REMOVABLE: clap_embedded_hardware_device_flags = 1 << 1;

pub type clap_embedded_hardware_device_flags = u32;

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct clap_embedded_hardware_device_info {
    pub id: clap_id,
    pub flags: clap_embedded_hardware_device_flags,
    pub product: [c_char; CLAP_NAME_SIZE],
    pub vendor: [c_char; CLAP_NAME_SIZE],
    pub model_id: [c_char; CLAP_NAME_SIZE],
    pub chip: [c_char; CLAP_NAME_SIZE],
    pub serial: [c_char; CLAP_NAME_SIZE],
    pub hardware_revision: [c_char; CLAP_NAME_SIZE],
    pub firmware_version: [c_char; CLAP_NAME_SIZE],
    pub reserved: [u32; 4],
}

pub const CLAP_EMBEDDED_HARDWARE_PANEL_REMOVABLE: clap_embedded_hardware_panel_flags = 1 << 0;
pub const CLAP_EMBEDDED_HARDWARE_PANEL_NO_GEOMETRY: clap_embedded_hardware_panel_flags = 1 << 1;

pub type clap_embedded_hardware_panel_flags = u32;

pub const CLAP_EMBEDDED_HARDWARE_FACE_FRONT: clap_embedded_hardware_face = 0;
pub const CLAP_EMBEDDED_HARDWARE_FACE_BACK: clap_embedded_hardware_face = 1;
pub const CLAP_EMBEDDED_HARDWARE_FACE_TOP: clap_embedded_hardware_face = 2;
pub const CLAP_EMBEDDED_HARDWARE_FACE_BOTTOM: clap_embedded_hardware_face = 3;
pub const CLAP_EMBEDDED_HARDWARE_FACE_LEFT: clap_embedded_hardware_face = 4;
pub const CLAP_EMBEDDED_HARDWARE_FACE_RIGHT: clap_embedded_hardware_face = 5;
pub const CLAP_EMBEDDED_HARDWARE_FACE_DETACHED: clap_embedded_hardware_face = 6;

pub type clap_embedded_hardware_face = u32;

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct clap_embedded_hardware_panel_info {
    pub id: clap_id,
    pub device_id: clap_id,
    pub flags: clap_embedded_hardware_panel_flags,
    pub face: clap_embedded_hardware_face,
    pub name: [c_char; CLAP_NAME_SIZE],
    pub width_mm: f64,
    pub height_mm: f64,
    pub x_mm: f64,
    pub y_mm: f64,
    pub reserved: [u32; 4],
}

pub const CLAP_EMBEDDED_HARDWARE_KIND_BUTTON: clap_embedded_hardware_element_kind = 0;
pub const CLAP_EMBEDDED_HARDWARE_KIND_SWITCH: clap_embedded_hardware_element_kind = 1;
pub const CLAP_EMBEDDED_HARDWARE_KIND_POT: clap_embedded_hardware_element_kind = 2;
pub const CLAP_EMBEDDED_HARDWARE_KIND_FADER: clap_embedded_hardware_element_kind = 3;
pub const CLAP_EMBEDDED_HARDWARE_KIND_ENCODER: clap_embedded_hardware_element_kind = 4;
pub const CLAP_EMBEDDED_HARDWARE_KIND_TOUCH_STRIP: clap_embedded_hardware_element_kind = 5;
pub const CLAP_EMBEDDED_HARDWARE_KIND_PEDAL: clap_embedded_hardware_element_kind = 6;
pub const CLAP_EMBEDDED_HARDWARE_KIND_STICK: clap_embedded_hardware_element_kind = 7;
pub const CLAP_EMBEDDED_HARDWARE_KIND_TOUCH_SURFACE: clap_embedded_hardware_element_kind = 8;
pub const CLAP_EMBEDDED_HARDWARE_KIND_MOTION: clap_embedded_hardware_element_kind = 9;
pub const CLAP_EMBEDDED_HARDWARE_KIND_LED: clap_embedded_hardware_element_kind = 64;
pub const CLAP_EMBEDDED_HARDWARE_KIND_LED_RING: clap_embedded_hardware_element_kind = 65;
pub const CLAP_EMBEDDED_HARDWARE_KIND_LED_STRIP: clap_embedded_hardware_element_kind = 66;
pub const CLAP_EMBEDDED_HARDWARE_KIND_DISPLAY: clap_embedded_hardware_element_kind = 67;
pub const CLAP_EMBEDDED_HARDWARE_KIND_RUMBLE: clap_embedded_hardware_element_kind = 68;

pub type clap_embedded_hardware_element_kind = u32;

pub const CLAP_EMBEDDED_HARDWARE_SHAPE_RECT: clap_embedded_hardware_shape = 0;
pub const CLAP_EMBEDDED_HARDWARE_SHAPE_ROUND: clap_embedded_hardware_shape = 1;

pub type clap_embedded_hardware_shape = u32;

pub const CLAP_EMBEDDED_HARDWARE_FLAG_MOMENTARY: clap_embedded_hardware_element_flags = 1 << 0;
pub const CLAP_EMBEDDED_HARDWARE_FLAG_LATCHING: clap_embedded_hardware_element_flags = 1 << 1;
pub const CLAP_EMBEDDED_HARDWARE_FLAG_VELOCITY: clap_embedded_hardware_element_flags = 1 << 2;
pub const CLAP_EMBEDDED_HARDWARE_FLAG_PRESSURE: clap_embedded_hardware_element_flags = 1 << 3;
pub const CLAP_EMBEDDED_HARDWARE_FLAG_TOUCH_SENSE: clap_embedded_hardware_element_flags = 1 << 4;
pub const CLAP_EMBEDDED_HARDWARE_FLAG_MOTORIZED: clap_embedded_hardware_element_flags = 1 << 5;
pub const CLAP_EMBEDDED_HARDWARE_FLAG_DETENTED: clap_embedded_hardware_element_flags = 1 << 6;
pub const CLAP_EMBEDDED_HARDWARE_FLAG_CENTER_NOTCH: clap_embedded_hardware_element_flags = 1 << 7;
pub const CLAP_EMBEDDED_HARDWARE_FLAG_ANALOG: clap_embedded_hardware_element_flags = 1 << 8;
pub const CLAP_EMBEDDED_HARDWARE_FLAG_HOST_SHARED: clap_embedded_hardware_element_flags = 1 << 9;
pub const CLAP_EMBEDDED_HARDWARE_FLAG_NO_GEOMETRY: clap_embedded_hardware_element_flags = 1 << 10;
pub const CLAP_EMBEDDED_HARDWARE_FLAG_PUSHABLE: clap_embedded_hardware_element_flags = 1 << 11;

pub type clap_embedded_hardware_element_flags = u32;

pub const CLAP_EMBEDDED_HARDWARE_LABEL_UNKNOWN: clap_embedded_hardware_label_position = 0;
pub const CLAP_EMBEDDED_HARDWARE_LABEL_ON: clap_embedded_hardware_label_position = 1;
pub const CLAP_EMBEDDED_HARDWARE_LABEL_BELOW: clap_embedded_hardware_label_position = 2;
pub const CLAP_EMBEDDED_HARDWARE_LABEL_ABOVE: clap_embedded_hardware_label_position = 3;
pub const CLAP_EMBEDDED_HARDWARE_LABEL_LEFT: clap_embedded_hardware_label_position = 4;
pub const CLAP_EMBEDDED_HARDWARE_LABEL_RIGHT: clap_embedded_hardware_label_position = 5;

pub type clap_embedded_hardware_label_position = u32;

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct clap_embedded_hardware_element_info {
    pub id: clap_id,
    pub panel_id: clap_id,
    pub parent_id: clap_id,
    pub kind: clap_embedded_hardware_element_kind,
    pub role: u32,
    pub flags: clap_embedded_hardware_element_flags,
    pub x_mm: f64,
    pub y_mm: f64,
    pub width_mm: f64,
    pub height_mm: f64,
    pub rotation_deg: f64,
    pub shape: clap_embedded_hardware_shape,
    pub label_position: clap_embedded_hardware_label_position,
    pub label: [c_char; CLAP_NAME_SIZE],
    pub alt_label: [c_char; CLAP_NAME_SIZE],
    pub label_color: clap_color,
    pub cap_color: clap_color,
    pub reserved: [u32; 4],
}

pub const CLAP_EMBEDDED_HARDWARE_DETAIL_SWITCH: clap_embedded_hardware_detail_type = 0;
pub const CLAP_EMBEDDED_HARDWARE_DETAIL_CONTINUOUS: clap_embedded_hardware_detail_type = 1;
pub const CLAP_EMBEDDED_HARDWARE_DETAIL_ENCODER: clap_embedded_hardware_detail_type = 2;
pub const CLAP_EMBEDDED_HARDWARE_DETAIL_AXES: clap_embedded_hardware_detail_type = 3;
pub const CLAP_EMBEDDED_HARDWARE_DETAIL_TOUCH_SURFACE: clap_embedded_hardware_detail_type = 4;
pub const CLAP_EMBEDDED_HARDWARE_DETAIL_LIGHT: clap_embedded_hardware_detail_type = 5;
pub const CLAP_EMBEDDED_HARDWARE_DETAIL_DISPLAY: clap_embedded_hardware_detail_type = 6;
pub const CLAP_EMBEDDED_HARDWARE_DETAIL_RUMBLE: clap_embedded_hardware_detail_type = 7;

pub type clap_embedded_hardware_detail_type = u32;

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct clap_embedded_hardware_detail_header {
    pub size: u32,
    pub type_: clap_embedded_hardware_detail_type,
}

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct clap_embedded_hardware_detail_switch {
    pub header: clap_embedded_hardware_detail_header,
    pub position_count: u32,
    pub reserved: [u32; 4],
}

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct clap_embedded_hardware_detail_continuous {
    pub header: clap_embedded_hardware_detail_header,
    pub resolution: u32,
    pub detent_count: u32,
    pub reserved: [u32; 4],
}

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct clap_embedded_hardware_detail_encoder {
    pub header: clap_embedded_hardware_detail_header,
    pub steps_per_revolution: u32,
    pub reserved: [u32; 4],
}

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct clap_embedded_hardware_detail_axes {
    pub header: clap_embedded_hardware_detail_header,
    pub axis_count: u32,
    pub reserved: [u32; 4],
}

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct clap_embedded_hardware_detail_touch_surface {
    pub header: clap_embedded_hardware_detail_header,
    pub max_touch_points: u32,
    pub reserved: [u32; 4],
}

pub const CLAP_EMBEDDED_HARDWARE_COLOR_MONO: clap_embedded_hardware_color_model = 0;
pub const CLAP_EMBEDDED_HARDWARE_COLOR_BICOLOR: clap_embedded_hardware_color_model = 1;
pub const CLAP_EMBEDDED_HARDWARE_COLOR_RGB: clap_embedded_hardware_color_model = 2;

pub type clap_embedded_hardware_color_model = u32;

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct clap_embedded_hardware_detail_light {
    pub header: clap_embedded_hardware_detail_header,
    pub color_model: clap_embedded_hardware_color_model,
    pub native_color: clap_color,
    pub brightness_steps: u32,
    pub pixel_count: u32,
    pub arc_start_deg: f64,
    pub arc_sweep_deg: f64,
    pub reserved: [u32; 4],
}

pub const CLAP_EMBEDDED_HARDWARE_DISPLAY_TEXT: clap_embedded_hardware_display_kind = 1;
pub const CLAP_EMBEDDED_HARDWARE_DISPLAY_GRAPHIC: clap_embedded_hardware_display_kind = 2;

pub type clap_embedded_hardware_display_kind = u32;

pub const CLAP_EMBEDDED_HARDWARE_DISPLAY_COLOR_FORMAT_NONE:
    clap_embedded_hardware_display_color_format = 0;
pub const CLAP_EMBEDDED_HARDWARE_DISPLAY_COLOR_FORMAT_MONO1:
    clap_embedded_hardware_display_color_format = 1;
pub const CLAP_EMBEDDED_HARDWARE_DISPLAY_COLOR_FORMAT_GRAY8:
    clap_embedded_hardware_display_color_format = 2;
pub const CLAP_EMBEDDED_HARDWARE_DISPLAY_COLOR_FORMAT_RGB565:
    clap_embedded_hardware_display_color_format = 3;
pub const CLAP_EMBEDDED_HARDWARE_DISPLAY_COLOR_FORMAT_XRGB8888:
    clap_embedded_hardware_display_color_format = 4;

pub type clap_embedded_hardware_display_color_format = u32;

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct clap_embedded_hardware_detail_display {
    pub header: clap_embedded_hardware_detail_header,
    pub display_kind: clap_embedded_hardware_display_kind,
    pub width: u32,
    pub height: u32,
    pub color_format: clap_embedded_hardware_display_color_format,
    pub native_color: clap_color,
    pub reserved: [u32; 5],
}

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct clap_embedded_hardware_detail_rumble {
    pub header: clap_embedded_hardware_detail_header,
    pub intensity_steps: u32,
    pub reserved: [u32; 4],
}

pub const CLAP_EMBEDDED_HARDWARE_INPUT_DPAD_UP: clap_embedded_hardware_input_role = 0;
pub const CLAP_EMBEDDED_HARDWARE_INPUT_DPAD_DOWN: clap_embedded_hardware_input_role = 1;
pub const CLAP_EMBEDDED_HARDWARE_INPUT_DPAD_LEFT: clap_embedded_hardware_input_role = 2;
pub const CLAP_EMBEDDED_HARDWARE_INPUT_DPAD_RIGHT: clap_embedded_hardware_input_role = 3;
pub const CLAP_EMBEDDED_HARDWARE_INPUT_FACE_SOUTH: clap_embedded_hardware_input_role = 16;
pub const CLAP_EMBEDDED_HARDWARE_INPUT_FACE_EAST: clap_embedded_hardware_input_role = 17;
pub const CLAP_EMBEDDED_HARDWARE_INPUT_FACE_WEST: clap_embedded_hardware_input_role = 18;
pub const CLAP_EMBEDDED_HARDWARE_INPUT_FACE_NORTH: clap_embedded_hardware_input_role = 19;
pub const CLAP_EMBEDDED_HARDWARE_INPUT_FACE_EXTRA_1: clap_embedded_hardware_input_role = 20;
pub const CLAP_EMBEDDED_HARDWARE_INPUT_FACE_EXTRA_2: clap_embedded_hardware_input_role = 21;
pub const CLAP_EMBEDDED_HARDWARE_INPUT_L1: clap_embedded_hardware_input_role = 32;
pub const CLAP_EMBEDDED_HARDWARE_INPUT_R1: clap_embedded_hardware_input_role = 33;
pub const CLAP_EMBEDDED_HARDWARE_INPUT_L2: clap_embedded_hardware_input_role = 34;
pub const CLAP_EMBEDDED_HARDWARE_INPUT_R2: clap_embedded_hardware_input_role = 35;
pub const CLAP_EMBEDDED_HARDWARE_INPUT_BACK_L1: clap_embedded_hardware_input_role = 36;
pub const CLAP_EMBEDDED_HARDWARE_INPUT_BACK_R1: clap_embedded_hardware_input_role = 37;
pub const CLAP_EMBEDDED_HARDWARE_INPUT_BACK_L2: clap_embedded_hardware_input_role = 38;
pub const CLAP_EMBEDDED_HARDWARE_INPUT_BACK_R2: clap_embedded_hardware_input_role = 39;
pub const CLAP_EMBEDDED_HARDWARE_INPUT_STICK_L: clap_embedded_hardware_input_role = 48;
pub const CLAP_EMBEDDED_HARDWARE_INPUT_STICK_R: clap_embedded_hardware_input_role = 49;
pub const CLAP_EMBEDDED_HARDWARE_INPUT_STICK_L_CLICK: clap_embedded_hardware_input_role = 50;
pub const CLAP_EMBEDDED_HARDWARE_INPUT_STICK_R_CLICK: clap_embedded_hardware_input_role = 51;
pub const CLAP_EMBEDDED_HARDWARE_INPUT_START: clap_embedded_hardware_input_role = 64;
pub const CLAP_EMBEDDED_HARDWARE_INPUT_SELECT: clap_embedded_hardware_input_role = 65;
pub const CLAP_EMBEDDED_HARDWARE_INPUT_MENU: clap_embedded_hardware_input_role = 66;
pub const CLAP_EMBEDDED_HARDWARE_INPUT_FUNCTION: clap_embedded_hardware_input_role = 67;
pub const CLAP_EMBEDDED_HARDWARE_INPUT_POWER: clap_embedded_hardware_input_role = 68;
pub const CLAP_EMBEDDED_HARDWARE_INPUT_RESET: clap_embedded_hardware_input_role = 69;
pub const CLAP_EMBEDDED_HARDWARE_INPUT_VOLUME_UP: clap_embedded_hardware_input_role = 70;
pub const CLAP_EMBEDDED_HARDWARE_INPUT_VOLUME_DOWN: clap_embedded_hardware_input_role = 71;
pub const CLAP_EMBEDDED_HARDWARE_INPUT_LID: clap_embedded_hardware_input_role = 80;
pub const CLAP_EMBEDDED_HARDWARE_INPUT_HEADPHONES: clap_embedded_hardware_input_role = 81;
pub const CLAP_EMBEDDED_HARDWARE_INPUT_FUNCTION_SWITCH: clap_embedded_hardware_input_role = 82;
pub const CLAP_EMBEDDED_HARDWARE_INPUT_TOUCHSCREEN: clap_embedded_hardware_input_role = 96;
pub const CLAP_EMBEDDED_HARDWARE_INPUT_ACCELEROMETER: clap_embedded_hardware_input_role = 97;
pub const CLAP_EMBEDDED_HARDWARE_INPUT_GYROSCOPE: clap_embedded_hardware_input_role = 98;

pub type clap_embedded_hardware_input_role = u32;

pub const CLAP_EMBEDDED_HARDWARE_OUTPUT_RUMBLE: clap_embedded_hardware_output_role = 1024;
pub const CLAP_EMBEDDED_HARDWARE_OUTPUT_RUMBLE_HIGH: clap_embedded_hardware_output_role = 1025;
pub const CLAP_EMBEDDED_HARDWARE_OUTPUT_LED_STATUS: clap_embedded_hardware_output_role = 1040;
pub const CLAP_EMBEDDED_HARDWARE_OUTPUT_LED_STICK_L: clap_embedded_hardware_output_role = 1041;
pub const CLAP_EMBEDDED_HARDWARE_OUTPUT_LED_STICK_R: clap_embedded_hardware_output_role = 1042;
pub const CLAP_EMBEDDED_HARDWARE_OUTPUT_LED_LIGHTBAR: clap_embedded_hardware_output_role = 1043;
pub const CLAP_EMBEDDED_HARDWARE_OUTPUT_LED_LOGO: clap_embedded_hardware_output_role = 1044;
pub const CLAP_EMBEDDED_HARDWARE_OUTPUT_SCREEN: clap_embedded_hardware_output_role = 1072;

pub type clap_embedded_hardware_output_role = u32;

pub const CLAP_EMBEDDED_HARDWARE_EVENT_BUTTON: clap_embedded_hardware_event_type = 0;
pub const CLAP_EMBEDDED_HARDWARE_EVENT_SWITCH: clap_embedded_hardware_event_type = 1;
pub const CLAP_EMBEDDED_HARDWARE_EVENT_VALUE: clap_embedded_hardware_event_type = 2;
pub const CLAP_EMBEDDED_HARDWARE_EVENT_DELTA: clap_embedded_hardware_event_type = 3;
pub const CLAP_EMBEDDED_HARDWARE_EVENT_TOUCH: clap_embedded_hardware_event_type = 4;
pub const CLAP_EMBEDDED_HARDWARE_EVENT_AXIS: clap_embedded_hardware_event_type = 5;
pub const CLAP_EMBEDDED_HARDWARE_EVENT_MOTION: clap_embedded_hardware_event_type = 6;
pub const CLAP_EMBEDDED_HARDWARE_EVENT_TOUCH_POINT: clap_embedded_hardware_event_type = 7;
pub const CLAP_EMBEDDED_HARDWARE_EVENT_RESET: clap_embedded_hardware_event_type = 8;
pub const CLAP_EMBEDDED_HARDWARE_EVENT_FOCUS: clap_embedded_hardware_event_type = 9;
pub const CLAP_EMBEDDED_HARDWARE_EVENT_PIXELS: clap_embedded_hardware_event_type = 16;
pub const CLAP_EMBEDDED_HARDWARE_EVENT_RUMBLE: clap_embedded_hardware_event_type = 17;
pub const CLAP_EMBEDDED_HARDWARE_EVENT_TEXT: clap_embedded_hardware_event_type = 18;

pub type clap_embedded_hardware_event_type = u16;

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct clap_embedded_hardware_event_button {
    pub header: clap_event_header,
    pub element_id: clap_id,
    pub pressed: u32,
    pub timestamp_ns: u64,
    pub velocity: f64,
}

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct clap_embedded_hardware_event_switch {
    pub header: clap_event_header,
    pub element_id: clap_id,
    pub selected_index: u32,
    pub timestamp_ns: u64,
}

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct clap_embedded_hardware_event_value {
    pub header: clap_event_header,
    pub element_id: clap_id,
    pub padding: u32,
    pub timestamp_ns: u64,
    pub value: f64,
}

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct clap_embedded_hardware_event_delta {
    pub header: clap_event_header,
    pub element_id: clap_id,
    pub steps: i32,
    pub timestamp_ns: u64,
}

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct clap_embedded_hardware_event_touch {
    pub header: clap_event_header,
    pub element_id: clap_id,
    pub touched: u32,
    pub timestamp_ns: u64,
}

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct clap_embedded_hardware_event_axis {
    pub header: clap_event_header,
    pub element_id: clap_id,
    pub axis_count: u32,
    pub timestamp_ns: u64,
    pub values: [f64; 3],
}

pub const CLAP_EMBEDDED_HARDWARE_TOUCH_BEGIN: clap_embedded_hardware_touch_phase = 0;
pub const CLAP_EMBEDDED_HARDWARE_TOUCH_MOVE: clap_embedded_hardware_touch_phase = 1;
pub const CLAP_EMBEDDED_HARDWARE_TOUCH_END: clap_embedded_hardware_touch_phase = 2;

pub type clap_embedded_hardware_touch_phase = u32;

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct clap_embedded_hardware_event_touch_point {
    pub header: clap_event_header,
    pub element_id: clap_id,
    pub touch_id: u32,
    pub timestamp_ns: u64,
    pub phase: clap_embedded_hardware_touch_phase,
    pub padding: u32,
    pub x: f64,
    pub y: f64,
}

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct clap_embedded_hardware_event_reset {
    pub header: clap_event_header,
    pub panel_id: clap_id,
    pub padding: u32,
    pub timestamp_ns: u64,
}

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct clap_embedded_hardware_event_focus {
    pub header: clap_event_header,
    pub panel_id: clap_id,
    pub focused: u32,
    pub timestamp_ns: u64,
}

pub const CLAP_EMBEDDED_HARDWARE_PIXELS_EACH: clap_embedded_hardware_pixels_mode = 0;
pub const CLAP_EMBEDDED_HARDWARE_PIXELS_FILL: clap_embedded_hardware_pixels_mode = 1;

pub type clap_embedded_hardware_pixels_mode = u32;

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct clap_embedded_hardware_event_pixels {
    pub header: clap_event_header,
    pub element_id: clap_id,
    pub first: u32,
    pub count: u32,
    pub mode: clap_embedded_hardware_pixels_mode,
}

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct clap_embedded_hardware_event_rumble {
    pub header: clap_event_header,
    pub element_id: clap_id,
    pub duration_ms: u32,
    pub intensity: f64,
}

pub const CLAP_EMBEDDED_HARDWARE_TEXT_SIZE: usize = 128;

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct clap_embedded_hardware_event_text {
    pub header: clap_event_header,
    pub element_id: clap_id,
    pub line: u32,
    pub text: [c_char; CLAP_EMBEDDED_HARDWARE_TEXT_SIZE],
}

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct clap_embedded_hardware_rect {
    pub x: u32,
    pub y: u32,
    pub width: u32,
    pub height: u32,
}

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct clap_embedded_hardware_pixels_surface {
    pub data: *mut c_void,
    pub stride_bytes: u32,
    pub color_format: clap_embedded_hardware_display_color_format,
    pub buffer_age: u32,
    pub damage_capacity: u32,
    pub damage: *mut clap_embedded_hardware_rect,
    pub damage_count: u32,
    pub reserved: [u32; 3],
}

unsafe impl Send for clap_embedded_hardware_pixels_surface {}
unsafe impl Sync for clap_embedded_hardware_pixels_surface {}

/// Defined as an anonymous union in [`clap_embedded_hardware_display_config`] in the C-version.
#[repr(C)]
#[derive(Copy, Clone)]
pub union clap_embedded_hardware_display_config_surface {
    pub ptr: *const c_void,
}

unsafe impl Send for clap_embedded_hardware_display_config_surface {}
unsafe impl Sync for clap_embedded_hardware_display_config_surface {}

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct clap_embedded_hardware_display_config {
    pub api: *const c_char,
    pub surface: clap_embedded_hardware_display_config_surface,
    pub width: u32,
    pub height: u32,
    pub refresh_rate_hz: f64,
    pub reserved: [u32; 4],
}

unsafe impl Send for clap_embedded_hardware_display_config {}
unsafe impl Sync for clap_embedded_hardware_display_config {}

/// Defined as an anonymous union in [`clap_embedded_hardware_frame`] in the C-version.
#[repr(C)]
#[derive(Copy, Clone)]
pub union clap_embedded_hardware_frame_surface {
    pub pixels: *mut clap_embedded_hardware_pixels_surface,
    pub ptr: *mut c_void,
}

unsafe impl Send for clap_embedded_hardware_frame_surface {}
unsafe impl Sync for clap_embedded_hardware_frame_surface {}

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct clap_embedded_hardware_frame {
    pub api: *const c_char,
    pub surface: clap_embedded_hardware_frame_surface,
    pub present_time_ns: u64,
    pub width: u32,
    pub height: u32,
    pub reserved: [u32; 4],
}

unsafe impl Send for clap_embedded_hardware_frame {}
unsafe impl Sync for clap_embedded_hardware_frame {}

pub const CLAP_EMBEDDED_HARDWARE_RENDER_RENDERED: clap_embedded_hardware_render_result = 0;
pub const CLAP_EMBEDDED_HARDWARE_RENDER_UNCHANGED: clap_embedded_hardware_render_result = 1;
pub const CLAP_EMBEDDED_HARDWARE_RENDER_FAILED: clap_embedded_hardware_render_result = 2;

pub type clap_embedded_hardware_render_result = u32;

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct clap_host_embedded_hardware {
    pub count_devices: Option<unsafe extern "C" fn(host: *const clap_host) -> u32>,
    pub get_device: Option<
        unsafe extern "C" fn(
            host: *const clap_host,
            index: u32,
            info: *mut clap_embedded_hardware_device_info,
        ) -> bool,
    >,
    pub count_panels:
        Option<unsafe extern "C" fn(host: *const clap_host, device_id: clap_id) -> u32>,
    pub get_panel: Option<
        unsafe extern "C" fn(
            host: *const clap_host,
            device_id: clap_id,
            index: u32,
            panel: *mut clap_embedded_hardware_panel_info,
        ) -> bool,
    >,
    pub count_elements:
        Option<unsafe extern "C" fn(host: *const clap_host, panel_id: clap_id) -> u32>,
    pub get_element: Option<
        unsafe extern "C" fn(
            host: *const clap_host,
            panel_id: clap_id,
            index: u32,
            element: *mut clap_embedded_hardware_element_info,
        ) -> bool,
    >,
    pub get_element_detail: Option<
        unsafe extern "C" fn(
            host: *const clap_host,
            element_id: clap_id,
            detail_type: clap_embedded_hardware_detail_type,
            detail: *mut clap_embedded_hardware_detail_header,
            capacity: u32,
        ) -> bool,
    >,
    pub get_input_state: Option<
        unsafe extern "C" fn(
            host: *const clap_host,
            element_id: clap_id,
            event_type: clap_embedded_hardware_event_type,
            state: *mut clap_event_header,
            capacity: u32,
        ) -> bool,
    >,
    pub routing_changed: Option<unsafe extern "C" fn(host: *const clap_host)>,
    pub request_process_main_thread: Option<unsafe extern "C" fn(host: *const clap_host)>,
    pub get_time_ns: Option<unsafe extern "C" fn(host: *const clap_host) -> u64>,
    pub set_pixels: Option<
        unsafe extern "C" fn(
            host: *const clap_host,
            element_id: clap_id,
            first: u32,
            count: u32,
            colors: *const clap_color,
        ) -> bool,
    >,
    pub display_request_frame:
        Option<unsafe extern "C" fn(host: *const clap_host, display_id: clap_id)>,
    pub request_quit: Option<unsafe extern "C" fn(host: *const clap_host, reason: *const c_char)>,
    pub get_property: Option<
        unsafe extern "C" fn(
            host: *const clap_host,
            id: clap_id,
            key: *const c_char,
            value: *mut c_char,
            capacity: u32,
        ) -> i32,
    >,
    pub display_is_api_supported: Option<
        unsafe extern "C" fn(
            host: *const clap_host,
            display_id: clap_id,
            api: *const c_char,
        ) -> bool,
    >,
}

pub const CLAP_EMBEDDED_HARDWARE_ROUTE_PROCESS: clap_embedded_hardware_routing = 1 << 0;
pub const CLAP_EMBEDDED_HARDWARE_ROUTE_MAIN_THREAD: clap_embedded_hardware_routing = 1 << 1;

pub type clap_embedded_hardware_routing = u32;

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct clap_plugin_embedded_hardware {
    pub input_routing: Option<
        unsafe extern "C" fn(
            plugin: *const clap_plugin,
            element_id: clap_id,
            event_type: clap_embedded_hardware_event_type,
        ) -> clap_embedded_hardware_routing,
    >,
    pub output_routing: Option<
        unsafe extern "C" fn(
            plugin: *const clap_plugin,
            element_id: clap_id,
            event_type: clap_embedded_hardware_event_type,
        ) -> clap_embedded_hardware_routing,
    >,
    pub process_main_thread: Option<
        unsafe extern "C" fn(
            plugin: *const clap_plugin,
            in_: *const clap_input_events,
            out: *const clap_output_events,
        ),
    >,
    pub hardware_changed: Option<unsafe extern "C" fn(plugin: *const clap_plugin)>,
    pub display_get_preferred_api: Option<
        unsafe extern "C" fn(
            plugin: *const clap_plugin,
            display_id: clap_id,
            api: *mut *const c_char,
        ) -> bool,
    >,
    pub display_open: Option<
        unsafe extern "C" fn(
            plugin: *const clap_plugin,
            display_id: clap_id,
            config: *const clap_embedded_hardware_display_config,
        ) -> bool,
    >,
    pub display_set_visible: Option<
        unsafe extern "C" fn(plugin: *const clap_plugin, display_id: clap_id, visible: bool),
    >,
    pub display_render: Option<
        unsafe extern "C" fn(
            plugin: *const clap_plugin,
            display_id: clap_id,
            frame: *const clap_embedded_hardware_frame,
        ) -> clap_embedded_hardware_render_result,
    >,
    pub display_close:
        Option<unsafe extern "C" fn(plugin: *const clap_plugin, display_id: clap_id)>,
    pub suspend: Option<unsafe extern "C" fn(plugin: *const clap_plugin)>,
    pub resume: Option<unsafe extern "C" fn(plugin: *const clap_plugin)>,
}

impl Debug for clap_embedded_hardware_display_config_surface {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("clap_embedded_hardware_display_config_surface")
            .finish_non_exhaustive()
    }
}

impl Debug for clap_embedded_hardware_frame_surface {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("clap_embedded_hardware_frame_surface")
            .finish_non_exhaustive()
    }
}
