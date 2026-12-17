#[path = "cattery/main.rs"]
mod cattery;

use leptos::prelude::mount_to_body;

fn main() {
    mount_to_body(cattery::App);
}
