use leptos::prelude::*;
use leptos_use::use_interval_fn;

fn main() {
    leptos::mount::mount_to_body(App);
}
fn display_correct_text(num: i32) -> String {
    match num {
        0 => String::from("Empty"),
        1 => String::from("Filling Up"),
        2 => String::from("Even more"),
        3 => String::from("Can't take it!"),
        4 => String::from("Full"),
        _ => String::from("Blegh"),
    }
}
#[component]
fn App() -> impl IntoView {
    let (num, set_num) = signal(0);
    let (text, set_text) = signal(String::new());

    use_interval_fn(move || {}, 20);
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
        <div id="actinger" class="container">
            <button
                id="interact"
                class="box"
                on:click=move |_| {
                    set_num.set(num.get() + 1);
                    set_text.set(display_correct_text(num.get()).to_string());
                }
            >
                "Increase Number Count"
            </button>
            <div id="text" class="box">
                "Num is: "
                {num}
            </div>
            <div id="text" class="box">
                "Text is: "
                {text}
            </div>
            <button
                id="interact"
                class="box"
                on:click=move |_| {
                    set_num.set(num.get() - 1);
                    set_text.set(display_correct_text(num.get()).to_string());
                }
            >
                "Decrease Number Count"
            </button>
        </div>
    }
}
