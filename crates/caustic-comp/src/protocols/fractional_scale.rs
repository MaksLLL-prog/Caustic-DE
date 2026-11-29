use crate::state::CausticState;
use smithay::{
    reexports::wayland_server::protocol::wl_surface::WlSurface,
    wayland::{
        compositor::with_states,
        fractional_scale::{with_fractional_scale, FractionalScaleHandler},
    },
};
use tracing::debug;

impl FractionalScaleHandler for CausticState {
    fn new_fractional_scale(&mut self, surface: WlSurface) {
        let preferred_scale = self
            .outputs
            .first()
            .map(|o| o.scale)
            .unwrap_or(1.25);

        with_states(&surface, |states| {
            with_fractional_scale(states, |fractional_scale| {
                fractional_scale.set_preferred_scale(preferred_scale);
            });
        });

        debug!("Установлен дробный масштаб wp-fractional-scale-v1: {:.2}x", preferred_scale);
    }
}
