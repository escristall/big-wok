//! The view of the kitchen. Turns input into intents, and the state of the sim into light and
//! noise. No rules live here: if it matters how long an egg has been in the wok, it is in
//! `wok-sim`.

mod body;
mod books;
mod canvas;
mod capture;
mod clay;
mod evening;
mod flat;
mod ink;
mod input;
mod layout;
mod options;
mod paint;
mod people;
mod psx;
mod room;
mod shift;
mod sound;
mod stage;
mod stove;
mod tickets;

use bevy::prelude::*;
use options::Options;
use std::sync::Arc;
use wok_content::Content;

fn main() -> AppExit {
    let options = match Options::read() {
        Ok(options) => options,
        Err(e) => return give_up(&e),
    };
    #[cfg(not(target_arch = "wasm32"))]
    if let Some(path) = &options.shutter {
        return match capture::save(&paint::shutter().image(), path) {
            Ok(()) => AppExit::Success,
            Err(e) => give_up(&e),
        };
    }
    let shift = match content().and_then(|c| options.begin(Arc::new(c))) {
        Ok(shift) => shift,
        Err(e) => return give_up(&e),
    };
    let mut app = App::new();
    capture::add_default_plugins(&mut app, &options, shift.sim.content().text("window_title"));
    app.insert_resource(options)
        .insert_resource(shift)
        .add_plugins((
            psx::plugin,
            capture::plugin,
            input::plugin,
            sound::plugin,
            shift::plugin,
            canvas::plugin,
            room::plugin,
            stage::plugin,
            stove::plugin,
            body::plugin,
            people::plugin,
            tickets::plugin,
            (flat::plugin, evening::plugin),
        ))
        .run()
}

/// The files beside a development build, or what was built in.
fn content() -> Result<Content, String> {
    #[cfg(not(target_arch = "wasm32"))]
    if cfg!(debug_assertions) && std::path::Path::new("content").is_dir() {
        return Content::from_dir(std::path::Path::new("content"));
    }
    Ok(Content::bundled())
}

fn give_up(problem: &str) -> AppExit {
    // The logger is not running yet, and in a browser panicking is the only way to be heard.
    #[cfg(target_arch = "wasm32")]
    panic!("{problem}");
    #[cfg(not(target_arch = "wasm32"))]
    {
        eprintln!("{problem}");
        AppExit::error()
    }
}
