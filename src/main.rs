mod auth;
mod utils;

fn main() {
    if let Err(e) = auth::authenticate() {
        eprintln!("Erro: {}", e);
    }
}
