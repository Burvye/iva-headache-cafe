use leptos::ev::keydown;
use leptos::prelude::*;
use leptos_use::use_event_listener;
use web_sys::KeyboardEvent;

fn main() {
    leptos::mount::mount_to_body(App);
}

#[component]
fn App() -> impl IntoView {
    let (read, write) = signal(0);
    view! {
        <div class="container">
            <div class="box">
                <h1 id="title">StatesMC</h1>
            </div>
            <div class="box">
                <p id="text" class="bold">
                    "Welcome to StatesMC"
                </p>
                <p id="text" class="bold">
                    "StatesMC is a gun server with guns and this is a wiki and this is a long line"
                    " that needs to be replaced"
                </p>
            </div>
        </div>
        <div id="actinger">
            <button id="interact">"DDDDD"</button>
        </div>
    }
}
