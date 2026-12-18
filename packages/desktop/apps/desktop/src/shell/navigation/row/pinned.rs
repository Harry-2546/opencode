//! Show on row's details on pinned rows, which side tabs' pinned area draws in both sorts
//! (`view/sidebar/pinned_area.rs`), so they match every other row.

use opencode_kit::servers::ServerKey;

use super::{AgeBucket, Design, Shown};
use crate::App;

/// One pinned row's details: its design under no project or server heading, and what its second
/// line shows.
#[derive(Hash)]
pub(crate) struct PinDetails<'a> {
    pub(crate) design: Design,
    pub(crate) age: Option<AgeBucket>,
    pub(crate) project: &'a str,
    pub(crate) server: Option<String>,
}

impl<'a> PinDetails<'a> {
    pub(crate) fn of(s: &App, server: &ServerKey, id: &str, project: Option<&'a str>) -> Self {
        let shown = Shown::of(&s.settings.new_navigation, crate::servers::registry::visible(s).len());
        let design = Design::of(shown, false, false);
        Self {
            design,
            age: design.shows_time().then(|| AgeBucket::of(s.now_minute_ms(), crate::view::sidebar::sections::session_facts(s, server, id).0)),
            project: project.filter(|_| design.shows_project()).unwrap_or(""),
            server: design.shows_server().then(|| crate::servers::registry::label_of(s, server)),
        }
    }
}