//! Connect the tree of a window to the accessibility API of the system.
use crate::Proxy;
use crate::core::window;
use crate::runtime::Action;
use crate::runtime::accessibility::TreeUpdate;

use accesskit_xplat::{EventHandler, WindowEvent};
use winit::raw_window_handle::HasWindowHandle;

use std::sync::Arc;

/// The connection of a window to assistive technology.
pub struct Adapter(accesskit_xplat::Adapter);

impl Adapter {
    /// Creates a new [`Adapter`] for the given window, which must be hidden.
    pub fn new<T: Send>(
        id: window::Id,
        window: &winit::window::Window,
        proxy: Proxy<T>,
    ) -> Option<Self> {
        struct Handler<T: 'static> {
            window: window::Id,
            proxy: Proxy<T>,
        }

        impl<T: Send> EventHandler for Handler<T> {
            fn handle_accesskit_event(&self, event: WindowEvent) {
                let request = match event {
                    WindowEvent::InitialTreeRequested => None,
                    WindowEvent::ActionRequested(request) => Some(request),
                    WindowEvent::AccessibilityDeactivated => return,
                };

                self.proxy.send_action(Action::Accessibility {
                    window: self.window,
                    request,
                });
            }
        }

        let handle = window.window_handle().ok()?;

        Some(Self(accesskit_xplat::Adapter::with_combined_handler(
            handle.as_raw(),
            Arc::new(Handler { window: id, proxy }),
        )))
    }

    /// Updates the tree of the window, if there is something reading it.
    pub fn update(&mut self, tree: impl FnOnce() -> TreeUpdate) {
        self.0.update_if_active(tree);
    }

    /// Processes an event of the window.
    pub fn process(&mut self, event: &winit::event::WindowEvent) {
        if let winit::event::WindowEvent::Focused(is_focused) = event {
            self.0.set_focus(*is_focused);
        }
    }
}
