use xkbcommon::xkb;

#[allow(dead_code)]
pub struct XkbManager {
    pub context: xkb::Context,
    pub keymap: xkb::Keymap,
    pub state: xkb::State,
    pub active_group: u32,
}

#[allow(dead_code)]
impl XkbManager {
    pub fn new(layout: &str, options: &str) -> anyhow::Result<Self> {
        let context = xkb::Context::new(xkb::CONTEXT_NO_FLAGS);
        let keymap = xkb::Keymap::new_from_names(
            &context,
            "evdev",
            "pc105",
            layout,
            "",
            Some(options.to_string()),
            xkb::KEYMAP_COMPILE_NO_FLAGS,
        )
        .ok_or_else(|| anyhow::anyhow!("Не удалось скомпилировать XKB keymap"))?;

        let state = xkb::State::new(&keymap);
        Ok(Self {
            context,
            keymap,
            state,
            active_group: 0,
        })
    }

    pub fn toggle_layout(&mut self) -> &'static str {
        self.active_group = (self.active_group + 1) % 2;
        self.state.update_mask(0, 0, 0, 0, 0, self.active_group);
        if self.active_group == 0 {
            "us"
        } else {
            "ru"
        }
    }
}
