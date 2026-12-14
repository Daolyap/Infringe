#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let arg = |k: &str| args.iter().position(|a| a == k).and_then(|i| args.get(i + 1)).cloned();
    if let Some(name) = arg("--shot") {
        let ticks = arg("--ticks").and_then(|s| s.parse().ok()).unwrap_or(60);
        let out = arg("--out").unwrap_or_else(|| format!("build/shots/{}.png", name));
        let scale = arg("--scale").and_then(|s| s.parse().ok()).unwrap_or(2);
        infringe::shots::run(&name, ticks, &out, scale);
        return;
    }
    if let Some(name) = arg("--bench") {
        let ticks = arg("--ticks").and_then(|s| s.parse().ok()).unwrap_or(600);
        infringe::shots::bench(&name, ticks);
        return;
    }
    macroquad::Window::from_config(infringe::app::conf(), infringe::app::main());
}
