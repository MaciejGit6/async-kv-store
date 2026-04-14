use dashmap::DashMap;
use std::sync::Arc;


type SharedDb = Arc<DashMap<String, String>>;

struct Server {
    db: SharedDb,
}

#[tokio::main]
async fn main() {
    
    let db: SharedDb = Arc::new(DashMap::new());

    println!("KV Store initialized. Ready for Phase 2...");
}