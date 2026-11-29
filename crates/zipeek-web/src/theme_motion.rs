use gloo::timers::callback::Timeout;
use web_sys::Element;

pub(crate) struct ThemeTransitionTimer {
    root: Element,
    timeout: Option<Timeout>,
}

impl ThemeTransitionTimer {
    pub(crate) fn new(root: Element) -> Self {
        Self {
            root,
            timeout: None,
        }
    }

    pub(crate) fn begin(&mut self) {
        self.timeout.take();
        if let Err(error) = self.root.set_attribute("data-theme-transition", "") {
            log::warn!("Could not start theme transition: {error:?}");
            return;
        }
        let root = self.root.clone();
        self.timeout = Some(Timeout::new(320, move || {
            if let Err(error) = root.remove_attribute("data-theme-transition") {
                log::warn!("Could not finish theme transition: {error:?}");
            }
        }));
    }
}

impl Drop for ThemeTransitionTimer {
    fn drop(&mut self) {
        self.timeout.take();
        if let Err(error) = self.root.remove_attribute("data-theme-transition") {
            log::warn!("Could not clean up theme transition: {error:?}");
        }
    }
}
