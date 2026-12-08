#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
use infringe::shots;

fn arg(args: &[String], key: &str) -> Option<String> {
    args.iter().position(|a| a == key).and_then(|i| args.get(i + 1).cloned())
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if let Some(name) = arg(&args, "--shot") {
        let ticks = arg(&args, "--ticks").and_then(|v| v.parse().ok()).unwrap_or(0);
        let out = arg(&args, "--out").unwrap_or_else(|| format!("{name}.png"));
        let scale = arg(&args, "--scale").and_then(|v| v.parse().ok()).unwrap_or(2);
        let seed = arg(&args, "--seed").and_then(|v| v.parse().ok()).unwrap_or(1);
        shots::run(&name, ticks, &out, scale, seed);
        return;
    }
    macroquad::Window::from_config(infringe::app::conf(), infringe::app::run());
}
