use snowhush_core::geometry::Rect;
use snowhush_core::simulation::SnowSimulation;

use crate::egl::{EGLSurface, Egl};
use crate::render::{Ambient, Renderer, Scene};
use crate::wl::{Wayland, WlWindow};

const APP_ID: &str = "org.snowhush.Overlay";
const SIDE: i32 = 40;
const ABOVE: i32 = 240;
const BELOW: i32 = 24;

pub struct Sticker {
    pub id: u64,
    width: i32,
    window: WlWindow,
    surface: EGLSurface,
    ready: bool,
    cleared: bool,
    pub attached: bool,
    pub retiring: bool,
}

impl Sticker {
    pub fn new(wayland: &Wayland, egl: &Egl, id: u64, width: i32, scale: f32) -> Result<Sticker, String> {
        let size = (width + 2 * SIDE, ABOVE + BELOW);
        let title = format!("snowhush-drift-{id}:{},{}", -SIDE, -ABOVE);
        let mut window = wayland.create_window(&title, APP_ID, size);
        window.set_fallback_size(size);
        window.set_buffer_scale((scale.ceil() as i32).clamp(1, 3));
        wayland.set_input_region(&window, &[]);
        let surface = egl.create_window_surface(window.egl_window)?;
        egl.make_current(surface)?;
        egl.no_vsync();
        crate::log!("zaspa okna {id} na naklejce {}×{}", size.0, size.1);
        Ok(Sticker { id, width, window, surface, ready: false, cleared: false, attached: false, retiring: false })
    }

    pub fn fits(&self, width: i32) -> bool {
        self.width == width
    }

    pub fn edge(frame: &Rect) -> [f32; 3] {
        [frame.x, frame.max_x(), frame.max_y()]
    }

    #[allow(clippy::too_many_arguments)]
    pub fn draw(
        &mut self,
        renderer: &mut Renderer,
        egl: &Egl,
        simulation: &SnowSimulation,
        frame: &Rect,
        units: (f32, f32),
        ambient: Ambient,
        time: f32,
        masks: &[[f32; 4]],
    ) -> Result<(), String> {
        if self.window.take_configure().is_some() {
            self.ready = true;
        }
        if !self.ready {
            return Ok(());
        }
        let size = self.window.buffer_size();
        let scale = self.window.buffer_scale();
        let logical = (size.0 / scale, size.1 / scale);
        let area = [
            frame.x - SIDE as f32 * units.0,
            frame.max_y() - BELOW as f32 * units.1,
            logical.0 as f32 * units.0,
            logical.1 as f32 * units.1,
        ];
        egl.make_current(self.surface)?;
        if !self.attached {
            if !self.cleared {
                renderer.clear(size);
                egl.swap(self.surface)?;
                self.cleared = true;
            }
            return Ok(());
        }
        renderer.draw(simulation, size, scale as f32, ambient, time, masks, 1.0, Scene::Only { edge: Sticker::edge(frame), area })?;
        egl.swap(self.surface)
    }

    pub fn release(self, egl: &Egl, wayland: &Wayland) {
        egl.destroy_surface(self.surface);
        wayland.destroy_window(self.window);
    }
}
