use leptos::html::S;

use crate::core::utils::generate_toast_id;

#[derive(Clone, Copy, Debug)]
enum ToastType {
    Success,
    Error,
    Loading,
}

#[derive(Clone, Copy, Debug)]
pub enum ToastPosition {
    TopLeft,
    TopCenter,
    TopRight,
    BottomLeft,
    BottomCenter,
    BottomRight,
}

impl ToastPosition {
    fn as_str(&self) -> &'static str {
        match self {
            ToastPosition::TopLeft => "top-left",
            ToastPosition::TopCenter => "top-center",
            ToastPosition::TopRight => "top-right",
            ToastPosition::BottomLeft => "bottom-left",
            ToastPosition::BottomCenter => "bottom-center",
            ToastPosition::BottomRight => "bottom-right",
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub enum AriaRole {
    Alert,
    Status,
}

impl AriaRole {
    fn as_str(&self) -> &'static str {
        match self {
            AriaRole::Alert => "alert",
            AriaRole::Status => "status",
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub enum AriaLive {
    Off,
    Polite,
    Assertive,
}

impl AriaLive {
    fn as_str(&self) -> &'static str {
        match self {
            AriaLive::Off => "off",
            AriaLive::Polite => "polite",
            AriaLive::Assertive => "assertive",
        }
    }
}

pub struct AriaProps {
    pub role: AriaRole,
    pub live: AriaLive,
}

impl Default for AriaProps {
    fn default() -> Self {
        Self {
            role: AriaRole::Status,
            live: AriaLive::Polite,
        }
    }
}

pub struct Toast {
    pub toast_type: ToastType,
    pub id: u32,
    pub message: String,
    pub duration_in_ms: u32,
    pub position: ToastPosition,
    pub fade_out_duration_in_ms: u32,
    pub aria_props: AriaProps,
    pub inline_css: String,
    pub class_name: String,
    pub created_at: std::time::Instant,
    pub visible: bool,
}

impl Default for Toast {
    fn default() -> Self {
        Self {
            toast_type: ToastType::Success,
            id: generate_toast_id(),
            message: String::from("Nice toast!"),
            duration_in_ms: 3000,
            position: ToastPosition::TopRight,
            fade_out_duration_in_ms: 300,
            aria_props: AriaProps::default(),
            inline_css: String::new(),
            class_name: String::new(),
            created_at: std::time::Instant::now(),
            visible: true,
        }
    }
}

impl Toast {
    // Constructor methods
    pub fn new() -> Self {
        Self {
            ..Default::default()
        }
    }

    pub fn success(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
            toast_type: ToastType::Success,
            ..Default::default()
        }
    }

    pub fn error(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
            toast_type: ToastType::Error,
            ..Default::default()
        }
    }

    pub fn loading(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
            toast_type: ToastType::Loading,
            ..Default::default()
        }
    }

    // Builder methods
    pub fn duration(mut self, duration_in_ms: u32) -> Self {
        self.duration_in_ms = duration_in_ms;
        self
    }

    pub fn position(mut self, position: ToastPosition) -> Self {
        self.position = position;
        self
    }

    pub fn fade_out_duration(mut self, fade_out_duration_in_ms: u32) -> Self {
        self.fade_out_duration_in_ms = fade_out_duration_in_ms;
        self
    }

    pub fn aria_props(mut self, aria_props: AriaProps) -> Self {
        self.aria_props = aria_props;
        self
    }

    pub fn inline_css(mut self, inline_css: String) -> Self {
        self.inline_css = inline_css;
        self
    }

    pub fn class_name(mut self, class_name: String) -> Self {
        self.class_name = class_name;
        self
    }
}
