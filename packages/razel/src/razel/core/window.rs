use std::fmt;

pub trait Event: fmt::Debug {}

pub type EventCallbackFn = Box<dyn FnMut(&mut dyn Event)>;

#[derive(Clone)]
pub struct WindowProps {
    title: String,
    width: u32,
    height: u32,
}

impl Default for WindowProps {
    fn default() -> Self {
        Self {
            title: "Hazel Engine".into(),
            width: 1600,
            height: 900,
        }
    }
}

pub trait Window {
    fn on_update(&mut self);
    fn get_width(&self) -> u32;
    fn get_height(&self) -> u32;

    fn set_event_callback(&mut self, callback: EventCallbackFn);
    fn set_vsync(&mut self, enabled: bool);
    //noinspection RsSelfConvention
    fn is_vsync(&mut self) -> bool;
    fn get_native_window(&self) -> *mut std::ffi::c_void;
}

pub fn create_window(props: WindowProps) -> Box<dyn Window> {
    #[cfg(target_os = "windows")]
    {
        crate::platform::windows::WindowsWindow::new(props)
    }
    #[cfg(not(target_os = "windows"))]
    {
        panic!("Unknown platform!");
    }
}
