use infringe::sim::game::Game;
use infringe::sim::player::Input;
fn main() {
    let w: usize = std::env::args().nth(1).and_then(|s| s.parse().ok()).unwrap_or(25_600);
    let t0 = std::time::Instant::now();
    let mut g = Game::new(1, w, 900);
    let gen = t0.elapsed();
    let t1 = std::time::Instant::now();
    for t in 0..600 {
        g.step(&Input { move_x: 1.0, boost: t > 300, jump: t % 80 == 0, aim: (1.0, 0.0), ..Default::default() });
    }
    let step = t1.elapsed().as_secs_f64() * 1000.0 / 600.0;
    let t2 = std::time::Instant::now();
    let snap = g.snapshot(1, 1);
    let save = t2.elapsed();
    let t3 = std::time::Instant::now();
    let mut h = Game::new(1, w, 900);
    h.restore(&snap).expect("restores");
    println!("w {w} gen {gen:?} step {step:.2} ms/tick save {save:?} ({} KB) restore {:?} people {}", snap.len() / 1024, t3.elapsed(), g.people.list.len());
}
