use crossterm::{
    execute,
    terminal::{Clear, ClearType},
};
use std::io::{self, Write};

use crate::pages::{
    geoip::handle_geoip_events,
    home_events::{handle_home_events, handle_not_ready_events},
    settings_events::handle_settings_events,
    settings_typing::SettingsMenu,
};

pub enum Page {
    Home,
    Settings(SettingsMenu),
    GeoIP,
    NotReady(&'static str),
}

pub enum Transition {
    To(Page),
    Quit,
}

pub fn run_app<W: Write>(stdout: &mut W) -> io::Result<()> {
    let mut current_page = Page::Home;

    loop {
        execute!(stdout, Clear(ClearType::All))?;

        match current_page {
            Page::Home => match handle_home_events(stdout)? {
                Transition::To(page) => current_page = page,
                Transition::Quit => return Ok(()),
            },
            Page::Settings(ref mut submenu) => match handle_settings_events(stdout, submenu)? {
                Transition::To(page) => current_page = page,
                Transition::Quit => return Ok(()),
            },
            Page::GeoIP => match handle_geoip_events(stdout)? {
                Transition::To(page) => current_page = page,
                Transition::Quit => return Ok(()),
            },
            Page::NotReady(feature) => match handle_not_ready_events(stdout, feature)? {
                Transition::To(page) => current_page = page,
                Transition::Quit => return Ok(()),
            },
        }
    }
}
