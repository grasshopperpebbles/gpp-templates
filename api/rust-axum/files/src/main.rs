// Temporary stub; replaced when the server is wired up.
fn main() {
    let cfg = api::config::Config::from_env();
    println!("listening on {}", cfg.server_addr);
}
