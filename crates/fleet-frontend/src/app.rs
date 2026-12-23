//! The app shell: shared fleet status, navigation, routes.

use fleet_domain::wire::FleetStatus;
use leptos::prelude::*;
use leptos::task::spawn_local;
use leptos_router::components::{Route, Router, Routes};
use leptos_router::path;

use crate::api;
use crate::components::nav::Nav;
use crate::pages::roster::RosterPage;
use crate::pages::tasks::TasksPage;

/// What the deck knows about the server.
#[derive(Debug, Clone, PartialEq)]
pub enum Link {
    /// The first status request has not answered yet.
    Connecting,
    /// The server answered.
    Up(FleetStatus),
    /// The server did not answer; the text says why.
    Down(String),
}

/// The server link, shared with every page through context.
pub type LinkSignal = RwSignal<Link>;

/// The root component.
#[component]
pub fn App() -> impl IntoView {
    let link: LinkSignal = RwSignal::new(Link::Connecting);
    provide_context(link);

    spawn_local(async move {
        match api::fleet().await {
            Ok(status) => link.set(Link::Up(status)),
            Err(reason) => link.set(Link::Down(reason)),
        }
    });

    view! {
        <Router>
            <div class="deck">
                <Nav />
                <Routes fallback=|| view! { <p class="down">"NO SUCH PAGE"</p> }>
                    <Route path=path!("/") view=RosterPage />
                    <Route path=path!("/tasks") view=TasksPage />
                </Routes>
            </div>
        </Router>
    }
}
