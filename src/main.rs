use leptos::prelude::*;
use leptos::ev::keydown;
use web_sys::KeyboardEvent;
use leptos_use::use_event_listener;

fn main() {
    leptos::mount::mount_to_body(App);
}

#[component]
fn App() -> impl IntoView {
    let (left, set_left) = signal(0);
    let (up, set_up) = signal(0);
    let (num, set_num) = signal(0);
    let (pressed_key, write_key) = signal(String::new());

    let _ = use_event_listener(document().body(), keydown, move |event: KeyboardEvent| {
        let key = event.key();
        println!("key pressed {}", key);
        write_key.set(key.clone());

        match key.as_str() {
            "w" | "W" | "k" | "K" | "ArrowUp" =>
                set_up.update(|n| {
                    *n -= 1;
                }),
            "s" | "S" | "j" | "J" | "ArrowDown" =>
                set_up.update(|n| {
                    *n += 1;
                }),
            "a" | "A" | "h" | "H" | "ArrowLeft" =>
                set_left.update(|n| {
                    *n -= 1;
                }),
            "d" | "D" | "l" | "L" | "ArrowRight" =>
                set_left.update(|n| {
                    *n += 1;
                }),
            _ => {}
        }
    });

    view! {
        <div id="background" class="flex justify-center bg-center">
            <h1 id="title">"Iva Headache Cafe"</h1>
        </div>
        <div class="content-row">
            <div id="description">
                <p>
                    "Hello we are Iva Headache Cafe and we are in Ding Dong, Texas. We serve coffee."
                </p>
                <p>
                "Meet us at 123 street united states call us at 673-676-6767"
                </p>
                <h1 id="titler">"About Us:"</h1>
                <p>
                    "We are local texas home cafe store that make coffee so please come to our store and get our coffee. "
                </p>
                <h1 id="titler">"Order Coffee!"</h1>
                <p>"Order cofee below"</p>
            </div>
            <div id="side-image" class="bg-red-900"></div>
            <div id="next-image"></div>
        </div>
        <div
            style:position="absolute"
            style:left=move || format!("{}px", left.get() * 20)
            style:top=move || format!("{}px", up.get() * 20)
        >
            {pressed_key}
        </div>
        <div>
            <p id="texter">
                <a href="https://google.com" target="_blank">
                    "You're ordering "
                    {num}
                    " coffees"
                </a>
            </p>
        </div>
        <button
            class="interaction"
            on:click=move |_| {
                set_num.update(|n| *n += 1);
                set_left.update(|x| if *x <= 500 { *x += 1 } else { *x = 0 });
            }
        >
            "Coffee"
        </button>
    }
}
